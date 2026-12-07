# dmgbuild settings for the macOS disk image (scripts/desktop-package.mjs runs dmgbuild with this).
#
#   dmgbuild -s dmg-settings.py -D app=<NPort.app> -D background=<background.tiff> "NPort" out.dmg
#
# dmgbuild writes Finder's .DS_Store itself rather than scripting Finder, so the layout is the same
# on the release Mac and on a headless CI runner. Positions match background.swift.
import os.path

app = defines["app"]  # noqa: F821 — dmgbuild injects `defines`
name = os.path.basename(app)

format = "UDZO"
filesystem = "HFS+"
files = [app]
symlinks = {"Applications": "/Applications"}
hide_extension = [name]

background = defines["background"]  # noqa: F821
window_rect = ((200, 120), (640, 400))
default_view = "icon-view"
show_status_bar = False
show_tab_view = False
show_toolbar = False
show_pathbar = False
show_sidebar = False
icon_size = 112
text_size = 14
icon_locations = {name: (160, 200), "Applications": (480, 200)}
