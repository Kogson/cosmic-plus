#!/bin/bash
# Opens the HolyGlint app in the test window, runs the mouse STEPS and prints the settings it saved.
unset COSMIC_BACKEND DISPLAY; cd ~; T=$(dirname "$(realpath "$0")")
cosmic-bg 2>/dev/null & cosmic-panel >/dev/null 2>&1 & sleep 1
"${APP:-$HOME/.local/share/holyglint/holyglint}" & sleep 3
/usr/bin/python3 "$T/mouse.py" "$STEPS" 2>&1 | tail -3
echo "saved: $(tr -d '\n' < "$XDG_CONFIG_HOME/cosmic/com.system76.CosmicComp/v1/glint" 2>/dev/null)"; kill $(jobs -p) 2>/dev/null
