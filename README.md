<p align="center">
    <img src="artwork/logo.png" alt="A mole with a cowboy hat and a magnifying glass" width="280">
</p>

<h1 align="center">portmole</h1>

<p align="center">A tiny (and pretty) program for viewing + killing ports.</p>

<p align="center">
    <a href="https://github.com/Mr-Sunglasses/portmole/actions/workflows/ci.yml"><img src="https://github.com/Mr-Sunglasses/portmole/actions/workflows/ci.yml/badge.svg?branch=master" alt="CI"></a>
    <a href="https://github.com/Mr-Sunglasses/portmole/releases"><img src="https://img.shields.io/github/v/release/Mr-Sunglasses/portmole" alt="Latest release"></a>
    <a href="https://github.com/Mr-Sunglasses/portmole/issues"><img src="https://img.shields.io/github/issues/Mr-Sunglasses/portmole" alt="Open issues"></a>
</p>

```
        _____
     __|_____|__
    '-._______.-'     portmole 0.2.0
 .-.  / o   o \       A tiny (and pretty) program for viewing + killing ports.
(   )=(  (_)  )=
 '-'\  \  v  /        2 listening on the network, 2 local only
~~^~~\(")~~~(")~^~~
╭ Occupied Ports 4 ──────────────────────────────────────────── TCP+UDP · by port ╮
│PORT▾  PROTO   ADDRESS    PID    PROCESS    USER   COMMAND                       │
│3000   TCP     0.0.0.0    48213  node       mole   node server.js                │
│5353   UDP     0.0.0.0    -      -          avahi  -                             │
│5432   TCP     127.0.0.1  1201   postgres   mole   postgres -D /srv/data         │
│8000   TCP     127.0.0.1  50977  python3    mole   python3 -m http.server        │
╰─────────────────────────────────────────────────────────────────────────────────╯
 0.0.0.0:3000 listening on the network  node server.js
 x kill  / filter  s sort  p protocol  ? help  q quit
```

- **Sees every port:** TCP and UDP, IPv4 and IPv6. On Linux that includes ports held by other users.
- **Kills safely:** asks first, shows what else the process is serving, and tells you if it refuses to exit.
- **Self-contained:** one small binary that reads the system's socket table directly, no `lsof` needed.
- **Scriptable:** plain tables, JSON and meaningful exit codes.

## Install

On Linux and macOS:

```sh
curl -fsSL https://raw.githubusercontent.com/Mr-Sunglasses/portmole/master/install.sh | sh
```

This verifies the download's checksum and installs the `mole` command to
`~/.local/bin`, without `sudo`. For Windows,
building from source and other options, see [Installation](docs/installation.md).

## Use

```sh
mole                    # interactive view of all occupied ports
mole node               # the same, filtered to "node"

mole list               # print a table
mole list 3000 8000-8100
mole list --tcp --json

mole kill 3000          # ask whatever is on port 3000 to exit
mole kill 3000 --yes    # without confirmation
mole kill 3000 --force  # kill it immediately
```

In the interactive view, press `x` to kill, `/` to filter and `?` for all keys.

## Documentation

- [Installation](docs/installation.md): all install options, updating and uninstalling
- [Usage](docs/usage.md): keys, commands, JSON output and exit codes
- [Troubleshooting](docs/troubleshooting.md): missing processes, permissions, stubborn processes
- [Development](docs/development.md): building, testing, code layout and releasing

## Contributing

Issues and pull requests are welcome. [Development](docs/development.md) explains how to get started.
