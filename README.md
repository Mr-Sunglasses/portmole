<p align="center">
    <img src="https://raw.githubusercontent.com/Mr-Sunglasses/portmole/master/artwork/logo.png" alt="A mole with a cowboy hat and a magnifying glass" width="280">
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

Pick whichever you already use. All of them install the `mole` command:

| With  | Run                                                                                                |
| ----- | -------------------------------------------------------------------------------------------------- |
| curl  | `curl -fsSL https://raw.githubusercontent.com/Mr-Sunglasses/portmole/master/install.sh \| sh`      |
| cargo | `cargo install --locked portmole`                                                                  |
| pip   | `pip install portmole`, or `pipx install portmole`, or `uv tool install portmole`                  |
| npm   | `npm install -g portmole-cli`                                                                      |

On npm, the name is `portmole-cli`: the package called `portmole` there is an unrelated project.
[Installation](https://github.com/Mr-Sunglasses/portmole/blob/master/docs/installation.md) has the
details, including Windows, updating and uninstalling.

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

- [Installation](https://github.com/Mr-Sunglasses/portmole/blob/master/docs/installation.md): all install options, updating and uninstalling
- [Usage](https://github.com/Mr-Sunglasses/portmole/blob/master/docs/usage.md): keys, commands, JSON output and exit codes
- [Troubleshooting](https://github.com/Mr-Sunglasses/portmole/blob/master/docs/troubleshooting.md): missing processes, permissions, stubborn processes
- [Development](https://github.com/Mr-Sunglasses/portmole/blob/master/docs/development.md): building, testing and code layout
- [Releasing](https://github.com/Mr-Sunglasses/portmole/blob/master/docs/releasing.md): publishing a new version everywhere

## Contributing

Issues and pull requests are welcome. [Development](https://github.com/Mr-Sunglasses/portmole/blob/master/docs/development.md) explains how to get started.

## License

Licensed under either the [MIT License](https://github.com/Mr-Sunglasses/portmole/blob/master/LICENSE-MIT)
or the [Apache License 2.0](https://github.com/Mr-Sunglasses/portmole/blob/master/LICENSE-APACHE), at
your option. Contributions are accepted under the same terms.
