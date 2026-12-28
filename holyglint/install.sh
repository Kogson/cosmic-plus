#!/bin/sh
# Builds HolyGlint and sets it up in your home folder. The login entry needs sudo, so that command is only printed.
set -eu
REPO=$(dirname "$(dirname "$(realpath "$0")")")
DATA=${XDG_DATA_HOME:-$HOME/.local/share}
DEST=${DEST:-$DATA/holyglint}

if [ -z "${KOSMIC:-}" ] && [ -e "$DATA/kosmic/parts" ]; then
    # Otherwise there would be two desktops with the light, and HolyGlint would be missing in Kosmic.
    if grep -qx holyglint "$DATA/kosmic/parts"; then
        echo "Kosmic is installed here and has HolyGlint already. It is updated together with Kosmic." >&2
    else
        echo "Kosmic is installed here. Add HolyGlint to it with Kosmic's installer: kosmic/install.sh holyglint" >&2
    fi
    exit 1
fi

installed=$(dpkg-query -W -f '${Version}' cosmic-comp 2>/dev/null) || {
    echo "COSMIC is not installed here, or this is not Pop!_OS." >&2
    exit 1
}
base=$(cat "$REPO/holyglint/based-on")
if [ "${installed##*~}" != "$base" ]; then
    echo "This version is made for cosmic-comp $base, but yours is ${installed##*~}." >&2
    echo "Get one that matches, otherwise parts of your desktop may not work together." >&2
    exit 1
fi
[ "${1:-}" != --check ] || exit 0 # Kosmic asks before it changes anything

cd "$REPO"
built=${BUILT:-${CARGO_TARGET_DIR:-target}/release} # BUILT: the programs of a ready-made download
if [ -z "${BUILT:-}" ]; then
    # One after the other: built together, the app would switch on features in the display program that COSMIC leaves off.
    cargo build --release --locked -p cosmic-comp
    [ -n "${KOSMIC:-}" ] || cargo build --release --locked -p holyglint
fi
mkdir -p "$DEST" "$DATA/applications"
install -m755 "$built/cosmic-comp" holyglint/session/start holyglint/session/comp "$DEST/"
echo "$installed" > "$DEST/built-for"
[ -z "${KOSMIC:-}" ] || exit 0 # it has its own app and login entry

sed "s|@DIR@|$DEST|" holyglint/session/holyglint.desktop > "$DEST/holyglint.desktop"
install -m755 "$built/holyglint" "$DEST/"
sed "s|@DIR@|$DEST|" holyglint/data/io.github.kogson.HolyGlint.desktop > "$DATA/applications/io.github.kogson.HolyGlint.desktop"
install -Dm644 -t "$DATA/icons/hicolor/scalable/apps" holyglint/data/io.github.kogson.HolyGlint.svg

echo
echo "HolyGlint is ready. Add it to the login screen with:"
echo "  sudo cp $DEST/holyglint.desktop /usr/share/wayland-sessions/"
echo "Then log out and pick COSMIC HolyGlint."
