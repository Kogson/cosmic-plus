#!/bin/sh
# Installs the bar's buttons in your home folder. It builds them first, unless a ready-made download brought them along.
set -eu
cd "$(dirname "$(realpath "$0")")"

hub=$HOME/.local/share/status-hub
mkdir -p "$hub" "$HOME/.local/share/applications"
if [ -n "${BUILT:-}" ]; then
	install -m755 -t "$hub" "$BUILT/cosmic-ext-applet-status-hub" "$BUILT/bar-button"
else
	./build-bar.sh "$hub"
fi
install -Dm644 -t "$HOME/.local/share/icons/hicolor/scalable/apps" ./*.svg
for file in *.desktop; do
	sed "s|@HOME@|$HOME|g" "$file" >"$HOME/.local/share/applications/$file"
done
