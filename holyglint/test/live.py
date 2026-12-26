# Watches someone drag and resize the live test window and checks in every captured frame that the glint is where it belongs.
# Usage: live.py [seconds of dragging] [seconds of resizing]. Finds the window by its color, so keep it uncovered.
import mmap, os, re, select, sys, time
sys.path.insert(0, os.path.expanduser("~/.local/share/edge-shine"))
import numpy as np
from pywayland.client import Display
from wl import ext_image_capture_source_v1 as cs, ext_image_copy_capture_v1 as cc, wayland
from glint import settings

NEED = [float(v) for v in sys.argv[1:3]] or [8, 8]; INSIDE = (0x79, 0xC8, 0x00)
def theme_line():
    """The active window's outline color: the theme's window_hint, or its accent color."""
    theme = os.path.join(os.environ.get("XDG_CONFIG_HOME") or os.path.expanduser("~/.config"), "cosmic/com.system76.CosmicTheme.Dark/v2/")
    hint = re.findall(r"(?:red|green|blue):\s*([\d.]+)", open(theme + "window_hint").read())
    if len(hint) == 3: return [255 * float(v) for v in hint]
    return bytes.fromhex(re.search(r'base:\s*"#(\w{6})', open(theme + "accent").read())[1])
LINE = np.array(list(theme_line()), float)
def stop(*problem): sys.__excepthook__(*problem); sys.stderr.flush(); os._exit(2)  # pywayland crashes when Python cleans up
sys.excepthook = stop
want = {"wl_shm": (wayland.WlShm, 1), "wl_output": (wayland.WlOutput, 4), "ext_output_image_capture_source_manager_v1": (cs.ExtOutputImageCaptureSourceManagerV1, 1), "ext_image_copy_capture_manager_v1": (cc.ExtImageCopyCaptureManagerV1, 1)}
d = Display(); d.connect(); r = d.get_registry(); g = {}
def glob(reg, i, name, _v):
    if name in want and name not in g: g[name] = reg.bind(i, *want[name])
r.dispatcher["global"] = glob; d.roundtrip(); d.roundtrip()
s = g["ext_image_copy_capture_manager_v1"].create_session(g["ext_output_image_capture_source_manager_v1"].create_source(g["wl_output"]), 0); st = {"fmt": []}
s.dispatcher["buffer_size"] = lambda _, w, h: st.update(size=(w, h))
s.dispatcher["shm_format"] = lambda _, f: st["fmt"].append(f)
s.dispatcher["done"] = lambda _: st.update(done=1)
while "done" not in st: d.dispatch(block=True)
W, H = st["size"]; n = W * H * 4; fd = os.memfd_create("s"); os.ftruncate(fd, n); m = mmap.mmap(fd, n)
b = g["wl_shm"].create_pool(fd, n).create_buffer(0, W, H, W * 4, next(f for f in (1, 0) if f in st["fmt"]))
screen = np.frombuffer(m, np.uint8).reshape(H, W, 4)

def frame(wait):
    """Next changed picture, or False when nothing changed for that long. A waiting request stays open."""
    if not st.get("f"):
        st.pop("ok", None); f = st["f"] = s.create_frame()
        f.dispatcher["ready"] = lambda _: st.update(ok=1); f.dispatcher["failed"] = lambda _, why: st.update(ok=0)
        f.attach_buffer(b); f.damage_buffer(0, 0, W, H); f.capture()
    end = time.time() + wait
    while "ok" not in st:
        d.flush()
        if not select.select([d.get_fd()], [], [], max(0, end - time.time()))[0]: return False
        d.dispatch(block=True)
    st.pop("f").destroy(); return bool(st["ok"])

def inside():
    mask = (screen[::, ::, 0] == INSIDE[0]) & (screen[::, ::, 1] == INSIDE[1]) & (screen[::, ::, 2] == INSIDE[2])
    ys = np.flatnonzero(mask.sum(1) > 40); xs = np.flatnonzero(mask.sum(0) > 40)
    return (int(xs[0]), int(ys[0]), int(xs[-1]) + 1, int(ys[-1]) + 1) if len(xs) and len(ys) else None

def expected(px, py, rect):
    """Color each point of the outline should have. Same math as GlintConfig::spot and rounded_outline.frag."""
    look = settings(); x0, y0, x1, y1 = rect; w, h = x1 - x0, y1 - y0
    dx, dy = look["light"][0] * W - x0 - w / 2, look["light"][1] * H - y0 - h / 2
    if abs(dx) < 1 and abs(dy) < 1: dx, dy = 0, -1
    k = min(w / 2 / max(abs(dx), .001), h / 2 / max(abs(dy), .001)); reach = min(max(.3 * (w + h), 120), 420) * look["length"]
    def glow(cx, cy):
        t = np.clip((np.hypot(px - cx, py - cy) / reach - .1) / .9, 0, 1); return 1 - t * t * (3 - 2 * t)
    mx, my = x0 + w / 2, y0 + h / 2
    shine = look["brightness"] * np.maximum(glow(mx + dx * k, my + dy * k), look["reflection"] * glow(mx - dx * k, my - dy * k))
    return LINE + (255 * np.array(look["color"]) - LINE) * shine[:, None]

def off(rect, sides="tblr"):
    """Biggest color error on the outline (0 to 255), leaving out the round corners and what's outside the screen."""
    x0, y0, x1, y1 = rect; worst = 0
    lines = {"t": (np.arange(x0 + 24, x1 - 24), y0), "b": (np.arange(x0 + 24, x1 - 24), y1 - 1), "l": (x0, np.arange(y0 + 24, y1 - 24)), "r": (x1 - 1, np.arange(y0 + 24, y1 - 24))}
    for side in sides:
        px, py = np.broadcast_arrays(*lines[side]); ok = (px >= 0) & (px < W) & (py >= 0) & (py < H); px, py = px[ok], py[ok]
        if len(px): worst = max(worst, float(np.percentile(np.abs(screen[py, px, 2::-1] - expected(px + .5, py + .5, rect)).max(1), 98)))
    return worst

def say(text):
    path = os.environ["LIVE_DIR"] + "/say"
    with open(path + ".new", "w") as f: f.write(text)
    os.replace(path + ".new", path)

end = time.time() + 15; box = None
while not box and time.time() < end: frame(.5); box = inside()
assert box, "the live test window did not show up"
time.sleep(.6); frame(.5); box = inside() or box
# How far the outline is from the colored inside: title bar on top, a pixel or two elsewhere
end = time.time() + (15 if os.environ.get("STEPS") else 600)
while True:
    fit = min((off((box[0] - o, box[1] - t, box[2] + o, box[3] + o)), t, o) for t in range(20, 70) for o in range(0, 4))
    if fit[0] <= 3 or time.time() > end: break
    say("Click me and keep me\nin front of your other windows."); time.sleep(.3); frame(.5); box = inside() or box
print(f"standing still: color error {fit[0]:.0f} of 255 (title bar {fit[1]}, border {fit[2]})", flush=True)
result = {}
for step, (name, ask) in enumerate((("drag", "Drag me around by my title bar.\nFast, slow, wherever you like."), ("resize", "Now resize me:\npull my edges and corners.")), 1):
    moved, last, errors, seen, start = 0, box, [], time.time(), time.time()
    while moved < NEED[step - 1] and time.time() - start < 600:
        say(f"{step} of 2\n\n{ask}\n\n{np.ceil(max(0, NEED[step - 1] - moved)):.0f} s left")
        got = frame(.25); now = time.time()
        if not got: seen = now; continue
        box = inside()
        if not box: continue
        size = lambda q: (q[2] - q[0], q[3] - q[1])
        same = size(box) == size(last) if name == "drag" else size(box) != size(last)
        if box != last and same:
            moved += min(now - seen, .25)
            # shortcut: 70 px at the top and bottom are left out because a bar covers the window there, read the bar's size once one is taller
            whole = box[0] > 6 and box[1] > fit[1] + 70 and box[2] < W - 6 and box[3] < H - 70
            if whole: errors.append(off((box[0] - fit[2], box[1] - fit[1], box[2] + fit[2], box[3] + fit[2])))
        last, seen = box, now
    result[name] = errors
    e = np.array(errors or [255.]); print(f"{name}: {len(errors)} moving frames checked in {moved:.0f} s | wrong: {(e > 25).sum()} | typical error {np.median(e):.0f}, worst {e.max():.0f} of 255", flush=True)
say("All done, thank you!\n\nYou can close this window."); time.sleep(4); os._exit(0 if fit[0] <= 25 and all(len(v) > 20 and max(v) <= 25 for v in result.values()) else 1)
