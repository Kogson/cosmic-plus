# The window a person drags and resizes during the live test. Shows the text in $LIVE_DIR/say.
import os
import gi; gi.require_version("Gdk", "3.0"); gi.require_version("Gtk", "3.0")
from gi.repository import Gdk, GLib, Gtk
css = Gtk.CssProvider(); css.load_from_data(b"window{background:#00c879} label{font:bold 20px sans-serif;color:#04120c}")
Gtk.StyleContext.add_provider_for_screen(Gdk.Screen.get_default(), css, 800)
w = Gtk.Window(title="HolyGlint live test"); w.set_default_size(460, 280)
text = Gtk.Label(justify=Gtk.Justification.CENTER, wrap=True, margin=30); w.add(text)
def look():
    try: text.set_text(open(os.environ["LIVE_DIR"] + "/say").read())
    except OSError: pass
    return True
look(); GLib.timeout_add(100, look); w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()
