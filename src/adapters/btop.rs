use crate::{
    Context, Result,
    config::{Config, Paths},
    engine::{Entry, State, apply, rollback},
    ensure,
    palette::{Colors, Palette, colors::Color},
    safe_fs::{Dir, Snapshot},
};
use serde::Deserialize;
use std::{collections::BTreeMap, fmt::Write, io::Read};

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// Apply a versioned semantic palette read from stdin.
    Apply,
    /// Restore the previous theme and theme selection.
    Rollback,
}

#[derive(Deserialize)]
struct SemanticPalette {
    version: u32,
    name: String,
    colors: BTreeMap<String, Color>,
}

impl SemanticPalette {
    fn color(&self, role: &str) -> Result<Color> {
        self.colors
            .get(role)
            .copied()
            .with_context(|| format!("missing role {role}"))
    }

    fn theme(&self) -> Result<String> {
        let mut theme = String::new();
        let mut set = |key: &str, role| -> Result<()> {
            writeln!(theme, "theme[{key}]=\"{}\"", self.color(role)?)?;
            Ok(())
        };
        for (key, role) in [
            ("main_bg", "background"),
            ("main_fg", "foreground"),
            ("title", "accent"),
            ("hi_fg", "accentSecondary"),
            ("selected_bg", "selection"),
            ("selected_fg", "selectionForeground"),
            ("inactive_fg", "foregroundMuted"),
            ("graph_text", "foregroundSecondary"),
            ("meter_bg", "borderSubtle"),
            ("proc_misc", "info"),
            ("cpu_box", "accent"),
            ("mem_box", "success"),
            ("net_box", "info"),
            ("proc_box", "accentSecondary"),
            ("div_line", "border"),
            ("proc_pause_bg", "selection"),
            ("proc_follow_bg", "selection"),
            ("proc_banner_bg", "surface"),
            ("proc_banner_fg", "foreground"),
            ("followed_bg", "selection"),
            ("followed_fg", "selectionForeground"),
        ] {
            set(key, role)?;
        }
        for (graph, roles) in [
            ("temp", ["info", "warning", "error"]),
            ("cpu", ["success", "warning", "error"]),
            ("free", ["border", "success", "accent"]),
            ("cached", ["border", "info", "accent"]),
            ("available", ["border", "accentSecondary", "success"]),
            ("used", ["accent", "warning", "error"]),
            ("download", ["border", "info", "accent"]),
            ("upload", ["border", "accentSecondary", "warning"]),
            ("process", ["success", "warning", "error"]),
        ] {
            for (stop, role) in ["start", "mid", "end"].into_iter().zip(roles) {
                set(&format!("{graph}_{stop}"), role)?;
            }
        }
        Ok(theme)
    }

    fn history_palette(&self) -> Result<Palette> {
        Ok(Palette {
            name: self.name.clone(),
            author: None,
            colors: Colors {
                background: self.color("background")?,
                surface: self.color("surface")?,
                surface_alt: self.color("surfaceAlt")?,
                border: self.color("border")?,
                foreground: self.color("foreground")?,
                muted: self.color("foregroundMuted")?,
                primary: self.color("accent")?,
                secondary: self.color("accentSecondary")?,
                error: self.color("error")?,
                warning: self.color("warning")?,
                success: self.color("success")?,
            },
            ansi: BTreeMap::new(),
        })
    }
}

fn select_theme(config: &str) -> String {
    const SELECTION: &str = "color_theme = \"chroma\"";
    let mut result = String::new();
    let mut found = false;
    for line in config.split_inclusive('\n') {
        if line
            .split_once('=')
            .is_some_and(|(key, _)| key.trim() == "color_theme")
        {
            result.push_str(SELECTION);
            if line.ends_with("\r\n") {
                result.push_str("\r\n");
            } else if line.ends_with('\n') {
                result.push('\n');
            }
            found = true;
        } else {
            result.push_str(line);
        }
    }
    if !found {
        let newline = if config.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        if !result.is_empty() && !result.ends_with('\n') {
            result.push_str(newline);
        }
        result.push_str(SELECTION);
        result.push_str(newline);
    }
    result
}

pub fn run(mut paths: Paths, command: Command) -> Result<()> {
    // btop has its own journal so shell palette updates do not advance the
    // history of adapters managed by the regular Chroma CLI.
    paths.state = paths.state.join("btop");
    let config = Config::default();
    if matches!(command, Command::Rollback) {
        return rollback::rollback(&paths, &config, true);
    }
    let mut bytes = Vec::new();
    std::io::stdin().take(65_537).read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= 65_536, "desktop palette exceeds 64 KiB");
    let palette: SemanticPalette = serde_json::from_slice(&bytes)?;
    ensure!(palette.version == 1, "unsupported desktop palette version");
    let theme = palette.theme()?;
    let history = palette.history_palette()?;
    let root = paths.xdg_config.join("btop");
    let theme_path = root.join("themes/chroma.theme");
    let config_path = root.join("btop.conf");
    paths.check_output(&theme_path)?;
    paths.check_output(&config_path)?;

    let state_dir = Dir::open(&paths.state, true)?;
    let _lock = state_dir.lock()?;
    let state = State::load(&paths.state)?;
    ensure!(
        state.pending.is_none(),
        "interrupted operation; run chroma btop rollback"
    );
    Dir::open(&root.join("themes"), true)?;
    let mut plan = apply::Plan {
        outputs: vec![],
        entries: vec![],
        dirs: vec![],
        reports: vec![],
        inputs: Default::default(),
    };

    for path in [theme_path, config_path] {
        let (dir, file) = Dir::parent(&path)?;
        dir.check_target(&file)?;
        let before = dir.read(&file)?;
        let bytes = if path.ends_with("chroma.theme") {
            let managed = state
                .current
                .as_ref()
                .and_then(|current| current.files.get(&path));
            ensure!(
                before.is_none()
                    || before.as_ref() == managed
                    || before
                        .as_ref()
                        .is_some_and(|old| old.bytes == theme.as_bytes()),
                "existing unmanaged or edited btop theme: {}",
                path.display()
            );
            theme.as_bytes().to_vec()
        } else {
            let text =
                std::str::from_utf8(before.as_ref().map_or(&[], |old| old.bytes.as_slice()))?;
            select_theme(text).into_bytes()
        };
        let after = Snapshot {
            bytes,
            mode: before.as_ref().map_or(0o600, |old| old.mode),
        };
        if before.as_ref() != Some(&after) {
            plan.entries.push(Entry {
                adapter: "btop".into(),
                path,
                before,
                after,
            });
            plan.dirs.push((dir, file));
        }
    }
    if !plan.entries.is_empty() {
        apply::commit(
            &paths,
            &config,
            ("btop", history),
            true,
            &state,
            &plan,
            |_| Ok(()),
        )?;
    }
    Ok(())
}
