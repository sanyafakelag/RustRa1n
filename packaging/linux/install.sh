#!/bin/sh
# Install an existing release or stage it with DESTDIR for packaging.
set -eu
cd "$(dirname "$0")/../.."
prefix=${PREFIX:-"$HOME/.local"}
dest=${DESTDIR:-}$prefix
id=org.rustra1n.RustRa1n
binary=${CARGO_TARGET_DIR:-target}/release/rustra1n
case "$prefix" in
    /*) ;;
    *) echo "PREFIX must be an absolute path" >&2; exit 1 ;;
esac
case "$prefix" in
    *[!a-zA-Z0-9_./' '+-]*) echo "Unsupported character in PREFIX" >&2; exit 1 ;;
esac
test -x "$binary" || { echo "Run cargo build --release first" >&2; exit 1; }
install -Dm755 "$binary" "$dest/bin/rustra1n"
install -Dm644 github/docs/assets/logo.svg "$dest/share/icons/hicolor/scalable/apps/$id.svg"
install -d "$dest/share/applications"
sed "s|^Exec=.*|Exec=\"$prefix/bin/rustra1n\"|" "packaging/linux/$id.desktop" > "$dest/share/applications/$id.desktop"
chmod 644 "$dest/share/applications/$id.desktop"
