# Saves the first monitor of the compositor in $WAYLAND_DISPLAY as a PNG: shot.py out.png
import mmap, os, sys, time
sys.path.insert(0, os.path.expanduser("~/.local/share/edge-shine"))
import cairo
from pywayland.client import Display
from wl import ext_image_capture_source_v1 as cs, ext_image_copy_capture_v1 as cc, wayland
want = {"wl_shm": (wayland.WlShm, 1), "wl_output": (wayland.WlOutput, 4), "ext_output_image_capture_source_manager_v1": (cs.ExtOutputImageCaptureSourceManagerV1, 1), "ext_image_copy_capture_manager_v1": (cc.ExtImageCopyCaptureManagerV1, 1)}
d = Display(); d.connect(); r = d.get_registry(); g = {}
def glob(reg, i, name, _v):
    if name in want and name not in g: g[name] = reg.bind(i, *want[name])
r.dispatcher["global"] = glob; d.roundtrip(); d.roundtrip()
src = g["ext_output_image_capture_source_manager_v1"].create_source(g["wl_output"])
s = g["ext_image_copy_capture_manager_v1"].create_session(src, 0); st = {"fmt": []}
s.dispatcher["buffer_size"] = lambda _, w, h: st.update(size=(w, h))
s.dispatcher["shm_format"] = lambda _, f: st["fmt"].append(f)
s.dispatcher["done"] = lambda _: st.update(done=1)
while "done" not in st: d.dispatch(block=True)
w, h = st["size"]; n = w * h * 4; fd = os.memfd_create("s"); os.ftruncate(fd, n); m = mmap.mmap(fd, n)
fmt = next(f for f in (1, 0) if f in st["fmt"]); b = g["wl_shm"].create_pool(fd, n).create_buffer(0, w, h, w * 4, fmt)
f = s.create_frame(); f.dispatcher["transform"] = lambda _, how: st.update(flip=how == 6); f.dispatcher["ready"] = lambda _: st.update(ok=1); f.dispatcher["failed"] = lambda _, why: st.update(ok=0, why=why)
f.attach_buffer(b); f.damage_buffer(0, 0, w, h); f.capture()
while "ok" not in st: d.dispatch(block=True)
if st["ok"]:  # one of the windowed test modes is upside down
    rows = bytearray(b"".join(m[y * w * 4:(y + 1) * w * 4] for y in (reversed(range(h)) if st.get("flip") else range(h))))
    cairo.ImageSurface.create_for_data(rows, cairo.FORMAT_RGB24, w, h, w * 4).write_to_png(sys.argv[1])
print("saved" if st["ok"] else f"failed {st['why']}", w, h, flush=True); os._exit(0)
