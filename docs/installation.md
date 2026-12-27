# Installation

| With                                    | Linux | macOS | Windows | Needs          |
| --------------------------------------- | ----- | ----- | ------- | -------------- |
| [Install script](#install-script-linux-and-macos) | ✓ | ✓ |       | curl or wget   |
| [pip, pipx or uv](#pip-pipx-or-uv)      | ✓     | ✓     | ✓       | Python 3.8     |
| [npm](#npm)                             | ✓     | ✓     | ✓       | Node.js 18     |
| [cargo](#cargo)                         | ✓     | ✓     | ✓       | Rust 1.95      |
| [Download](#download)                   | ✓     | ✓     | ✓       |                |

All of them install the same `mole` command. Everything except cargo comes as a prebuilt binary for
x86-64 and ARM64; Windows on ARM runs the x86-64 one.

## Install script (Linux and macOS)

```sh
curl -fsSL https://raw.githubusercontent.com/Mr-Sunglasses/portmole/master/install.sh | sh
```

The script downloads the latest [release](https://github.com/Mr-Sunglasses/portmole/releases) for
your system, checks it against the release's SHA-256 checksums and copies the `mole` command to
`~/.local/bin`. It never uses `sudo`. If that directory is not in your `PATH`, it tells you what to
add to your shell profile.

The Linux binaries are statically linked, so they run on any distribution, including Alpine.

Environment variables change what it does. Set them for `sh`, not for `curl`:

| Variable               | Meaning                                         | Default        |
| ---------------------- | ----------------------------------------------- | -------------- |
| `PORTMOLE_VERSION`     | Release to install, e.g. `0.2.0`                | latest         |
| `PORTMOLE_INSTALL_DIR` | Where to put the binary                         | `~/.local/bin` |
| `PORTMOLE_BASE_URL`    | Download from this URL instead, e.g. a mirror   | GitHub         |

```sh
curl -fsSL https://raw.githubusercontent.com/Mr-Sunglasses/portmole/master/install.sh |
    PORTMOLE_VERSION=0.2.0 PORTMOLE_INSTALL_DIR="$HOME/bin" sh
```

To read the script before running it:

```sh
curl -fsSLO https://raw.githubusercontent.com/Mr-Sunglasses/portmole/master/install.sh
less install.sh
sh install.sh
```

Other programs are called `mole` too. The script never replaces one of those, and warns you if
another one comes first in your `PATH`.

## pip, pipx or uv

```sh
pipx install portmole       # or: uv tool install portmole
```

Both keep command-line tools apart from your other Python packages. Plain `pip install portmole`
works too, but many Linux distributions only allow that inside a virtual environment.

To try it without installing: `uvx --from portmole mole`

## npm

```sh
npm install -g portmole-cli
```

Mind the `-cli`: the npm package called `portmole` is an unrelated project.

To try it without installing: `npx portmole-cli`

## cargo

```sh
cargo install --locked portmole
```

This compiles it, which takes a minute or two. On macOS it also needs the Xcode Command Line Tools
(`xcode-select --install`). For the latest unreleased code:

```sh
cargo install --locked --git https://github.com/Mr-Sunglasses/portmole
```

## Download

Every [release](https://github.com/Mr-Sunglasses/portmole/releases) has archives for all platforms.
Unpack the one for yours and put `mole` (`mole.exe` on Windows) in a directory that is in your
`PATH`.

## Update and uninstall

| Installed with | Update                               | Uninstall                       |
| -------------- | ------------------------------------ | ------------------------------- |
| Install script | run it again                         | `rm ~/.local/bin/mole`          |
| pipx           | `pipx upgrade portmole`              | `pipx uninstall portmole`       |
| uv             | `uv tool upgrade portmole`           | `uv tool uninstall portmole`    |
| pip            | `pip install --upgrade portmole`     | `pip uninstall portmole`        |
| npm            | `npm install -g portmole-cli@latest` | `npm uninstall -g portmole-cli` |
| cargo          | `cargo install --locked portmole`    | `cargo uninstall portmole`      |

portmole stores nothing else on your system.
