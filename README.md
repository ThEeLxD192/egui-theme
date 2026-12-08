# egui-theme

Colors and font for egui apps, so they look like the rest of the desktop.

- **Linux:** the palette of [the bar](https://github.com/ThEeLxD192/bar),
  made from the wallpaper (`$XDG_STATE_HOME/wallpaper-theme/colors.json`,
  written by its `scripts/set-wallpaper.sh` with matugen), and
  JetBrainsMono Nerd Font found with fontconfig (once per program).
- **Windows:** the same kind of palette made from the accent color and
  light/dark mode in Settings → Personalization → Colors. Text colors are
  adjusted until they contrast enough with the surfaces.
- `watch(callback)` says when the colors change (new wallpaper, new accent
  or mode), for apps that stay open.
- `EGUI_THEME_ACCENT=#0078d4` (or `#0078d4:light`) previews the Windows
  palette on any system.

Used by [diskmap](https://github.com/ThEeLxD192/diskmap) and, through
[egui-wayland](https://github.com/ThEeLxD192/egui-wayland), by other apps.

MIT license.
