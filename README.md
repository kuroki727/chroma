# Chroma

A local color engine for Linux desktops. Generate a palette from wallpaper or choose your own colors, then use one palette across your shell, terminal, and applications.

![Fieldnote Shell switching between dark and light wallpaper palettes with Kitty, btop, and Obsidian open](docs/assets/showcase.gif)

Recorded on a ThinkPad T480 in Hyprland with Fieldnote Shell. The dark desktop uses `filosophi`. The light desktop uses `tsukasa_2k` with the Old Paper preset as the Hybrid base.

## Features

- Generate colors from PNG and JPEG wallpapers or start from an included preset.
- Use semantic colors for surfaces, text, controls, and status alongside a 16-color ANSI palette.
- Update opt-in application themes from one palette. Fieldnote Shell can do this automatically when its wallpaper changes.
- Preview template changes with a dry run. Chroma backs up managed files before replacing them and can roll back committed changes.
- Run on demand. The installed CLI works locally without a background daemon, network requests, or telemetry.

## Supported integrations

| Integration | Activation and updates |
| --- | --- |
| Kitty | Include the generated config and reload Kitty's configuration. Fieldnote Shell writes an optional Kitty fragment. Use Kitty's config reload or remote control to update an open terminal. |
| Neovim | Apply the Chroma colorscheme live in each configured editor instance. [Setup](docs/NEOVIM.md) |
| btop | Apply the generated theme and selection. Press **Ctrl+R** in btop 1.4.8 to reload it in place. [Setup](docs/BTOP.md) |
| Obsidian | Apply a local CSS snippet. Open vault windows watch an already enabled snippet for color changes. [Setup](docs/OBSIDIAN.md) |
| Telegram Desktop | Import the generated local theme once. Telegram Desktop 7.4.7 can watch the selected theme file for updates. The theme can also embed a chat wallpaper. [Setup](docs/TELEGRAM.md) |
| Niri | Add a merged include on Niri 25.11 or later. Niri watches the included file. |
| Waybar | Import the generated CSS and reference its named colors. Use Waybar's CSS watcher or a configured reload. |
| Fuzzel | Include the generated INI on Fuzzel 1.10 or later. Set or infer alpha values. Colors take effect at the next launch. |
| Foot | Include the generated INI for Foot 1.26 or later. New processes read the colors. |
| Quickshell | Consume versioned semantic JSON or use the [template adapter example](examples/quickshell/ChromaColors.qml). |
| Swaylock-effects | Use a separate generated configuration at launch. |
| Standalone Dynamic Island | Review and manually connect the generated stylesheet. |

Fieldnote Shell also generates optional color fragments for Hyprland, Hyprlock, GTK, and Fuzzel. These are configured in the shell's profile.

![Kitty, btop, and Obsidian updating in place](docs/assets/integrations.gif)

In this recording, Obsidian watches the active snippet. Kitty is refreshed through remote control, and btop receives **Ctrl+R**. See the [desktop integration guide](docs/DESKTOP_INTEGRATION.md) for native imports, adapter discovery, and the optional review bundle.

## Installation

Chroma runs on Linux x86_64 and aarch64. The prebuilt binaries are statically linked with musl. Chroma runs in a terminal without Fieldnote Shell, Hyprland, Quickshell, or a graphical session.

```bash
curl -fsSLO https://raw.githubusercontent.com/kuroki727/chroma/main/install.sh
bash install.sh
export PATH="$HOME/.local/bin:$PATH"
chroma --help
```

The installer uses Bash, curl, a trusted CA bundle, tar, gzip, and standard shell utilities including `sha256sum`. It verifies the archive against the checksums in the selected GitHub release and installs into `~/.local/bin`. Run the same script to update, or use `bash install.sh --version v0.4.0` to select a version. If needed, add the PATH line to your shell startup file. [Release downloads](https://github.com/kuroki727/chroma/releases)

To remove the binary and keep your configuration, palettes, and state:

```bash
curl -fsSLO https://raw.githubusercontent.com/kuroki727/chroma/main/uninstall.sh
bash uninstall.sh
```

Chroma 0.4.0 adds the optional Neovim integration. It requires the matching runtime from the tagged source tree and a supported Neovim version. Fieldnote Shell consumes the desktop palette interface independently of the Neovim runtime. See the [Neovim setup](docs/NEOVIM.md) and [changelog](CHANGELOG.md). The standalone binary does not require systemd. Arch Linux is the local validation environment. Artix Linux has not been tested.

### Cargo and distro packages

If you have Rust, Cargo, and a C linker, install from this repository:

```sh
cargo install --locked --git https://github.com/kuroki727/chroma.git --tag v0.4.0 --root "$HOME/.local"
```

For a local checkout use `cargo install --locked --path . --root "$HOME/.local"`. Install from this Git repository to select the desktop color engine. The package named `chroma` on crates.io belongs to a different project.

Arch users can build [`chroma-bin`](packaging/arch/chroma-bin/PKGBUILD) or [`chroma-desktop`](packaging/arch/chroma-desktop/PKGBUILD) with `makepkg`. The source package uses a distinct name because the AUR already has a package named `chroma`. Arch's binary recipe uses the upstream SHA256 manifest and requires a version of makepkg that supports `verify()`.

For Void, download the checksummed `chroma-desktop-v*-void.template` recipe from the release and save it as `srcpkgs/chroma-desktop/template` in a `void-packages` checkout. Run `./xbps-src pkg chroma-desktop` after bootstrapping the build environment. Void's existing `chroma` syntax highlighter uses the same `/usr/bin/chroma` command, so the template declares a conflict. [Void template source](packaging/void/chroma-desktop/template) · [Void build instructions](https://github.com/void-linux/void-packages#quick-start)

## Quick start

Generate a Kitty color fragment in an isolated configuration. This also works on a headless machine, where you can inspect the resulting file directly.

```sh
chroma_demo=$(mktemp -d)
chroma --config-dir "$chroma_demo" init
chroma --config-dir "$chroma_demo" adapters enable kitty --desktop-dir "$chroma_demo"
chroma --config-dir "$chroma_demo" apply nord --no-reload
cat "$chroma_demo/generated/kitty.conf"
```

For your regular configuration, run `chroma init`, then `chroma adapters enable kitty` and `chroma apply nord --dry-run`. Apply with `chroma apply nord`, then add the native import if you use Kitty. See the [desktop integration guide](docs/DESKTOP_INTEGRATION.md) for other applications and `chroma rollback --no-reload` to undo the last managed change.

## Palette modes

These modes belong to `chroma desktop render`, the semantic JSON interface used by Fieldnote Shell.

| Mode | Colors |
| --- | --- |
| Preset | Uses a named palette. List available IDs with `chroma desktop catalog`. |
| Dynamic | Extracts accents and derives surfaces from a local PNG or JPEG wallpaper. |
| Hybrid | Keeps preset surfaces and text and derives accents from a wallpaper. |
| Custom | Derives a complete palette from your background, surface, foreground, and accent colors. |

![Applying Preset, Dynamic, Hybrid, and Custom in Fieldnote Appearance](docs/assets/palette-modes.gif)

Set `wallpaper` to the path of a local PNG or JPEG before running the wallpaper examples.

```sh
chroma desktop render --mode preset --preset old-paper
chroma desktop render --mode dynamic --image "$wallpaper" --brightness 35
chroma desktop render --mode hybrid --preset nord --image "$wallpaper" --style muted
chroma desktop render --mode custom --custom '#191916' '#24241F' '#E1D9C8' '#929B7C'
```

Each command emits versioned JSON with semantic roles and ANSI colors. To write a reusable TOML palette for the template engine, use `chroma generate "$wallpaper" --mode dark`, then preview it with `chroma apply generated --dry-run` once an adapter is enabled. Use `--force` when you intend to replace an existing generated palette. See the [wallpaper generation notes](docs/WALLPAPER_GENERATION.md).

## Configuration

| Location | Contents |
| --- | --- |
| `${XDG_CONFIG_HOME:-$HOME/.config}/chroma/` | `config.toml`, palettes, templates, standalone adapter definitions, and default generated output |
| `${XDG_STATE_HOME:-$HOME/.local/state}/chroma/` | Transaction journals, locks, and last applied state |
| `${XDG_CACHE_HOME:-$HOME/.cache}/chroma/desktop-v1/` | Wallpaper analysis cache for desktop rendering |

`init` keeps existing files and starts with adapters disabled. Add a table per adapter in `config.toml` or define it once in `adapters/NAME.toml`. Relative template and output paths resolve from Chroma's config directory.

```toml
[general]
default_palette = "nord"
auto_reload = false

[adapters.kitty]
enabled = true
```

See the [full config example](examples/config.toml) for template paths, destinations, and optional reload commands. Chroma runs configured reload commands as argument arrays. Use `--no-reload` to suppress them for an apply or rollback. Applications can still react to file changes through their own watchers.

## CLI reference

| Command | Purpose |
| --- | --- |
| `init`, `list --names-only`, `current` | Initialize editable files, list palette IDs, or show the last applied palette. |
| `apply nord --dry-run`, `apply nord --no-reload` | Preview or write files for enabled template adapters. |
| `generate IMAGE` | Extract and save a PNG/JPEG-derived TOML palette. |
| `rollback --no-reload` | Restore the previous transaction or recover an interrupted one. |
| `validate`, `doctor` | Validate configured resources or inspect local setup and recovery status. |
| `adapters list`, `adapters detect` | List adapters or inspect existing desktop configuration. |
| `adapters enable waybar --dry-run`, `adapters disable waybar --dry-run` | Preview changes to Chroma's adapter settings. |
| `integrate --plan`, `integrate --status` | Inspect optional desktop review bundles. |
| `desktop catalog`, `desktop render`, `desktop validate`, `desktop clear-cache` | Discover, render, or validate semantic palettes and manage the analysis cache. |
| `wallpaper status`, `wallpaper changed IMAGE --dry-run` | Inspect or preview the optional dark PNG/JPEG wallpaper hook after setup. [Hook setup](docs/WALLPAPER_SYNC.md) |
| `btop apply`, `obsidian apply`, `telegram apply` | Read semantic JSON on stdin and update the corresponding integration with its own rollback journal. |

Run `chroma --help` or `chroma <command> --help` for arguments and options. `--config-dir` isolates Chroma's configuration and defaults its state and cache to subdirectories. To test btop in isolation, set `XDG_CONFIG_HOME` and `XDG_STATE_HOME` instead.

![Chroma commands and fastfetch running in Kitty](docs/assets/cli.gif)

## Architecture

The Rust CLI has two palette workflows. The template engine resolves TOML palettes, renders enabled adapters, and preflights destinations before writing. The desktop renderer emits versioned JSON after deriving semantic and ANSI roles. Fieldnote Shell and the btop, Obsidian, and Telegram adapters consume that JSON.

Chroma journals managed changes and uses atomic file replacement. Rollback checks for external edits before restoring files. Keep the same state directory when rolling back. See the [architecture guide](docs/ARCHITECTURE.md) and [security model](docs/SECURITY.md).

## Performance

ThinkPad T480, Intel Core i5-8250U, 16 GB RAM, Arch Linux, Linux 7.3.6. The installed Chroma 0.3.0 Release binary was **4,290,096 bytes** (4.09 MiB). Three process-list samples after the runs found **zero idle Chroma processes**.

| Operation | Median elapsed | Median peak RSS |
| --- | ---: | ---: |
| Dynamic render, Full HD PNG (1920 × 1080) | 21.71 ms | 6.63 MiB |
| Dynamic render, 2K PNG (2560 × 1440) | 35.38 ms | 7.03 MiB |
| Dynamic render, 4K PNG (3840 × 2160) | 70.86 ms | 8.01 MiB |
| Apply Kitty, Waybar, and Foot templates together | 19.29 ms | 7.11 MiB |
| Apply btop theme | 14.82 ms | 6.60 MiB |
| Apply Obsidian snippet | 47.75 ms | 9.20 MiB |
| Apply Telegram Desktop colors | 38.48 ms | 8.66 MiB |

Measured on the installed binary with a monotonic clock and Linux `wait4` peak RSS, using one warm-up and nine timed runs per row. The three opaque RGB PNGs were resized from the same wallpaper. Chroma's analysis cache was cleared before each render, with the OS filesystem cache left enabled. Apply runs used isolated XDG directories and alternated dark and light palettes to measure actual file changes. Integration timings cover writes and journaling. Application redraw and Telegram wallpaper encoding are outside these timings. The highest single-run RSS among the listed operations was **9.36 MiB**.

## Integration with Fieldnote Shell

Fieldnote Shell uses Chroma to preview and commit palettes in **Appearance**, update its panel and menus, and drive enabled application integrations. With automatic wallpaper updates enabled, choosing a PNG or JPEG in **Wallpaper Picker** rerenders Dynamic or Hybrid palettes. Fieldnote handles the wallpaper and animates shell colors. Choose a light preset in Hybrid for light surfaces. Enable application adapters in **Appearance → Integrations**.

The shell resolves Chroma from `FIELDNOTE_CHROMA`, `PATH`, or its local binary directory. Check `chroma desktop catalog` before connecting it. [Fieldnote Shell](https://github.com/kuroki727/FieldnoteShell)

### Screenshots

| Dark desktop | Light desktop |
| --- | --- |
| [![Dark desktop](docs/assets/screenshots/dark-desktop.png)](docs/assets/screenshots/dark-desktop.png) | [![Light desktop](docs/assets/screenshots/light-desktop.png)](docs/assets/screenshots/light-desktop.png) |

[Kitty](docs/assets/screenshots/kitty.png) · [btop](docs/assets/screenshots/btop.png) · [Obsidian](docs/assets/screenshots/obsidian.png) · [Appearance → Integrations](docs/assets/screenshots/appearance.png) · [Wallpaper Picker](docs/assets/screenshots/wallpaper-picker.png)

## Contributing

Run the locked test suite and lint checks before opening a pull request. Use isolated XDG directories for tests that write application files.

```sh
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

Include the application version and activation or reload steps when reporting adapter behavior. See the [validation notes](VALIDATION.md).

## License

Chroma is available under the [MIT License](LICENSE). See [third-party notices](THIRD_PARTY_NOTICES.md) for palette attribution.
