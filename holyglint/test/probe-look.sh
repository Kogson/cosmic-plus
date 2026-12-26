#!/bin/bash
unset COSMIC_BACKEND DISPLAY; T=$(dirname "$(realpath "$0")"); cd ~
cosmic-bg 2>/dev/null & cosmic-panel >/dev/null 2>&1 & sleep 1; /usr/bin/python3 "$T/win.py" 2>/dev/null & sleep 3.5
~/.local/share/edge-shine/venv/bin/python "$T/shot.py" "$OUT"; kill $(jobs -p) 2>/dev/null
