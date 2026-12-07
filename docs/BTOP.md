# btop integration

Fieldnote Shell uses `chroma btop apply` to synchronize its current semantic
palette. The command accepts a version 1 palette on stdin, so the same adapter
works with Preset, Dynamic, Hybrid, and Custom.

```sh
chroma desktop render --mode preset | chroma btop apply
chroma btop rollback
```

The adapter writes `$XDG_CONFIG_HOME/btop/themes/chroma.theme` (default
`~/.config/btop/themes/chroma.theme`) and selects it through `color_theme` in
`btop.conf`. It preserves other settings and existing file permissions.
Chroma checks for external edits before replacing a managed theme. The btop
journal lives under `$XDG_STATE_HOME/chroma/btop` (default
`~/.local/state/chroma/btop`). Rollback against this journal restores the
files changed by the latest btop transaction.

btop 1.4.8 rereads its config and theme with **Ctrl+R**. The adapter updates
files on disk and leaves running processes alone. btop's own transparency,
truecolor, and forced TTY settings still apply.
