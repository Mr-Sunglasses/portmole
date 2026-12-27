//! Runs the real binary against real sockets and processes.

use std::{
    env,
    io::{BufRead, BufReader},
    net::{TcpListener, UdpSocket},
    process::{Child, Command, Output, Stdio},
    thread,
    time::Duration,
};

fn portmole(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_portmole"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

/// Not a test of its own: `Victim` runs it in a child process to have something
/// that occupies a port and can be killed.
#[test]
#[ignore = "helper process"]
fn victim_process() {
    if env::var_os("PORTMOLE_VICTIM").is_none() {
        return;
    }
    // Many threads take a moment to tear down, which catches portmole reporting
    // the process as gone when only its main thread is.
    for _ in 0..64 {
        thread::spawn(|| thread::sleep(Duration::from_secs(30)));
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    println!("\nport={}", listener.local_addr().unwrap().port());
    thread::sleep(Duration::from_secs(30));
}

struct Victim {
    child: Child,
    port: String,
}

impl Victim {
    fn spawn() -> Self {
        let mut child = Command::new(env::current_exe().unwrap())
            .args(["--ignored", "--exact", "--nocapture", "victim_process"])
            .env("PORTMOLE_VICTIM", "1")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let port = BufReader::new(child.stdout.take().unwrap())
            .lines()
            .find_map(|line| Some(line.unwrap().strip_prefix("port=")?.to_owned()))
            .expect("victim should report its port");
        Self { child, port }
    }

    fn is_running(&mut self) -> bool {
        self.child.try_wait().unwrap().is_none()
    }
}

impl Drop for Victim {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn lists_ports_as_json() {
    let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = tcp.local_addr().unwrap().port();
    let output = portmole(&["list", "--tcp", "--json", &port.to_string()]);
    assert!(output.status.success());

    let entries: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(entries.as_array().unwrap().len(), 1);
    assert_eq!(entries[0]["port"], port);
    assert_eq!(entries[0]["protocol"], "tcp");
    assert_eq!(entries[0]["address"], "127.0.0.1");
    assert_eq!(entries[0]["pid"], std::process::id());
}

#[test]
fn prints_a_plain_table_when_piped() {
    let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = udp.local_addr().unwrap().port().to_string();
    for args in [&["list", "--udp", &port][..], &["--udp", &port]] {
        let output = portmole(args);
        assert!(output.status.success());
        let text = stdout(&output);
        assert!(text.starts_with("PORT") && text.contains(&port), "{text}");
        assert!(!text.contains('\x1b'), "no colors in a pipe");
    }
}

#[test]
fn free_ports_exit_with_failure() {
    let port = {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        socket.local_addr().unwrap().port().to_string()
    };
    let output = portmole(&["list", "--tcp", "--json", &port]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output).trim(), "[]");

    let output = portmole(&["kill", "--tcp", "--yes", &port]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Nothing is using port"));
}

#[test]
fn kills_only_when_confirmed() {
    let mut victim = Victim::spawn();

    let output = portmole(&["kill", "--tcp", &victim.port]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("--yes"));
    assert!(victim.is_running());

    let output = portmole(&["kill", "--tcp", "--yes", &victim.port]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).starts_with("Killed "));
}

/// Once portmole says that a process is gone, it has to be. Being early is a
/// matter of luck, so try repeatedly.
#[test]
fn waits_until_the_process_is_really_gone() {
    for flags in ["-y", "-fy"] {
        for round in 0..20 {
            let mut victim = Victim::spawn();
            let output = portmole(&["kill", "--tcp", flags, &victim.port]);
            assert!(output.status.success(), "{}", stderr(&output));
            assert!(!victim.is_running(), "kill {flags}, round {round}");
        }
    }
}

#[test]
fn rejects_bad_ports() {
    for port in ["0", "70000", "http", "20-10"] {
        assert_eq!(portmole(&["list", port]).status.code(), Some(2), "{port}");
    }
}
