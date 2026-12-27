# Installation

## Install script (Linux and macOS)

```sh
curl -fsSL https://raw.githubusercontent.com/Mr-Sunglasses/portmole/master/install.sh | sh
```

The script downloads the latest [release](https://github.com/Mr-Sunglasses/portmole/releases) for
your system, checks it against the release's SHA-256 checksums and copies the `mole` command to
`~/.local/bin`. It never uses `sudo`. If that directory is not in your `PATH`, it tells you what to
add to your shell profile.

Prebuilt binaries exist for x86-64 and ARM64. The Linux ones are statically linked, so they run on
any distribution, including Alpine.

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

## Windows

Download `portmole-x86_64-pc-windows-msvc.zip` from the
[releases page](https://github.com/Mr-Sunglasses/portmole/releases), unpack it and put
`mole.exe` in a directory that is in your `PATH`.

## From source

With [Rust](https://rustup.rs) 1.95 or newer:

```sh
cargo install --locked --git https://github.com/Mr-Sunglasses/portmole
```

On macOS this also needs the Xcode Command Line Tools (`xcode-select --install`).

## Update

Run the install script again, or repeat the `cargo install` command.

## Uninstall

portmole is a single file and stores nothing else:

```sh
rm ~/.local/bin/mole     # install script
cargo uninstall portmole     # cargo
```
