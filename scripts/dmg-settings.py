# dmgbuild settings for the Mac installer window (scripts/make-dmg.sh passes app, background).
import os

app = defines["app"]  # noqa: F821 (dmgbuild provides `defines`)
background = defines["background"]  # noqa: F821
name = os.path.basename(app)

files = [app]
# (No hide_extensions: it writes Finder information onto the app, which a strict signature check calls detritus.
# Finder hides ".app" by itself.)
symlinks = {"Applications": "/Applications"}
format = "UDZO"
filesystem = "HFS+"

# The window: the picture is 640 x 420 points (the GWorkshop installer window). Icons only (no toolbar, sidebar or
# status bar).
window_rect = ((200, 120), (640, 420))
default_view = "icon-view"
show_toolbar = False
show_sidebar = False
show_status_bar = False
show_tab_view = False
show_pathbar = False
icon_size = 128
text_size = 13
# Where the picture puts the app and Applications (centres, in points).
icon_locations = {name: (170, 200), "Applications": (470, 200)}
arrange_by = None
include_icon_view_settings = True
