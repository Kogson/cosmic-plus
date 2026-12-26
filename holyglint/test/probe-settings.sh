#!/bin/bash
# Changes the glint settings while nothing else happens on screen. OUT=folder for the pictures.
unset COSMIC_BACKEND DISPLAY; T=$(dirname "$(realpath "$0")"); cd ~
K=$XDG_CONFIG_HOME/cosmic/com.system76.CosmicComp/v1; case "$K" in "$TEST_DIR"/*) ;; *) echo "not in the test window"; exit 1;; esac
set_glint() { mkdir -p "$K"; echo "$1" > "$K/.new"; mv "$K/.new" "$K/glint"; sleep 0.6; }
shot() { ~/.local/share/edge-shine/venv/bin/python "$T/shot.py" "$OUT/$1.png" >/dev/null; }
cosmic-bg 2>/dev/null & cosmic-panel >/dev/null 2>&1 & sleep 1; /usr/bin/python3 "$T/win.py" 2>/dev/null & sleep 3.5
/usr/bin/python3 "$T/mouse.py" "move 1157 764 5; wait 0.3; down; up; wait 1.2" | tail -1
shot default
set_glint '(enabled: false)'; shot off
set_glint '(windows: true, bar: false, popups: false)'; shot windows
set_glint '(windows: false, bar: true, popups: false)'; shot bar
set_glint '(windows: false, bar: false, popups: true)'; shot popups
set_glint '(color: (1.0, 0.0, 0.0))'; shot red
set_glint '(light: (1.0, 0.5))'; shot right
set_glint '(length: 3.0)'; shot long
set_glint '(brightness: 1e30, length: NaN, light: (-7.0, NaN), color: (NaN, 5.0, 1.0))'; shot broken
set_glint 'this is not a setting'; shot garbage
kill $(jobs -p) 2>/dev/null
