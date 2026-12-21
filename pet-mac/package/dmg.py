# dmgbuild settings: the window people see when they open the download
files = ["dist/Be Bong.app"]
symlinks = {"Applications": "/Applications"}
icon = "package/be-bong.icns"
background = "package/dmg.png"  # dmg@2x.png is picked up beside it
format = "UDZO"
window_rect = ((200, 160), (640, 508))
default_view = "icon-view"
show_toolbar = show_sidebar = show_status_bar = show_pathbar = show_tab_view = False
icon_size = 112
text_size = 13
icon_locations = {"Be Bong.app": (170, 160), "Applications": (470, 160)}
