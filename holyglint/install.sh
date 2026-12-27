#!/bin/sh
# Builds HolyGlint and sets it up in your home folder. The login entry needs sudo, so that command is only printed.
set -eu
REPO=$(dirname "$(dirname "$(realpath "$0")")")
DATA=${XDG_DATA_HOME:-$HOME/.local/share}
DEST=${DEST:-$DATA/holyglint}

installed=$(dpkg-query -W -f '${Version}' cosmic-comp)
base=$(cat "$REPO/holyglint/based-on")
if [ "${installed##*~}" != "$base" ]; then
    echo "This HolyGlint is made for cosmic-comp $base, but yours is ${installed##*~}." >&2
    echo "Get a HolyGlint version that matches, otherwise parts of your desktop may not work together." >&2
    exit 1
fi

cd "$REPO"
# One after the other: built together, the app would switch on features in the display program that COSMIC leaves off.
cargo build --release --locked -p cosmic-comp
# Cosmic Plus has its own app and installer.
[ -n "${COSMIC_PLUS:-}" ] || cargo build --release --locked -p holyglint

built=${CARGO_TARGET_DIR:-target}/release
mkdir -p "$DEST" "$DATA/applications"
install -m755 "$built/cosmic-comp" holyglint/session/start holyglint/session/comp "$DEST/"
echo "$installed" > "$DEST/built-for"
sed "s|@DIR@|$DEST|" holyglint/session/holyglint.desktop > "$DEST/holyglint.desktop"
[ -z "${COSMIC_PLUS:-}" ] || exit 0

install -m755 "$built/holyglint" "$DEST/"
sed "s|@DIR@|$DEST|" holyglint/data/io.github.kogson.HolyGlint.desktop > "$DATA/applications/io.github.kogson.HolyGlint.desktop"
install -Dm644 -t "$DATA/icons/hicolor/scalable/apps" holyglint/data/io.github.kogson.HolyGlint.svg

echo
echo "HolyGlint is ready. Add it to the login screen with:"
echo "  sudo cp $DEST/holyglint.desktop /usr/share/wayland-sessions/"
echo "Then log out and pick COSMIC HolyGlint."
