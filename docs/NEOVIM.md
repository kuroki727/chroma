# Neovim integration

Chroma includes a native Neovim colorscheme and an adapter for the Fieldnote
semantic palette. The adapter only manages its JSON file. It leaves
`init.lua`, plugins, open buffers and editor processes under Neovim's control.

## Setup

Use Neovim 0.12 or newer. From a Chroma checkout, install the runtime as an
optional native package, then add two lines after your usual colorscheme
in `init.lua`.

```sh
nvim_data=${XDG_DATA_HOME:-"$HOME/.local/share"}/nvim
mkdir -p "$nvim_data/site/pack/chroma/opt"
ln -s "$PWD/contrib/neovim" "$nvim_data/site/pack/chroma/opt/chroma"
```

```lua
vim.opt.termguicolors = true
vim.cmd.packadd('chroma')
require('chroma').setup()
```

The example [init.lua](../examples/neovim/init.lua) provides a standalone
Lua setup with the built-in LSP client and completion, Tree-sitter, mini.pick,
and gitsigns.nvim. Back up any existing configuration before copying the
example to `$XDG_CONFIG_HOME/nvim/init.lua` (defaults to `~/.config/nvim/init.lua`).
It installs three pinned plugins via `vim.pack`. Run `:InstallParsers` once
after installing Git, curl, a C compiler and Tree-sitter CLI. Install
`clangd`, `rust-analyzer` with the Rust standard library sources,
`lua-language-server`, and `pyright-langserver` on PATH. Use ripgrep for
project text search and wl-clipboard for the Wayland clipboard.
Use a project marker such as `.git`, `compile_commands.json` or `Cargo.toml`
to establish the LSP workspace. For C and C++, provide a compile database
when the project needs custom flags or include paths.

Enable **Neovim** in Fieldnote **Appearance → Integrations**, or call Chroma
directly.

```sh
chroma neovim status
chroma desktop render --mode preset --preset field-notes | chroma neovim apply
chroma neovim disable
chroma neovim rollback
```

The default palette file is
`${XDG_CONFIG_HOME:-$HOME/.config}/chroma/generated/neovim/palette.json`.
For a custom Chroma configuration directory, pass
`require('chroma').setup({ path = '/absolute/path/to/palette.json' })`.

## Live updates and rollback

Each configured editor watches the palette directory with `vim.uv`.
Chroma replaces the JSON atomically, and Neovim debounces events before
reading the new document. Invalid data leaves the last working palette
in place. Disabling restores the colorscheme and background that each
editor had before applying Chroma. If it has since switched to a different
colorscheme, disabling leaves that scheme selected.

Chroma backs up its own output under `${XDG_STATE_HOME:-$HOME/.local/state}/chroma/neovim`
and refuses to overwrite a manually edited or unmanaged file. The CLI
rollback undoes the last adapter transaction, including a disable. Fieldnote
rollback reapplies the previous Fieldnote palette while keeping the local
integration toggle. Use the Fieldnote toggle to change activation when
Fieldnote manages the integration.

The 16 ANSI colors apply when a new `:terminal` opens. Neovim reads those
variables on `TermOpen`, so running terminal jobs retain their existing
ANSI colors. The editor highlights update without affecting the jobs.

## Verification

Run `cargo test --locked --test neovim` for the adapter and
`python3 tests/neovim-live.py` for the two-instance watcher test. The latter
uses `target/debug/chroma` by default and accepts a Chroma binary path as
its only argument.
