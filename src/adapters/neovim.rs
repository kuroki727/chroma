use super::{
    reload,
    semantic::{SemanticPalette, read_document},
};
use crate::{
    Context, Result,
    config::{Config, Paths},
    engine::{Entry, State, apply, rollback},
    ensure,
    palette::{Palette, colors::Color},
    safe_fs::{Dir, Snapshot},
};
use serde::Deserialize;
use std::collections::BTreeMap;

const FILE: &str = "generated/neovim/palette.json";
const ROLES: &[&str] = &[
    "background",
    "surface",
    "surfaceElevated",
    "surfaceHover",
    "foreground",
    "foregroundSecondary",
    "foregroundMuted",
    "accent",
    "accentForeground",
    "border",
    "selection",
    "selectionForeground",
    "success",
    "warning",
    "error",
    "info",
];

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// Check for Neovim and report the palette path.
    Status,
    /// Write a palette from a Chroma desktop document on stdin.
    Apply,
    /// Tell running Neovim instances to restore their previous colorscheme.
    Disable,
    /// Restore the previous generated palette or disabled state.
    Rollback,
}

#[derive(Deserialize)]
struct Input {
    #[serde(flatten)]
    palette: SemanticPalette,
    ansi: [Color; 16],
}

fn render() -> Result<(Palette, serde_json::Value)> {
    let Input { palette, ansi } = read_document()?;
    ensure!(palette.version == 1, "unsupported desktop palette version");
    let colors = ROLES
        .iter()
        .map(|&role| Ok((role, palette.color(role)?)))
        .collect::<Result<BTreeMap<_, _>>>()?;
    let history = palette.history_palette()?;
    let document = serde_json::json!({
        "version": 1, "enabled": true, "name": history.name, "colors": colors, "ansi": ansi
    });
    Ok((history, document))
}

pub fn run(mut paths: Paths, command: Command) -> Result<()> {
    paths.state = paths.state.join("neovim");
    let path = paths.config.join(FILE);
    paths.check_output(&path)?;
    let config = Config::default();

    if matches!(command, Command::Rollback) {
        return rollback::rollback(&paths, &config, true);
    }
    if matches!(command, Command::Status | Command::Apply) {
        ensure!(
            reload::available("nvim"),
            "Neovim executable is unavailable"
        );
    }
    if matches!(command, Command::Status) {
        println!("{}", serde_json::json!({"path": path}));
        return Ok(());
    }

    let disabling = matches!(command, Command::Disable);
    let rendered = if disabling { None } else { Some(render()?) };
    if disabling && !path.try_exists()? {
        return Ok(());
    }

    let state_dir = Dir::open(&paths.state, !disabling)?;
    let _lock = state_dir.lock()?;
    let state = State::load(&paths.state)?;
    ensure!(
        state.pending.is_none(),
        "interrupted operation; run chroma neovim rollback"
    );

    let dir = Dir::open(
        path.parent().context("missing palette directory")?,
        !disabling,
    )?;
    let file = path
        .file_name()
        .context("missing palette filename")?
        .to_owned();
    dir.check_writable()?;
    dir.check_target(&file)?;
    let before = dir.read(&file)?;
    let managed = state
        .current
        .as_ref()
        .and_then(|current| current.files.get(&path));
    ensure!(
        before.is_none() || before.as_ref() == managed,
        "existing unmanaged or edited Neovim palette"
    );
    let (history, document) = match rendered {
        Some(rendered) => rendered,
        None if before.is_none() => return Ok(()),
        None => (
            state
                .current
                .as_ref()
                .context("missing managed palette")?
                .palette
                .clone(),
            serde_json::json!({"version": 1, "enabled": false}),
        ),
    };
    let after = Snapshot {
        mode: 0o600,
        bytes: serde_json::to_vec(&document)?,
    };
    if before.as_ref() == Some(&after) {
        return Ok(());
    }
    let plan = apply::Plan {
        dirs: vec![(dir, file)],
        entries: vec![Entry {
            adapter: "neovim".into(),
            path,
            before,
            after,
        }],
        outputs: vec![],
        reports: vec![],
        inputs: Default::default(),
    };
    apply::commit(
        &paths,
        &config,
        ("neovim", history),
        true,
        &state,
        &plan,
        |_| Ok(()),
    )?;
    Ok(())
}
