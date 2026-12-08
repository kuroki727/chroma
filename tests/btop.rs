use std::{
    io::Write,
    process::{Command, Stdio},
};
use tempfile::tempdir;

#[test]
fn semantic_theme_updates_and_rolls_back_without_overwriting_other_settings() {
    let root = tempdir().unwrap();
    let config = root.path().join("config");
    let state = root.path().join("state");
    let btop = config.join("btop");
    std::fs::create_dir_all(&btop).unwrap();
    let conf = btop.join("btop.conf");
    let theme = btop.join("themes/chroma.theme");
    let original = "# User config\r\ncolor_theme = \"Default\"\r\nupdate_ms = 2700\r\ntheme_background = False\r\n";
    std::fs::write(&conf, original).unwrap();
    let run = |operation, input: Option<String>| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_chroma"))
            .args(["btop", operation])
            .env("XDG_CONFIG_HOME", &config)
            .env("XDG_STATE_HOME", &state)
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        if let Some(input) = input {
            child
                .stdin
                .take()
                .unwrap()
                .write_all(input.as_bytes())
                .unwrap();
        }
        child.wait_with_output().unwrap()
    };
    let palette = |accent: &str| {
        let mut roles = serde_json::Map::new();
        for role in [
            "background",
            "foreground",
            "accentSecondary",
            "selection",
            "selectionForeground",
            "foregroundMuted",
            "foregroundSecondary",
            "borderSubtle",
            "info",
            "success",
            "border",
            "surface",
            "surfaceAlt",
            "warning",
            "error",
        ] {
            roles.insert(role.into(), "#102030".into());
        }
        roles.insert("foreground".into(), "#FFFFFF".into());
        roles.insert("accent".into(), accent.into());
        serde_json::json!({"version": 1, "name": "Fixture", "colors": roles}).to_string()
    };
    let require_ok = |output: std::process::Output| {
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    assert!(
        !run("apply", Some(palette("#ff0000\ninvalid")))
            .status
            .success()
    );
    assert!(!theme.exists());
    require_ok(run("apply", Some(palette("#ABCDEF"))));
    let first = std::fs::read_to_string(&theme).unwrap();
    let installed = std::fs::read_to_string(&conf).unwrap();
    assert_eq!(installed, original.replace("\"Default\"", "\"chroma\""));
    let keys: std::collections::BTreeSet<_> = first
        .lines()
        .map(|line| {
            let (key, value) = line
                .strip_prefix("theme[")
                .unwrap()
                .split_once("]=\"")
                .unwrap();
            let hex = value.strip_prefix('#').unwrap().strip_suffix('"').unwrap();
            assert_eq!(hex.len(), 6);
            assert!(hex.bytes().all(|c| c.is_ascii_hexdigit()));
            key
        })
        .collect();
    assert_eq!(keys.len(), 48);
    assert_eq!(keys.len(), first.lines().count());
    assert!(
        first.contains("theme[title]=\"#ABCDEF\"") || first.contains("theme[title]=\"#abcdef\"")
    );

    require_ok(run("apply", Some(palette("#FEDCBA"))));
    require_ok(run("apply", Some(palette("#FEDCBA"))));
    assert_ne!(std::fs::read_to_string(&theme).unwrap(), first);
    require_ok(run("rollback", None));
    assert_eq!(std::fs::read_to_string(&theme).unwrap(), first);
    require_ok(run("rollback", None));
    assert!(!theme.exists());
    assert_eq!(std::fs::read_to_string(&conf).unwrap(), original);
    std::fs::write(&theme, "user theme").unwrap();
    assert!(!run("apply", Some(palette("#ABCDEF"))).status.success());
    assert_eq!(std::fs::read_to_string(&theme).unwrap(), "user theme");
}

#[test]
fn desktop_palette_modes_apply_and_rollback_in_order() {
    let root = tempdir().unwrap();
    let command = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_chroma"));
        command
            .env("XDG_CONFIG_HOME", root.path().join("config"))
            .env("XDG_STATE_HOME", root.path().join("state"))
            .env("XDG_CACHE_HOME", root.path().join("cache"));
        command
    };
    let theme = root.path().join("config/btop/themes/chroma.theme");
    let image = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/interlaced-rgba.png"
    );
    let mut themes = Vec::new();

    for args in [
        &["preset", "--preset", "nord"][..],
        &["dynamic", "--image", image],
        &["hybrid", "--image", image, "--preset", "nord"],
        &[
            "custom", "--custom", "#191916", "#24241F", "#E1D9C8", "#929B7C",
        ],
    ] {
        let mut palette = command()
            .args(["desktop", "render", "--mode"])
            .args(args)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let result = command()
            .args(["btop", "apply"])
            .stdin(palette.stdout.take().unwrap())
            .output()
            .unwrap();
        assert!(palette.wait().unwrap().success(), "render {}", args[0]);
        assert!(
            result.status.success(),
            "apply {}: {}",
            args[0],
            String::from_utf8_lossy(&result.stderr)
        );
        let current = std::fs::read(&theme).unwrap();
        assert_ne!(themes.last(), Some(&current));
        themes.push(current);
    }

    while themes.pop().is_some() {
        let result = command().args(["btop", "rollback"]).output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        match themes.last() {
            Some(previous) => assert_eq!(&std::fs::read(&theme).unwrap(), previous),
            None => assert!(!theme.exists()),
        }
    }
}
