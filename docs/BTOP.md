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

## Reloading a running btop

Chroma updates the files on disk. In btop 1.4.8, **Ctrl+R** manually
reloads the configuration and theme in the current instance after an apply
or rollback. The reload can restore on-disk settings over changes made in
the running interface. btop's transparency, truecolor, and forced TTY
settings still apply.

The [btop 1.4.8 signal handler][btop-reload] routes `SIGUSR2` through the
full configuration reload. btop has no theme-only signal that preserves
the running interface state, so Chroma leaves the reload to the user.
Repeated applies with identical output skip writes and leave the rollback
history as-is.

[btop-reload]: https://github.com/aristocratos/btop/blob/v1.4.8/src/btop.cpp
