# Usage

`mole --help` and `mole <command> --help` list every option.

## Interactive view

```sh
mole [FILTER]... [--tcp | --udp] [--interval SECONDS] [--no-animation]
```

Shows all listening TCP ports and bound UDP ports, and refreshes every 2 seconds unless
`--interval` says otherwise. When the output is not a terminal, it prints a table and exits, like
`mole list`.

| Key                     | Action                                |
| ----------------------- | ------------------------------------- |
| `↑` `↓` or `k` `j`      | Move                                  |
| `PgUp` `PgDn`           | Move by ten rows                      |
| `g` `G` or `Home` `End` | Go to the first or last row           |
| `/`                     | Filter; `Enter` keeps it, `Esc` clears it |
| `s`                     | Sort by port, process, PID or user    |
| `p`                     | Show TCP, UDP or both                 |
| `x`, `Enter` or `Del`   | Kill the process, after confirmation  |
| `X`                     | Force kill the process, after confirmation |
| `r`                     | Refresh now                           |
| `Esc`                   | Clear the filter, or quit             |
| `?`                     | Help                                  |
| `q` or `Ctrl+C`         | Quit                                  |

The filter ignores case and searches the protocol, address, port, PID, process, user and command.
With several words, all of them have to match: `node 3000`.

An address in green can only be reached from your own machine. One in yellow listens on the network,
although a firewall may still block it.

The mole at the top needs a terminal of at least 60×22; in smaller ones, the ports get its space.
It digs while a process is shutting down, and its face shows how that went. `--no-animation` keeps
it still, which also saves traffic on a slow SSH connection.

## `mole list`

```sh
mole list [PORT]... [--tcp | --udp] [--json]
```

Prints a table of the given ports, or of all ports. Ports can be ranges such as `8000-8100`.
`ls` is short for `list`. Colors are left out when the output is piped or `NO_COLOR` is set.

`--json` prints an array of objects:

```json
[
  {
    "protocol": "tcp",
    "address": "127.0.0.1",
    "port": 8000,
    "pid": 50977,
    "process": "python3",
    "command": "python3 -m http.server",
    "user": "mole"
  }
]
```

`pid`, `process`, `command` and `user` are `null` when they are not known, see
[Troubleshooting](troubleshooting.md#a-port-shows-no-process). A port held by several processes, or
on several addresses, appears once for each.

## `mole kill`

```sh
mole kill PORT... [--tcp | --udp] [--force] [--yes]
```

Asks the processes on the given ports to exit (`SIGTERM`) and waits up to 3 seconds for them to do
so. Each process is killed once, even if it holds several of the ports.

- `--force`, `-f` ends the process immediately (`SIGKILL`), so it cannot save its work or clean up.
- `--yes`, `-y` skips the confirmation. It is required when there is no terminal to ask on.

Windows has no equivalent of `SIGTERM`, so there both variants end the process immediately.

portmole never kills PID 1. It holds ports on behalf of services, so stop the service instead.

## Exit codes

| Code | `list`                    | `kill`                                            |
| ---- | ------------------------- | ------------------------------------------------- |
| 0    | At least one port matched | Every port was in use, and every process is gone  |
| 1    | Nothing matched, or error | A port was not in use, or a process was not killed |
| 2    | Invalid arguments         | Invalid arguments                                 |

## Examples

Free a port before starting a server, whether or not it is in use:

```sh
mole kill 3000 --tcp --yes || true
```

Wait until a server is up:

```sh
until mole list 5432 --tcp >/dev/null 2>&1; do sleep 1; done
```

Show everything that listens on the network rather than just locally:

```sh
mole list --json | jq '.[] | select(.address == "0.0.0.0" or .address == "::")'
```
