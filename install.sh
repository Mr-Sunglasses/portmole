#!/bin/sh
# Installs portmole, which provides the `mole` command, from a prebuilt release:
#
#   curl -fsSL https://raw.githubusercontent.com/Mr-Sunglasses/portmole/master/install.sh | sh
#
# Settings (environment variables):
#   PORTMOLE_VERSION       release to install, e.g. 0.2.0 (default: latest)
#   PORTMOLE_INSTALL_DIR   where to put the binary (default: ~/.local/bin)
#   PORTMOLE_BASE_URL      download from here instead of GitHub, e.g. a mirror
set -eu

REPO_URL="https://github.com/Mr-Sunglasses/portmole"

say() {
    printf 'portmole: %s\n' "$*"
}

fail() {
    printf 'portmole: %s\n' "$*" >&2
    exit 1
}

has() {
    command -v "$1" >/dev/null 2>&1
}

detect_target() {
    os=$(uname -s)
    arch=$(uname -m)
    case "$arch" in
        x86_64 | amd64) arch=x86_64 ;;
        aarch64 | arm64) arch=aarch64 ;;
        *) fail "no prebuilt binary for $arch, install with: cargo install --locked portmole" ;;
    esac
    case "$os" in
        Linux) echo "$arch-unknown-linux-musl" ;;
        Darwin) echo "$arch-apple-darwin" ;;
        MINGW* | MSYS* | CYGWIN*) fail "on Windows, download the zip from $REPO_URL/releases" ;;
        *) fail "no prebuilt binary for $os, install with: cargo install --locked portmole" ;;
    esac
}

# download URL FILE
download() {
    if has curl; then
        curl -fsSL --retry 3 -o "$2" "$1"
    elif has wget; then
        wget -q -O "$2" "$1"
    else
        fail "curl or wget is required"
    fi
}

sha256() {
    if has sha256sum; then
        sha256sum "$1" | cut -d ' ' -f 1
    elif has shasum; then
        shasum -a 256 "$1" | cut -d ' ' -f 1
    else
        fail "sha256sum or shasum is required to verify the download"
    fi
}

# Everything runs from here, so a download that is cut off does nothing.
main() {
    target=$(detect_target)
    archive="portmole-$target.tar.gz"

    version=${PORTMOLE_VERSION:-latest}
    if [ -n "${PORTMOLE_BASE_URL:-}" ]; then
        base_url=${PORTMOLE_BASE_URL%/}
    elif [ "$version" = latest ]; then
        base_url="$REPO_URL/releases/latest/download"
    else
        base_url="$REPO_URL/releases/download/v${version#v}"
    fi

    install_dir=${PORTMOLE_INSTALL_DIR:-${HOME:?HOME is not set}/.local/bin}

    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    trap 'exit 1' HUP INT TERM

    say "downloading $archive ($version)"
    download "$base_url/$archive" "$tmp/$archive" ||
        fail "could not download $base_url/$archive"
    download "$base_url/SHA256SUMS" "$tmp/SHA256SUMS" ||
        fail "could not download $base_url/SHA256SUMS"

    expected=$(awk -v name="$archive" '$2 == name { print $1 }' "$tmp/SHA256SUMS")
    [ -n "$expected" ] || fail "SHA256SUMS does not list $archive"
    actual=$(sha256 "$tmp/$archive")
    [ "$expected" = "$actual" ] ||
        fail "checksum mismatch, nothing was installed (expected $expected, got $actual)"

    tar -xzf "$tmp/$archive" -C "$tmp" mole
    chmod 755 "$tmp/mole"
    "$tmp/mole" --version >/dev/null || fail "the downloaded binary does not run on this system"

    # Other programs are called mole too, so only ever replace our own.
    if [ -e "$install_dir/mole" ] && ! grep -q portmole "$install_dir/mole"; then
        fail "$install_dir/mole is a different program, set PORTMOLE_INSTALL_DIR to choose another directory"
    fi

    mkdir -p "$install_dir" || fail "could not create $install_dir"
    # Copy next to the destination, then rename, so that a running mole can
    # be replaced and an interrupted install never leaves half a binary.
    staged="$install_dir/.mole.$$"
    if ! cp "$tmp/mole" "$staged" || ! mv -f "$staged" "$install_dir/mole"; then
        rm -f "$staged"
        fail "could not write to $install_dir, set PORTMOLE_INSTALL_DIR to choose another directory"
    fi
    say "installed $("$install_dir/mole" --version) to $install_dir/mole"

    case ":$PATH:" in
        *":$install_dir:"*)
            found=$(command -v mole || true)
            [ "$found" = "$install_dir/mole" ] ||
                say "warning: \`mole\` runs $found instead, because it comes first in your PATH"
            ;;
        *) say "$install_dir is not in your PATH, add this to your shell profile:
    export PATH=\"$install_dir:\$PATH\"" ;;
    esac
}

main "$@"
