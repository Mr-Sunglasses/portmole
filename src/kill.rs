//! Terminates the processes that occupy ports.

use std::{
    thread,
    time::{Duration, Instant},
};

use anyhow::{Result, bail};
use sysinfo::{Pid, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, Signal};

use crate::ports::{PortEntry, Scanner};

/// How long a process gets to shut down before we call it stubborn.
pub const GRACE_PERIOD: Duration = Duration::from_secs(3);

/// A process to kill, pinned to its start time so that a recycled PID is never
/// mistaken for it.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub pid: u32,
    pub name: String,
    /// Every port the process holds, e.g. `TCP 3000`.
    pub ports: Vec<String>,
    start_time: u64,
}

impl Target {
    /// Returns `None` if the process behind `entry` is not visible to us.
    /// `all` is used to find what else the process is listening on.
    pub fn new(entry: &PortEntry, all: &[PortEntry]) -> Option<Self> {
        let pid = entry.pid?;
        let mut ports: Vec<String> = all
            .iter()
            .filter(|other| other.pid == Some(pid))
            .map(|other| format!("{} {}", other.protocol, other.port))
            .collect();
        ports.dedup();
        Some(Self {
            pid,
            name: entry.process.clone()?,
            ports,
            start_time: entry.start_time?,
        })
    }
}

/// Killing lives on the scanner because start times are only comparable when they
/// come from the same `System`, which samples the boot time once.
impl Scanner {
    /// Asks the process to exit, or ends it outright if `force` is set.
    pub fn kill(&mut self, target: &Target, force: bool) -> Result<()> {
        if target.pid == 1 {
            bail!(
                "refusing to kill PID 1 ({}): stop the service or socket unit instead",
                target.name
            );
        }
        if !self.is_alive(target) {
            bail!("{} (PID {}) has already exited", target.name, target.pid);
        }
        let Some(process) = self.system.process(Pid::from_u32(target.pid)) else {
            bail!("{} (PID {}) has already exited", target.name, target.pid);
        };
        let sent = if force {
            process.kill()
        } else {
            // Windows has no graceful signal, so fall back to a hard kill.
            process
                .kill_with(Signal::Term)
                .unwrap_or_else(|| process.kill())
        };
        if !sent && self.is_alive(target) {
            bail!(
                "not allowed to kill {} (PID {}), try again with elevated privileges",
                target.name,
                target.pid
            );
        }
        Ok(())
    }

    pub fn is_alive(&mut self, target: &Target) -> bool {
        let pid = Pid::from_u32(target.pid);
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[pid]),
            true,
            ProcessRefreshKind::nothing().without_tasks(),
        );
        match self.system.process(pid) {
            Some(process) if process.start_time() != target.start_time => false,
            Some(process)
                if !matches!(
                    process.status(),
                    ProcessStatus::Zombie | ProcessStatus::Dead
                ) =>
            {
                true
            }
            _ => is_exiting(target.pid),
        }
    }

    /// Waits up to [`GRACE_PERIOD`]; returns whether the process is gone.
    pub fn wait_for_exit(&mut self, target: &Target) -> bool {
        let deadline = Instant::now() + GRACE_PERIOD;
        while self.is_alive(target) {
            if Instant::now() >= deadline {
                return false;
            }
            thread::sleep(Duration::from_millis(50));
        }
        true
    }
}

/// Whether a process that looks gone is in fact still shutting down, and may
/// still hold its ports.
///
/// On Linux, a process counts as a zombie as soon as its main thread is gone,
/// even if other threads are still running.
#[cfg(target_os = "linux")]
fn is_exiting(pid: u32) -> bool {
    std::fs::read_dir(format!("/proc/{pid}/task")).is_ok_and(|threads| threads.count() > 1)
}

/// On macOS, regular lookups stop finding a process when it starts to exit.
#[cfg(target_os = "macos")]
fn is_exiting(pid: u32) -> bool {
    /// Makes `proc_pidinfo` include processes that are exiting or zombies.
    const INCLUDE_EXITING: u64 = 1;

    let size = size_of::<libc::proc_bsdinfo>() as libc::c_int;
    // SAFETY: `proc_bsdinfo` is plain data for which all zeros is valid, and
    // `proc_pidinfo` writes at most `size` bytes to it.
    let (written, info) = unsafe {
        let mut info: libc::proc_bsdinfo = std::mem::zeroed();
        let written = libc::proc_pidinfo(
            pid as libc::c_int,
            libc::PROC_PIDTBSDINFO,
            INCLUDE_EXITING,
            (&raw mut info).cast(),
            size,
        );
        (written, info)
    };
    written == size && info.pbi_status != libc::SZOMB
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn is_exiting(_pid: u32) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::tests::entry;

    #[test]
    fn target_collects_all_ports_of_the_process() {
        let all = [
            entry(3000, "node", 7),
            entry(3001, "node", 7),
            entry(5432, "postgres", 8),
        ];
        let target = Target::new(&all[0], &all).unwrap();
        assert_eq!(target.ports, ["TCP 3000", "TCP 3001"]);
    }

    #[test]
    fn hidden_processes_cannot_be_targeted() {
        let mut hidden = entry(80, "nginx", 7);
        hidden.pid = None;
        assert_eq!(Target::new(&hidden, &[]), None);
    }

    #[test]
    fn never_signals_init_or_a_recycled_pid() {
        let init = entry(22, "systemd", 1);
        let error = Scanner::new()
            .unwrap()
            .kill(&Target::new(&init, &[]).unwrap(), false)
            .unwrap_err();
        assert!(error.to_string().contains("PID 1"));

        // Our own PID with someone else's start time: if the check is broken,
        // this test kills itself.
        let recycled = entry(3000, "node", std::process::id());
        let error = Scanner::new()
            .unwrap()
            .kill(&Target::new(&recycled, &[]).unwrap(), true)
            .unwrap_err();
        assert!(error.to_string().contains("already exited"));
    }
}
