use chroma::palette::colors::Color;
use image::{Rgb, RgbImage};
use serde_json::Value;
use std::{path::Path, process::Command};
use tempfile::tempdir;

fn desktop(config: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_chroma"));
    command.arg("--config-dir").arg(config).arg("desktop");
    command
}

fn json(command: &mut Command) -> Value {
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn color(palette: &Value, key: &str) -> Color {
    palette["colors"][key].as_str().unwrap().parse().unwrap()
}

fn verify(palette: &Value) {
    assert_eq!(palette["version"], 1);
    let ansi = palette["ansi"].as_array().unwrap();
    assert_eq!(ansi.len(), 16);
    for bg in [
        "background",
        "surface",
        "surfaceElevated",
        "surfaceHover",
        "surfacePressed",
    ] {
        for fg in [
            "foreground",
            "foregroundSecondary",
            "foregroundMuted",
            "accent",
        ] {
            assert!(
                color(palette, fg).contrast(color(palette, bg)) >= 4.5,
                "{fg}/{bg}"
            );
        }
        assert!(color(palette, "border").contrast(color(palette, bg)) >= 3.0);
    }
    for (fg, bg) in [
        ("accentForeground", "accent"),
        ("selectionForeground", "selection"),
    ] {
        assert!(color(palette, fg).contrast(color(palette, bg)) >= 4.5);
    }
    for entry in ansi {
        let color: Color = entry.as_str().unwrap().parse().unwrap();
        assert!(
            color.contrast(
                palette["colors"]["background"]
                    .as_str()
                    .unwrap()
                    .parse()
                    .unwrap()
            ) >= 4.5
        );
    }
}

#[test]
fn catalog_and_extreme_custom_palettes_are_readable() {
    let config = tempdir().unwrap();
    let catalog = json(desktop(config.path()).arg("catalog"));
    assert!(catalog["old-paper"].is_object());
    assert!(catalog["nord"].is_object());
    for palette in catalog.as_object().unwrap().values() {
        verify(palette);
    }
    for input in [
        ["#000000", "#FFFFFF", "#1A1A1A", "#030303"],
        ["#FFFFFF", "#000000", "#EEEEEE", "#EEEEEE"],
        ["#777777", "#CCCCCC", "#808080", "#777777"],
    ] {
        let custom = json(
            desktop(config.path())
                .args(["render", "--mode", "custom", "--custom"])
                .args(input),
        );
        verify(&custom);
    }
}

#[test]
fn image_modes_are_deterministic_and_use_a_parameter_independent_source_cache() {
    let config = tempdir().unwrap();
    for (extension, base) in [
        ("jpg", [240, 240, 245]),
        ("png", [8, 11, 19]),
        ("png", [245, 45, 70]),
        ("jpg", [100, 100, 100]),
    ] {
        let image = config.path().join(format!("Цвет {base:?}.{extension}"));
        RgbImage::from_fn(64, 64, |x, y| {
            let offset = ((x + y) % 8) as u8;
            Rgb(base.map(|channel: u8| channel.saturating_add(offset)))
        })
        .save(&image)
        .unwrap();
        let render = |mode: &str, style: &str| {
            json(
                desktop(config.path())
                    .args(["render", "--mode", mode, "--style", style, "--image"])
                    .arg(&image),
            )
        };
        let dynamic = render("dynamic", "field-notes");
        verify(&dynamic);
        assert_eq!(dynamic, render("dynamic", "field-notes"));
        let deep = render("dynamic", "deep-dark");
        verify(&deep);
        assert_ne!(
            deep["colors"]["background"],
            dynamic["colors"]["background"]
        );
        let monochrome = render("dynamic", "monochrome");
        verify(&monochrome);
        let Color(r, g, b) = color(&monochrome, "accent");
        assert_eq!((r, g), (g, b));
        let hybrid = render("hybrid", "field-notes");
        let preset = render("preset", "field-notes");
        assert_eq!(
            hybrid["colors"]["background"],
            preset["colors"]["background"]
        );
        assert_eq!(hybrid["colors"]["surface"], preset["colors"]["surface"]);
    }
    let count = config
        .path()
        .join("cache")
        .join("desktop-v1")
        .read_dir()
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "toml"))
        .count();
    assert_eq!(count, 4);
    assert!(
        desktop(config.path())
            .arg("clear-cache")
            .status()
            .unwrap()
            .success()
    );
    let missing = desktop(config.path())
        .args(["render", "--mode", "dynamic", "--image", "missing.png"])
        .output()
        .unwrap();
    assert!(!missing.status.success());
}
