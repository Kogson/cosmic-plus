#!/bin/bash
# Opens the app large, then changes COSMIC's note about the current wallpaper (cosmic-bg gets no change messages in here). OUT=start of the picture names.
unset COSMIC_BACKEND DISPLAY; cd ~; T=$(dirname "$(realpath "$0")"); K=$XDG_STATE_HOME/cosmic/com.system76.CosmicBackground/v1
case "$K" in "$TEST_DIR"/*) ;; *) echo "not in the test window"; exit 1;; esac
shot() { ~/.local/share/edge-shine/venv/bin/python "$T/shot.py" "$OUT-$1.png" >/dev/null; }
cosmic-bg 2>/dev/null & cosmic-panel >/dev/null 2>&1 & sleep 1; "${APP:-$HOME/.local/share/holyglint/holyglint}" & sleep 3
/usr/bin/python3 "$T/mouse.py" "move 856 124 5; wait 0.2; down; up; wait 1.2" | tail -1; shot 1
sed "s|Path(\"[^\"]*\")|Path(\"$OTHER\")|" "$K/wallpapers" > "$K/.new"; mv "$K/.new" "$K/wallpapers"; sleep 3; shot 2
sed 's|Path("[^"]*")|Color(Single((0.1, 0.3, 0.2)))|' "$K/wallpapers" > "$K/.new"; mv "$K/.new" "$K/wallpapers"; sleep 3; shot 3
echo "app still running: $(pgrep -c -x holyglint)"; cat "$XDG_STATE_HOME/cosmic/com.system76.CosmicBackground/v1/wallpapers"; kill $(jobs -p) 2>/dev/null
