import gi; gi.require_version("Gtk", "3.0")
from gi.repository import Gtk
w = Gtk.Window(title="drag me"); w.set_default_size(420, 260); w.show_all(); Gtk.main()
