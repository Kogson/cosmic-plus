#!/bin/bash
# Live test: someone drags and resizes a window while live.py checks the glint in every frame.
# Runs in the test window (try.sh live.sh) or, in a HolyGlint session, directly on the desktop.
T=$(dirname "$(realpath "$0")"); export LIVE_DIR=$(mktemp -d "${TEST_DIR:-/tmp}/live-XXXX"); trap 'kill $(jobs -p) 2>/dev/null; rm -rf "$LIVE_DIR"' EXIT
echo "Hi! One moment ..." > "$LIVE_DIR/say"
if [ -n "$TEST_DIR" ]; then unset COSMIC_BACKEND DISPLAY; cosmic-bg >/dev/null 2>&1 & cosmic-panel >/dev/null 2>&1 & sleep 1; fi
/usr/bin/python3 "$T/live-window.py" 2>/dev/null & sleep 2
[ -n "$STEPS" ] && (sleep 5; /usr/bin/python3 "$T/mouse.py" "$STEPS" >/dev/null 2>&1) &
~/.local/share/edge-shine/venv/bin/python "$T/live.py" ${NEED:-8 8}
