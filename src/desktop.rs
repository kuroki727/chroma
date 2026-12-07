use crate::{
    Context, Result,
    config::Paths,
    ensure,
    palette::{self, Colors, Palette, colors::Color, generator},
    safe_fs::{self, Dir},
};
use clap::{Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};

const SCHEMA: u32 = 1;
const CACHE_REVISION: &str = "desktop-v1";

#[derive(Debug, clap::Args)]
pub struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Catalog,
    ClearCache,
    /// Check a versioned semantic palette read from stdin.
    Validate,
    Render {
        #[arg(long, value_enum)]
        mode: Mode,
        #[arg(long, value_enum, default_value = "field-notes")]
        style: Style,
        #[arg(long)]
        image: Option<PathBuf>,
        #[arg(long, default_value = "field-notes")]
        preset: String,
        #[arg(long, value_names = ["BACKGROUND", "SURFACE", "FOREGROUND", "ACCENT"], num_args = 4)]
        custom: Option<Vec<Color>>,
        #[arg(long, default_value_t = 50, value_parser = clap::value_parser!(u8).range(0..=100))]
        saturation: u8,
        #[arg(long, default_value_t = 50, value_parser = clap::value_parser!(u8).range(0..=100))]
        warmth: u8,
        #[arg(long, default_value_t = 50, value_parser = clap::value_parser!(u8).range(0..=100))]
        brightness: u8,
        #[arg(long, default_value_t = 50, value_parser = clap::value_parser!(u8).range(0..=100))]
        contrast: u8,
        #[arg(long, default_value_t = 50, value_parser = clap::value_parser!(u8).range(0..=100))]
        intensity: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum Mode {
    Dynamic,
    Preset,
    Hybrid,
    Custom,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Style {
    FieldNotes,
    Natural,
    Muted,
    Vibrant,
    Monochrome,
    DeepDark,
}

const FIELDNOTE: [(&str, &str, [&str; 9]); 5] = [
    (
        "field-notes",
        "Field Notes",
        [
            "191916", "24241f", "2c2d26", "36382f", "e1d9c8", "ada797", "929b7c", "b29a77",
            "c58f7a",
        ],
    ),
    (
        "foggy-morning",
        "Foggy Morning",
        [
            "1b2225", "242d31", "303d43", "435158", "dce4e5", "aabbbf", "a2bcac", "c7aa91",
            "d39b91",
        ],
    ),
    (
        "evergreen",
        "Evergreen",
        [
            "131b16", "1d2820", "2b382d", "3d4d3f", "dbe1ce", "a6b4a3", "a8bd89", "c5ac88",
            "ce9787",
        ],
    ),
    (
        "roadside-night",
        "Roadside Night",
        [
            "15151c", "20202c", "292b3b", "414255", "ded9e7", "aaa7bd", "9fb5a2", "c6a084",
            "d28f91",
        ],
    ),
    (
        "old-paper",
        "Old Paper",
        [
            "e8dfc9", "f3ead7", "e1d5bb", "b3a588", "302c24", "5a5246", "445739", "765336",
            "903f34",
        ],
    ),
];

fn bundled(id: &str, name: &str, values: [&str; 9]) -> (String, Palette) {
    let [
        background,
        surface,
        surface_alt,
        border,
        foreground,
        muted,
        primary,
        secondary,
        error,
    ] = values.map(|hex| format!("#{hex}").parse().expect("bundled color"));
    (
        id.into(),
        Palette {
            name: name.into(),
            author: None,
            colors: Colors {
                background,
                surface,
                surface_alt,
                border,
                foreground,
                muted,
                primary,
                secondary,
                error,
                warning: secondary,
                success: primary,
            },
            ansi: BTreeMap::new(),
        },
    )
}

fn presets(paths: &Paths) -> Result<BTreeMap<String, Palette>> {
    let mut result: BTreeMap<_, _> = FIELDNOTE
        .into_iter()
        .map(|(id, name, values)| bundled(id, name, values))
        .collect();
    result.extend(palette::list(&paths.config)?);
    Ok(result)
}

fn load_preset(paths: &Paths, id: &str) -> Result<Palette> {
    palette::valid_id(id)?;
    if let Some((id, name, values)) = FIELDNOTE.iter().find(|entry| entry.0 == id) {
        let path = paths.config.join("palettes").join(format!("{id}.toml"));
        if let Some(bytes) = safe_fs::read_optional(&path)? {
            return Palette::parse(std::str::from_utf8(&bytes)?);
        }
        return Ok(bundled(id, name, *values).1);
    }
    palette::load(&paths.config, id)
}

fn ink(color: Color, backgrounds: &[Color], target: f64) -> Color {
    let ratio = |color: Color| {
        backgrounds
            .iter()
            .map(|bg| color.contrast(*bg))
            .fold(21.0, f64::min)
    };
    let extreme = [Color(0, 0, 0), Color(255, 255, 255)]
        .into_iter()
        .max_by(|a, b| ratio(*a).total_cmp(&ratio(*b)))
        .unwrap();
    (0..=100)
        .map(|step| color.mix(extreme, f64::from(step) / 100.0))
        .find(|color| ratio(*color) >= target)
        .unwrap_or(extreme)
}

#[derive(Serialize)]
struct Document {
    version: u32,
    name: String,
    colors: BTreeMap<&'static str, Color>,
    ansi: Vec<Color>,
}

fn document(mut p: Palette, target: f64) -> Document {
    let c = &mut p.colors;
    let background = c.background;
    let monochrome_ink = ink(c.foreground, &[background], target);
    let fit_surface = |surface: Color| {
        (0..=100)
            .map(|step| surface.mix(background, f64::from(step) / 100.0))
            .find(|color| monochrome_ink.contrast(*color) >= target)
            .unwrap_or(background)
    };
    c.surface = fit_surface(c.surface);
    c.surface_alt = fit_surface(c.surface_alt);
    let hover = fit_surface(c.surface_alt.mix(monochrome_ink, 0.045));
    let pressed = fit_surface(c.surface_alt.mix(monochrome_ink, 0.10));
    let surfaces = [background, c.surface, c.surface_alt, hover, pressed];
    let readable = |color| ink(color, &surfaces, 4.5);
    c.foreground = ink(c.foreground, &surfaces, target);
    c.primary = readable(c.primary);
    c.secondary = readable(c.secondary);
    let accent_ink = ink(background, &[c.primary], 4.5);
    let selection = fit_surface(c.surface.mix(c.primary, 0.19));
    let accent_hover = c.primary.mix(c.foreground, 0.15);
    let accent_pressed = c.primary.mix(c.foreground, 0.25);
    let border = ink(c.border, &surfaces, 3.0);
    let colors = BTreeMap::from([
        ("background", background),
        ("backgroundAlt", c.surface),
        ("surface", c.surface),
        ("surfaceAlt", c.surface_alt),
        ("surfaceElevated", c.surface_alt),
        ("surfaceHover", hover),
        ("surfacePressed", pressed),
        ("foreground", c.foreground),
        ("foregroundSecondary", readable(c.muted)),
        ("foregroundMuted", readable(c.muted.mix(c.surface, 0.1))),
        ("foregroundDisabled", c.muted.mix(c.surface, 0.42)),
        ("accent", c.primary),
        ("accentHover", accent_hover),
        ("accentPressed", accent_pressed),
        ("accentMuted", selection),
        ("accentForeground", accent_ink),
        ("accentSecondary", c.secondary),
        ("border", border),
        ("borderSubtle", c.border),
        ("borderFocused", c.primary),
        ("selection", selection),
        ("selectionForeground", ink(c.foreground, &[selection], 4.5)),
        ("success", readable(c.success)),
        ("warning", readable(c.warning)),
        ("error", readable(c.error)),
        ("info", readable(Color::lch(0.65, 0.085, 235.0))),
        ("shadow", Color(0, 0, 0)),
        ("overlay", background),
        ("scrim", Color(0, 0, 0)),
        ("workspaceActive", c.primary),
        ("workspaceInactive", readable(c.muted)),
        ("notificationUnread", c.primary),
        ("switchActive", c.primary),
        ("switchInactive", border),
        ("slider", c.primary),
        ("progress", c.primary),
        ("listSelected", selection),
        ("windowActive", c.primary),
        ("windowInactive", border),
        (
            "lockForeground",
            ink(c.foreground, &[Color(61, 61, 61)], 7.0),
        ),
        ("lockWarning", ink(c.warning, &[Color(61, 61, 61)], 4.5)),
        ("lockError", ink(c.error, &[Color(61, 61, 61)], 4.5)),
        ("lockBorder", ink(c.primary, &[Color(61, 61, 61)], 3.0)),
    ]);
    let variables = p.variables();
    let ansi = (0..16)
        .map(|i| ink(variables[&format!("ansi{i}")], &[background], 4.5))
        .collect();
    Document {
        version: SCHEMA,
        name: p.name,
        colors,
        ansi,
    }
}

#[derive(Deserialize)]
struct ValidationDocument {
    version: u32,
    colors: BTreeMap<String, Color>,
    ansi: Vec<Color>,
}

impl ValidationDocument {
    fn verify(&self) -> Result<()> {
        ensure!(
            self.version == SCHEMA,
            "unsupported desktop palette version"
        );
        ensure!(
            self.ansi.len() == 16,
            "desktop palette requires 16 ANSI colors"
        );
        let read = |key| {
            self.colors
                .get(key)
                .copied()
                .with_context(|| format!("missing role {key}"))
        };
        let verify_pair = |foreground, background, target| {
            let ratio = read(foreground)?.contrast(read(background)?);
            ensure!(
                ratio >= target,
                "{foreground}/{background} contrast is {ratio:.2}:1, requires {target}:1"
            );
            Ok(())
        };
        for background in [
            "background",
            "surface",
            "surfaceElevated",
            "surfaceHover",
            "surfacePressed",
        ] {
            for foreground in [
                "foreground",
                "foregroundSecondary",
                "foregroundMuted",
                "accent",
            ] {
                verify_pair(foreground, background, 4.5)?;
            }
            verify_pair("border", background, 3.0)?;
        }
        verify_pair("accentForeground", "accent", 4.5)?;
        verify_pair("selectionForeground", "selection", 4.5)?;
        let background = read("background")?;
        for (index, color) in self.ansi.iter().enumerate() {
            ensure!(
                color.contrast(background) >= 4.5,
                "ANSI color {index} needs 4.5:1 contrast"
            );
        }
        Ok(())
    }
}

fn cache_dir(paths: &Paths) -> PathBuf {
    paths.cache.join(CACHE_REVISION)
}

pub fn run(paths: &Paths, args: Args) -> Result<()> {
    match args.command {
        Command::Catalog => {
            let catalog: BTreeMap<_, _> = presets(paths)?
                .into_iter()
                .map(|(id, palette)| (id, document(palette, 4.5)))
                .collect();
            println!("{}", serde_json::to_string(&catalog)?);
        }
        Command::Validate => {
            use std::io::Read;
            let mut input = Vec::new();
            std::io::stdin().take(65_537).read_to_end(&mut input)?;
            ensure!(input.len() <= 65_536, "desktop palette exceeds 64 KiB");
            serde_json::from_slice::<ValidationDocument>(&input)?.verify()?;
        }
        Command::ClearCache => {
            let path = cache_dir(paths);
            let dir = Dir::open(&path, true)?;
            let _lock = dir.lock()?;
            for entry in dir.toml_names()? {
                dir.remove(&entry)?;
            }
        }
        Command::Render {
            mode,
            style,
            image,
            preset,
            custom,
            saturation,
            warmth,
            brightness,
            contrast,
            intensity,
        } => {
            let mut p = load_preset(paths, &preset)?;
            if mode == Mode::Custom {
                let [background, surface, foreground, accent]: [Color; 4] = custom
                    .context("custom mode requires four colors")?
                    .try_into()
                    .expect("clap enforces four colors");
                p.name = "Custom".into();
                p.ansi.clear();
                p.colors.background = background;
                p.colors.surface = surface;
                p.colors.surface_alt = surface.mix(foreground, 0.06);
                p.colors.foreground = foreground;
                p.colors.muted = foreground.mix(surface, 0.27);
                p.colors.primary = accent;
            }
            if matches!(mode, Mode::Dynamic | Mode::Hybrid) {
                let image = image.context("wallpaper required for dynamic and hybrid modes")?;
                let before = fs::metadata(&image)?;
                ensure!(before.is_file(), "wallpaper must be a regular file");
                use std::os::unix::fs::MetadataExt;
                let identity = |m: &fs::Metadata| {
                    format!(
                        "{:x}-{:x}-{:x}-{:x}-{:x}-{:x}-{:x}",
                        m.dev(),
                        m.ino(),
                        m.len(),
                        m.mtime(),
                        m.mtime_nsec(),
                        m.ctime(),
                        m.ctime_nsec()
                    )
                };
                let fingerprint = identity(&before);
                // The cached artifact is the unstyled generator output. Final exports
                // always recompute from all settings and the current base preset.
                let cache = cache_dir(paths);
                let filename = format!("{fingerprint}.toml");
                let path = cache.join(&filename);
                let cached = safe_fs::read_optional(&path)
                    .ok()
                    .flatten()
                    .and_then(|bytes| Palette::parse(std::str::from_utf8(&bytes).ok()?).ok());
                let generated = if let Some(p) = cached {
                    p
                } else {
                    let p = generator::generate(&image, generator::Mode::Dark, "Wallpaper")?;
                    ensure!(
                        identity(&fs::metadata(&image)?) == fingerprint,
                        "wallpaper changed during generation"
                    );
                    if let Ok(dir) = Dir::open(&cache, true) {
                        if let Ok(_lock) = dir.lock() {
                            if let Ok(bytes) = toml::to_string(&p) {
                                let _ = safe_fs::write(&path, bytes.as_bytes(), true);
                            }
                        }
                    }
                    p
                };
                ensure!(
                    identity(&fs::metadata(&image)?) == fingerprint,
                    "wallpaper changed during generation"
                );
                let (chroma_scale, max_chroma, shade, natural) = match style {
                    Style::FieldNotes => (0.73, 0.10, 0.0, 0.28),
                    Style::Natural => (1.0, 0.16, 0.0, 1.0),
                    Style::Muted => (0.45, 0.065, 0.0, 0.45),
                    Style::Vibrant => (1.25, 0.19, 0.0, 0.65),
                    Style::Monochrome => (0.0, 0.0, 0.0, 0.85),
                    Style::DeepDark => (0.85, 0.12, -0.07, 0.55),
                };
                let tune = |color: Color| {
                    let [l, a, b] = color.oklab();
                    let lightness = if p.colors.background.luminance() > 0.4 && mode == Mode::Hybrid
                    {
                        1.0 - l
                    } else {
                        l
                    };
                    Color::lch(
                        (lightness + (f64::from(intensity) - 50.0) * 0.002).clamp(0.12, 0.92),
                        (a.hypot(b) * chroma_scale * f64::from(saturation) / 50.0).min(max_chroma),
                        color.hue() + (f64::from(warmth) - 50.0) * 0.40,
                    )
                };
                let primary = tune(generated.colors.primary);
                let secondary = tune(generated.colors.secondary);
                if mode == Mode::Dynamic {
                    let tone = |source: Color, base: Color| {
                        let color = base.mix(source, natural);
                        let [l, a, b] = color.oklab();
                        Color::lch(
                            (l + shade + (f64::from(brightness) - 50.0) * 0.0015).clamp(0.08, 0.48),
                            if matches!(style, Style::Monochrome) {
                                0.0
                            } else {
                                a.hypot(b).min(0.027)
                            },
                            color.hue() + (f64::from(warmth) - 50.0) * 0.65,
                        )
                    };
                    let base = bundled(FIELDNOTE[0].0, FIELDNOTE[0].1, FIELDNOTE[0].2)
                        .1
                        .colors;
                    let g = &generated.colors;
                    p.colors = g.clone();
                    p.colors.background = tone(g.background, base.background);
                    p.colors.surface = tone(g.surface, base.surface);
                    p.colors.surface_alt = tone(g.surface_alt, base.surface_alt);
                    if matches!(style, Style::FieldNotes) {
                        p.colors.foreground = base.foreground;
                        p.colors.muted = base.muted;
                    }
                    p.ansi = generated.ansi;
                    p.name = format!(
                        "Wallpaper · {}",
                        style.to_possible_value().unwrap().get_name()
                    );
                } else {
                    p.name = format!("{} · Hybrid", p.name);
                }
                p.colors.primary = primary;
                p.colors.secondary = secondary;
            }
            println!(
                "{}",
                serde_json::to_string(&document(p, 4.5 + f64::from(contrast) * 0.025))?
            );
        }
    }
    Ok(())
}
