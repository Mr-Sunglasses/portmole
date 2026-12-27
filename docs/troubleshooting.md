# Troubleshooting

## A port shows no process

The operating system hides other users' processes from you. On Linux, portmole still shows the port
and the user it belongs to; on macOS such ports may be missing entirely. Run it with elevated
privileges to see everything:

```sh
sudo "$(command -v portmole)"
```

The full path is needed because `sudo` usually does not search `~/.local/bin`.

On Linux, a port can also have no process at all, for example when the kernel itself holds it
(NFS, WireGuard).

## "try again with elevated privileges"

The process belongs to another user. Use `sudo` as above.

## "is still running"

The process ignored the request to exit, or needs longer than 3 seconds to shut down. Give it a
moment, then force it with `X` in the interactive view or `portmole kill --force`.

## The port is in use again right after a kill

Something restarts the process, such as systemd, Docker or a development server's watcher. Stop it
there instead, for example with `systemctl stop` or `docker stop`.

## "refusing to kill PID 1"

The init system holds the port for a service that starts on demand. On Linux, find the unit with
`systemctl list-sockets` and stop that.

## The user is a number

That user ID has no name on this system, which is common for processes in containers.

## `portmole: command not found`

The install directory is not in your `PATH`. Add this to your shell profile and open a new terminal:

```sh
export PATH="$HOME/.local/bin:$PATH"
```
