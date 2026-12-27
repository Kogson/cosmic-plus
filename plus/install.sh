#!/bin/sh
# Builds the bar's buttons and sets them up in your home folder, together with the media player. No sudo needed.
set -eu
cd "$(dirname "$(realpath "$0")")"
[ -x kosmicplayer/install.sh ] || git submodule update --init kosmicplayer

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git -c advice.detachedHead=false clone --quiet --depth 1 --branch v1.6.0 https://github.com/marcelogomes90/cosmic-ext-applet-status-hub.git "$work/hub"
[ "$(git -C "$work/hub" rev-parse HEAD)" = 2a0cb426179a7729b407b0f47e7f012ccb14274e ] || {
	echo "Status Hub v1.6.0 is not what it was when the patch was made. Look at it before building it." >&2
	exit 1
}
git -C "$work/hub" apply "$PWD/status-hub.patch"
export CARGO_TARGET_DIR="$work/target"
(cd "$work/hub" && cargo build --release --locked --bin cosmic-ext-applet-status-hub --bin bar-button)

install -Dm755 -t "$HOME/.local/share/status-hub" "$work/target/release/cosmic-ext-applet-status-hub" "$work/target/release/bar-button"
mkdir -p "$HOME/.local/share/applications"
for file in *.desktop; do
	sed "s|@HOME@|$HOME|g" "$file" >"$HOME/.local/share/applications/$file"
done
kosmicplayer/install.sh

echo
echo "The buttons and the media player are ready. See README.md for the bar's settings, then log in again."
