# Telegram Desktop integration

Chroma generates a local `chroma.tdesktop-theme` from the same semantic palette
as Fieldnote Shell. Preset, Dynamic, Hybrid and Custom use the same adapter.
The theme covers the main surfaces, chat list and folders, message bubbles and
composer, links, unread badges, scrollbars, menus and dialogs. Telegram supplies
defaults for other roles. With wallpaper sync enabled, the theme also embeds
the current Fieldnote wallpaper.

A user verified the integration on Telegram Desktop 7.4.7 on Arch Linux with
Hyprland.

## Generate and apply

1. Enable **Telegram Desktop · On** in Fieldnote **Appearance → Integrations**.
2. Under **Telegram Desktop**, leave **Sync chat wallpaper · On** to use the
   current desktop wallpaper. Select **Copy Telegram theme path**.
3. In Telegram Desktop, open **Settings → Chat Settings → Chat wallpaper →
   Choose from file**. Paste the path and select **Keep Changes** in
   Telegram's preview. Keep the local file selected for automatic updates.

The file is at
`${XDG_CONFIG_HOME:-$HOME/.config}/chroma/generated/telegram/chroma.tdesktop-theme`.
The adapter detects native launchers named `Telegram`, `telegram-desktop` or
`org.telegram.desktop` on PATH. The CLI works while the client is closed.

```sh
chroma telegram status
chroma desktop render --mode preset --preset field-notes | chroma telegram apply
chroma desktop render --mode preset --preset field-notes |
  chroma telegram apply --wallpaper /path/to/wallpaper.png
chroma telegram rollback
```

With wallpaper sync enabled, the file is a ZIP package with
`colors.tdesktop-theme` and an opaque, non-tiled `background.jpg`. Chroma
accepts local PNG, JPEG and WebP files for the background. It preserves the
aspect ratio and applies JPEG encoding and downscaling as needed to fit the
transaction journal. Telegram crops the resulting image to its chat area.
Message bubbles and service labels retain opaque fills. A palette-only change
reuses the encoded image from the existing managed package.

Turning off **Sync chat wallpaper** switches to the plain-text theme at the
same path. Color synchronization continues. Telegram can fall back to its
default wallpaper when the previous image came from the theme. Choose a
different background in Telegram if desired.

## Updates and rollback

Fieldnote persists both toggles locally and regenerates the file on successful
wallpaper and palette commits. For layouts with per-output wallpapers, it
uses the global Fieldnote wallpaper. A changed palette and wallpaper are
written in a single replacement so the client never reads a partial update. Chroma uses atomic replacement and an independent Chroma
transaction journal under `chroma/telegram` in the XDG state directory. Rollback
restores the previous generated file, including any embedded wallpaper, or removes it if the transaction created
it. Chroma preserves external edits and keeps the backup available. If the
client misses the rollback update, import the restored file again.

Telegram Desktop 7.4.7 watches the selected local theme file while running,
applies a valid update and reattaches the watcher. On Arch Linux with Qt 6.12.1,
the same Telegram process reattached its watcher after successive replacements
with different palettes and embedded images, and after rollback. When started
with a local theme already selected, the client reads its file again and
invalidates the cache if the content has changed. Telegram controls redraw and
background transitions. If a client version or filesystem misses a live update,
use **Choose from file** again.

Telegram has no supported external command to select or restore the active
theme. Turning off the integration stops color and wallpaper updates and
hides its nested controls. Fieldnote remembers the wallpaper setting for the
next time the integration is enabled. To switch away from Chroma, select another theme in Telegram's Chat Settings. Chroma only writes to
its own configuration and state directories.

See the [Telegram theme loader](https://github.com/telegramdesktop/tdesktop/blob/v7.4.7/Telegram/SourceFiles/window/themes/window_theme.cpp)
and [Chat Settings import](https://github.com/telegramdesktop/tdesktop/blob/v7.4.7/Telegram/SourceFiles/settings/sections/settings_chat.cpp).
