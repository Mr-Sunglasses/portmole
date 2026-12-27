//! Discovers which ports are occupied and which processes occupy them.

use std::{
    collections::HashSet,
    fmt,
    net::{IpAddr, SocketAddr},
    str::FromStr,
};

use anyhow::{Context, Result};
use netstat2::{
    AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, SocketInfo, TcpState, get_sockets_info,
};
use serde::Serialize;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind, Users};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Tcp,
    Udp,
}

impl fmt::Display for Protocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Self::Tcp => "TCP",
            Self::Udp => "UDP",
        })
    }
}

/// Which protocols to show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProtocolFilter {
    #[default]
    All,
    Tcp,
    Udp,
}

impl ProtocolFilter {
    pub fn matches(self, protocol: Protocol) -> bool {
        match self {
            Self::All => true,
            Self::Tcp => protocol == Protocol::Tcp,
            Self::Udp => protocol == Protocol::Udp,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::All => Self::Tcp,
            Self::Tcp => Self::Udp,
            Self::Udp => Self::All,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "TCP+UDP",
            Self::Tcp => "TCP",
            Self::Udp => "UDP",
        }
    }
}

/// A single port or an inclusive range, written `3000` or `3000-3010`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PortRange {
    start: u16,
    end: u16,
}

impl PortRange {
    pub fn contains(&self, port: u16) -> bool {
        (self.start..=self.end).contains(&port)
    }
}

impl fmt::Display for PortRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.start == self.end {
            write!(f, "{}", self.start)
        } else {
            write!(f, "{}-{}", self.start, self.end)
        }
    }
}

impl FromStr for PortRange {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parse = |part: &str| match part.trim().parse::<u16>() {
            Ok(port) if port > 0 => Ok(port),
            _ => Err(format!("`{part}` is not a port number (1-65535)")),
        };
        let (start, end) = match s.split_once('-') {
            Some((start, end)) => (parse(start)?, parse(end)?),
            None => (parse(s)?, parse(s)?),
        };
        if start > end {
            return Err(format!("range is backwards, did you mean `{end}-{start}`?"));
        }
        Ok(Self { start, end })
    }
}

/// One occupied port, as held by one process.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PortEntry {
    pub protocol: Protocol,
    pub address: IpAddr,
    pub port: u16,
    /// `None` when the owning process belongs to someone else and we lack the
    /// privileges to look it up.
    pub pid: Option<u32>,
    pub process: Option<String>,
    pub command: Option<String>,
    pub user: Option<String>,
    /// Seconds since the epoch. Together with `pid` this identifies a process
    /// even if the PID is later reused.
    #[serde(skip)]
    pub start_time: Option<u64>,
}

/// What makes a row "the same row" between two scans.
pub type EntryKey = (Protocol, u16, IpAddr, Option<u32>);

impl PortEntry {
    pub fn key(&self) -> EntryKey {
        (self.protocol, self.port, self.address, self.pid)
    }

    pub fn socket(&self) -> SocketAddr {
        SocketAddr::new(self.address, self.port)
    }

    /// Whether other machines may be able to reach this port.
    pub fn is_exposed(&self) -> bool {
        !self.address.to_canonical().is_loopback()
    }

    /// Case-insensitive search; every whitespace-separated term must match.
    pub fn matches(&self, query: &str) -> bool {
        let haystack = format!(
            "{} {} {} {} {} {}",
            self.protocol,
            self.socket(),
            self.pid.map(|pid| pid.to_string()).unwrap_or_default(),
            self.process.as_deref().unwrap_or_default(),
            self.user.as_deref().unwrap_or_default(),
            self.command.as_deref().unwrap_or_default(),
        )
        .to_lowercase();
        query
            .to_lowercase()
            .split_whitespace()
            .all(|term| haystack.contains(term))
    }
}

pub struct Scanner {
    pub(crate) system: System,
    users: Users,
}

impl Scanner {
    pub fn new() -> Result<Self> {
        Ok(Self {
            system: System::new().context("could not read system information")?,
            users: Users::new_with_refreshed_list().context("could not list users")?,
        })
    }

    /// Lists listening TCP sockets and bound UDP sockets, sorted by port.
    pub fn scan(&mut self) -> Result<Vec<PortEntry>> {
        let mut sockets = get_sockets_info(
            AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
            ProtocolFlags::TCP | ProtocolFlags::UDP,
        )
        .context("could not read the system's socket table")?;
        sockets.retain(|socket| {
            socket.local_port() != 0
                && match &socket.protocol_socket_info {
                    ProtocolSocketInfo::Tcp(tcp) => tcp.state == TcpState::Listen,
                    ProtocolSocketInfo::Udp(_) => true,
                }
        });

        let pids: HashSet<Pid> = sockets
            .iter()
            .flat_map(|socket| &socket.associated_pids)
            .map(|&pid| Pid::from_u32(pid))
            .collect();
        let pids: Vec<Pid> = pids.into_iter().collect();
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&pids),
            true,
            ProcessRefreshKind::nothing()
                .with_cmd(UpdateKind::Always)
                .with_user(UpdateKind::Always)
                .without_tasks(),
        );

        let mut entries = Vec::with_capacity(sockets.len());
        for socket in &sockets {
            if socket.associated_pids.is_empty() {
                entries.push(self.entry(socket, None));
            }
            for &pid in &socket.associated_pids {
                entries.push(self.entry(socket, Some(pid)));
            }
        }
        entries.sort_by_key(|entry| (entry.port, entry.key()));
        // SO_REUSEPORT lets one process bind the same address several times.
        entries.dedup_by_key(|entry| entry.key());
        Ok(entries)
    }

    fn entry(&self, socket: &SocketInfo, pid: Option<u32>) -> PortEntry {
        let process = pid.and_then(|pid| self.system.process(Pid::from_u32(pid)));
        let user = match process.and_then(|process| process.user_id()) {
            Some(uid) => Some(self.user_name(uid)),
            None => self.socket_owner(socket),
        };
        PortEntry {
            protocol: match socket.protocol_socket_info {
                ProtocolSocketInfo::Tcp(_) => Protocol::Tcp,
                ProtocolSocketInfo::Udp(_) => Protocol::Udp,
            },
            address: socket.local_addr(),
            port: socket.local_port(),
            pid,
            process: process.map(|process| sanitize(&process.name().to_string_lossy())),
            command: process
                .map(|process| {
                    let args: Vec<_> = process.cmd().iter().map(|a| a.to_string_lossy()).collect();
                    sanitize(&args.join(" "))
                })
                .filter(|command| !command.is_empty()),
            user,
            start_time: process.map(|process| process.start_time()),
        }
    }

    fn user_name(&self, uid: &sysinfo::Uid) -> String {
        match self.users.get_user_by_id(uid) {
            Some(user) => sanitize(user.name()),
            None => uid.to_string(),
        }
    }

    /// Linux records the owner on the socket itself, so it is known even when
    /// the process is not visible to us.
    #[cfg(target_os = "linux")]
    fn socket_owner(&self, socket: &SocketInfo) -> Option<String> {
        let uid = socket.uid.to_string().parse().ok()?;
        Some(self.user_name(&uid))
    }

    #[cfg(not(target_os = "linux"))]
    fn socket_owner(&self, _socket: &SocketInfo) -> Option<String> {
        None
    }
}

/// Processes choose their own names and arguments, so strip control characters
/// before they can reach the terminal as escape sequences.
fn sanitize(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_owned()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn entry(port: u16, process: &str, pid: u32) -> PortEntry {
        PortEntry {
            protocol: Protocol::Tcp,
            address: "127.0.0.1".parse().unwrap(),
            port,
            pid: Some(pid),
            process: Some(process.into()),
            command: Some(format!("/usr/bin/{process} --serve")),
            user: Some("mole".into()),
            start_time: Some(1),
        }
    }

    #[test]
    fn parses_ports_and_ranges() {
        let single: PortRange = "3000".parse().unwrap();
        assert!(single.contains(3000) && !single.contains(3001));

        let range: PortRange = "3000-3010".parse().unwrap();
        assert!(range.contains(3000) && range.contains(3010) && !range.contains(3011));

        for bad in ["", "0", "65536", "http", "10-", "-10", "20-10"] {
            assert!(bad.parse::<PortRange>().is_err(), "{bad:?} should fail");
        }
    }

    #[test]
    fn search_requires_every_term() {
        let entry = entry(8080, "Node", 42);
        assert!(entry.matches(""));
        assert!(entry.matches("8080"));
        assert!(entry.matches("node MOLE"));
        assert!(!entry.matches("node postgres"));
    }

    #[test]
    fn loopback_is_not_exposed() {
        let mut entry = entry(80, "nginx", 1);
        for (address, exposed) in [
            ("127.0.0.53", false),
            ("::1", false),
            ("::ffff:127.0.0.1", false),
            ("0.0.0.0", true),
            ("::", true),
            ("192.168.1.2", true),
        ] {
            entry.address = address.parse().unwrap();
            assert_eq!(entry.is_exposed(), exposed, "{address}");
        }
    }

    #[test]
    fn strips_terminal_escapes() {
        assert_eq!(sanitize("evil\x1b[2J\nname\0"), "evil [2J name");
    }

    #[test]
    fn finds_our_own_sockets() {
        let tcp = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let entries = Scanner::new().unwrap().scan().unwrap();

        for (protocol, socket) in [
            (Protocol::Tcp, tcp.local_addr().unwrap()),
            (Protocol::Udp, udp.local_addr().unwrap()),
        ] {
            let found = entries
                .iter()
                .find(|entry| entry.protocol == protocol && entry.socket() == socket)
                .expect("socket should be listed");
            assert_eq!(found.pid, Some(std::process::id()));
            assert!(found.process.is_some() && found.start_time.is_some());
        }
    }
}
