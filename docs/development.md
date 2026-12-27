# Development

You need [Rust](https://rustup.rs) 1.95 or newer, and on macOS the Xcode Command Line Tools.

```sh
cargo run                                   # interactive view
cargo run -- list --json                    # any other command
cargo test                                  # unit and end-to-end tests
cargo fmt && cargo clippy --all-targets     # format and lint
tests/install.sh target/debug/mole      # test the install script
```

CI runs all of this on Linux, macOS and Windows.

## Code layout

| File             | Contents                                                       |
| ---------------- | -------------------------------------------------------------- |
| `src/main.rs`    | Command line, and the `list` and `kill` commands               |
| `src/ports.rs`   | `Scanner`, which finds occupied ports and their processes      |
| `src/kill.rs`    | Killing a process and waiting for it to exit                   |
| `src/list.rs`    | Table and JSON output                                          |
| `src/app.rs`     | State, keys and event loop of the interactive view             |
| `src/ui.rs`      | Drawing the interactive view                                   |
| `src/logo.rs`    | The animated mole                                              |
| `tests/cli.rs`   | End-to-end tests with real sockets and processes               |
| `install.sh`     | Install script, tested by `tests/install.sh`                   |
| `npm/`           | npm package: a small launcher for the prebuilt binaries        |
| `pyproject.toml` | pip package: the binary in a wheel, built by maturin           |

[netstat2](https://crates.io/crates/netstat2) reads the socket table,
[sysinfo](https://crates.io/crates/sysinfo) looks up and signals processes, and
[ratatui](https://ratatui.rs) draws the interface.

## Things to keep in mind

- **PIDs get reused.** A `Target` therefore includes the process's start time, which is checked
  again right before the signal is sent.
- **Process names are untrusted.** A process can put escape sequences in its name or arguments, so
  `sanitize` in `src/ports.rs` removes control characters before anything is displayed.
- **`Enter` must not confirm a kill.** It also opens the dialog, so a double press would be enough
  to kill something.

See [Releasing](releasing.md) for how to publish a new version.
