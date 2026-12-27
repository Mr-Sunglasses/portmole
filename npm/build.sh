#!/bin/sh
# Assembles the npm package from release archives: npm/build.sh ARCHIVES OUTPUT
#
# All platforms go into one package. That is a few megabytes, but it needs
# neither an install script nor a separate package for each platform.
set -eu

archives=$1
output=$2
root=$(cd "$(dirname "$0")/.." && pwd)

mkdir -p "$output"
cp "$root/npm/package.json" "$root/npm/mole.js" "$root/README.md" "$root"/LICENSE-* "$output"

# add PLATFORM ARCHIVE, where PLATFORM is Node's name for it
add() {
    mkdir -p "$output/bin/$1"
    case "$2" in
        *.zip) python3 -m zipfile -e "$archives/$2" "$output/bin/$1" ;;
        *) tar -xzf "$archives/$2" -C "$output/bin/$1" ;;
    esac
}
add linux-x64 portmole-x86_64-unknown-linux-musl.tar.gz
add linux-arm64 portmole-aarch64-unknown-linux-musl.tar.gz
add darwin-x64 portmole-x86_64-apple-darwin.tar.gz
add darwin-arm64 portmole-aarch64-apple-darwin.tar.gz
add win32-x64 portmole-x86_64-pc-windows-msvc.zip

version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n 1)
cd "$output"
npm pkg set "version=$version"
