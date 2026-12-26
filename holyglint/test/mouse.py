# Moves the mouse INSIDE the sealed test only. Usage: mouse.py "move 300 40; down; move 500 200 30; shot a.png; up; key 125"
# Refuses to run on the real session: it needs the test's private bus.
import ctypes as C, os, subprocess, sys, time
import gi
from gi.repository import Gio, GLib
T = os.environ.get("TEST_DIR", "")
assert T.startswith("/tmp/cosmic-shine-") and os.environ["XDG_RUNTIME_DIR"].startswith(T), "not in the test window"
bus = Gio.bus_get_sync(Gio.BusType.SESSION)
owned = []
Gio.bus_own_name_on_connection(bus, "com.system76.CosmicOSK", Gio.BusNameOwnerFlags.NONE, lambda *_: owned.append(1), None)
ctx = GLib.MainContext.default(); end = time.time() + 3
while not owned and time.time() < end: ctx.iteration(False); time.sleep(0.01)
time.sleep(0.3)
reply, fds = bus.call_with_unix_fd_list_sync("com.system76.CosmicComp", "/com/system76/CosmicComp/Ei", "com.system76.CosmicComp.Ei", "GetSenderSocket", GLib.Variant("(u)", (3,)), None, 0, 3000, None, None)
fd = fds.get(reply.unpack()[0])
L = C.CDLL("libei.so.1"); P = C.c_void_p
for name, res, args in (("ei_new_sender", P, [P]), ("ei_setup_backend_fd", C.c_int, [P, C.c_int]), ("ei_configure_name", None, [P, C.c_char_p]), ("ei_dispatch", None, [P]), ("ei_get_event", P, [P]), ("ei_event_get_type", C.c_int, [P]), ("ei_event_get_seat", P, [P]), ("ei_event_get_device", P, [P]), ("ei_event_unref", P, [P]), ("ei_device_ref", P, [P]), ("ei_device_has_capability", C.c_bool, [P, C.c_int]), ("ei_device_start_emulating", None, [P, C.c_uint32]), ("ei_device_pointer_motion_absolute", None, [P, C.c_double, C.c_double]), ("ei_device_button_button", None, [P, C.c_uint32, C.c_bool]), ("ei_device_keyboard_key", None, [P, C.c_uint32, C.c_bool]), ("ei_device_frame", None, [P, C.c_uint64]), ("ei_now", C.c_uint64, [P])):
    f = getattr(L, name); f.restype, f.argtypes = res, args
KEYBOARD, ABSOLUTE, BUTTON = 1 << 2, 1 << 1, 1 << 5
ei = L.ei_new_sender(None); L.ei_configure_name(ei, b"shine test"); assert L.ei_setup_backend_fd(ei, fd) == 0
dev = {}
def pump(seconds):
    end = time.time() + seconds
    while time.time() < end:
        L.ei_dispatch(ei)
        while e := L.ei_get_event(ei):
            kind = L.ei_event_get_type(e)
            if kind == 3:  # seat added
                L.ei_seat_bind_capabilities(P(L.ei_event_get_seat(e)), C.c_int(KEYBOARD), C.c_int(ABSOLUTE), C.c_int(BUTTON), P(None))
            elif kind == 8:  # device may be used now
                d = L.ei_event_get_device(e)
                for cap in (KEYBOARD, ABSOLUTE):
                    if L.ei_device_has_capability(d, cap) and cap not in dev: dev[cap] = L.ei_device_ref(d); L.ei_device_start_emulating(d, len(dev))
            L.ei_event_unref(e)
        time.sleep(0.002)
pump(1.0); assert ABSOLUTE in dev, f"no mouse offered, only {list(dev)}"
x = y = 0.0; mouse = dev[ABSOLUTE]; frame = lambda d: L.ei_device_frame(d, L.ei_now(ei))
def go(nx, ny):
    global x, y
    x, y = nx, ny; L.ei_device_pointer_motion_absolute(mouse, x, y); frame(mouse); pump(0.012)
for step in filter(None, (s.strip() for s in sys.argv[1].split(";"))):
    w, *a = step.split()
    if w == "move":
        tx, ty, n = float(a[0]), float(a[1]), int(a[2]) if len(a) > 2 else 1; sx, sy = x, y
        for i in range(1, n + 1): go(sx + (tx - sx) * i / n, sy + (ty - sy) * i / n)
    elif w in ("down", "up", "rdown", "rup"): L.ei_device_button_button(mouse, 0x111 if w[0] == "r" else 0x110, w.endswith("down")); frame(mouse); pump(0.08)
    elif w in ("keydown", "keyup"): L.ei_device_keyboard_key(dev[KEYBOARD], int(a[0]), w == "keydown"); frame(dev[KEYBOARD]); pump(0.08)
    elif w == "wait": pump(float(a[0]))
    elif w == "shot": subprocess.run([os.path.expanduser("~/.local/share/edge-shine/venv/bin/python"), os.path.join(os.path.dirname(os.path.abspath(__file__)), "shot.py"), a[0]], stdout=subprocess.DEVNULL)
print("done", list(dev), flush=True); os._exit(0)
