# Telegram Desktop integration

Chroma generates a local `chroma.tdesktop-theme` from the same semantic palette
as Fieldnote Shell. Preset, Dynamic, Hybrid and Custom use the same adapter.
The theme covers the main surfaces, chat list and folders, message bubbles and
composer, links, unread badges, scrollbars, menus and dialogs. Telegram supplies
defaults for other roles and manages the chat wallpaper.

A user verified the integration on Telegram Desktop 7.4.7 on Arch Linux with
Hyprland.

## Generate and apply

1. Enable **Telegram Desktop · On** in Fieldnote **Appearance → Integrations**.
2. Select **Copy Telegram theme path**.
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
chroma telegram rollback
```

The generated file is a plain-text Telegram theme. Telegram also accepts an
archive with a `colors.tdesktop-theme` palette and optional background image.
The plain-text form lets users import the colors without packaging their
wallpaper or uploading anything.

## Updates and rollback

Fieldnote persists the toggle locally and regenerates the file after successful
palette commits. Chroma uses atomic replacement and an independent Chroma
transaction journal under `chroma/telegram` in the XDG state directory. Rollback
restores the previous generated file, or removes it if the transaction created
it. Chroma preserves external edits and keeps the backup available. If the
client misses the rollback update, import the restored file again.

Telegram Desktop 7.4.7 watches the selected local theme file while running,
applies a valid update and reattaches the watcher. Arch Linux with Qt 6.12.1
delivered notifications after successive atomic renames in a watcher test that
reproduced this behavior. When started with a local theme already selected,
the client reads its file again and invalidates the cache if the content has
changed. If a client version or filesystem misses a live update, use
**Choose from File** again.

Telegram has no supported external command to select or restore the active
theme. Turning off the integration stops future writes. To switch away from
Chroma, select another theme in Telegram's Chat Settings. Chroma only writes to
its own configuration and state directories.

See the [Telegram theme loader](https://github.com/telegramdesktop/tdesktop/blob/v7.4.7/Telegram/SourceFiles/window/themes/window_theme.cpp)
and [Chat Settings import](https://github.com/telegramdesktop/tdesktop/blob/v7.4.7/Telegram/SourceFiles/settings/sections/settings_chat.cpp).
