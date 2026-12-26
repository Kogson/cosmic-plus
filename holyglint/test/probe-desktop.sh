#!/bin/bash
# try.sh probe-desktop.sh: the desktop icons fill the screen and must not put a glint on its edges.
unset COSMIC_BACKEND DISPLAY; T=$(dirname "$(realpath "$0")"); P=~/.local/share/edge-shine/venv/bin/python; cd ~
cosmic-bg 2>/dev/null & cosmic-panel >/dev/null 2>&1 & sleep 3; $P "$T/shot.py" "$TEST_DIR/without.png"
cosmic-files-applet 2>/dev/null & sleep 4; $P "$T/shot.py" "$TEST_DIR/with.png"
$P - "$TEST_DIR/without.png" "$TEST_DIR/with.png" <<'END'
import cairo, sys
import numpy as np
def edges(path):
    image = cairo.ImageSurface.create_from_png(path)
    pixels = np.frombuffer(image.get_data(), np.uint8).reshape(image.get_height(), -1, 4)[:, :image.get_width(), :3].astype(int)
    return [pixels[0], pixels[-1], pixels[:, 0], pixels[:, -1]]
worst = max(abs(a - b).max() for a, b in zip(*map(edges, sys.argv[1:])))
print("screen edges:", "ok" if worst <= 8 else "WRONG", f"(changed by up to {worst} of 255)")
END
kill $(jobs -p) 2>/dev/null
