#!/bin/sh
# Tests install.sh against a fake release: tests/install.sh PATH_TO_MOLE
set -eu

binary=$1
installer=$(dirname "$0")/../install.sh
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

case "$(uname -s)" in
    Darwin) os=apple-darwin ;;
    *) os=unknown-linux-musl ;;
esac
case "$(uname -m)" in
    arm64 | aarch64) arch=aarch64 ;;
    *) arch=x86_64 ;;
esac
archive="portmole-$arch-$os.tar.gz"

sum() {
    if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi
}

mkdir "$tmp/release"
cp "$binary" "$tmp/mole"
tar -czf "$tmp/release/$archive" -C "$tmp" mole
(cd "$tmp/release" && sum "$archive" >SHA256SUMS)

export PORTMOLE_BASE_URL="file://$tmp/release"
export PORTMOLE_INSTALL_DIR="$tmp/a dir/bin"

echo "--- installs, and installs again over itself"
sh "$installer"
sh "$installer"
"$PORTMOLE_INSTALL_DIR/mole" --version
[ "$(ls -A "$PORTMOLE_INSTALL_DIR")" = mole ]

echo "--- warns when another mole comes first in PATH"
mkdir "$tmp/other"
printf '#!/bin/sh\n' >"$tmp/other/mole"
chmod +x "$tmp/other/mole"
PATH="$tmp/other:$PORTMOLE_INSTALL_DIR:$PATH" sh "$installer" | grep "runs $tmp/other/mole instead"

echo "--- does not replace a different mole"
if PORTMOLE_INSTALL_DIR="$tmp/other" sh "$installer"; then
    echo "replaced a different program" >&2
    exit 1
fi
[ "$(cat "$tmp/other/mole")" = '#!/bin/sh' ]

echo "--- rejects a tampered download"
export PORTMOLE_INSTALL_DIR="$tmp/tampered"
echo tampered >>"$tmp/release/$archive"
if sh "$installer"; then
    echo "installed a tampered archive" >&2
    exit 1
fi
[ ! -e "$PORTMOLE_INSTALL_DIR" ]

echo "--- reports a missing release"
export PORTMOLE_BASE_URL="file://$tmp/nowhere"
if sh "$installer"; then
    echo "installed from nowhere" >&2
    exit 1
fi

echo "--- a truncated script does nothing"
sed '$d' "$installer" >"$tmp/truncated.sh"
[ -z "$(sh "$tmp/truncated.sh")" ]

echo "all installer tests passed"
