use chroma::palette::colors::Color;
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Output, Stdio},
};

const THEME: &str = "generated/telegram/chroma.tdesktop-theme";

fn run(root: &Path, args: &[&str], input: Option<&[u8]>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_chroma"))
        .env("PATH", root)
        .arg("--config-dir")
        .arg(root.join("config"))
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Some(input) = input {
        child.stdin.take().unwrap().write_all(input).unwrap();
    }
    child.wait_with_output().unwrap()
}

fn ok(output: Output) -> Vec<u8> {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

#[test]
fn renders_each_mode_and_rolls_back_wallpaper_changes() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let executable = root.join("Telegram");
    let file = root.join("config").join(THEME);
    let status = ["telegram", "status"];
    assert!(!run(root, &status, None).status.success());
    assert!(!root.join("config").exists());
    // Detection must not execute Telegram.
    fs::write(&executable, "#!/bin/sh\nexit 42\n").unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).unwrap();
    let report: serde_json::Value = serde_json::from_slice(&ok(run(root, &status, None))).unwrap();
    assert_eq!(report["path"].as_str(), file.to_str());
    assert!(!root.join("config").exists());

    let wall_a = root.join("wall a.png");
    let wall_b = root.join("wall b.png");
    for (path, rgb) in [(&wall_a, [112, 150, 78]), (&wall_b, [152, 74, 113])] {
        image::RgbImage::from_pixel(100, 100, image::Rgb(rgb))
            .save(path)
            .unwrap();
    }
    let apply = ["telegram", "apply"];
    let mut themes = Vec::new();
    for args in [
        vec!["--mode", "preset", "--preset", "field-notes"],
        vec!["--mode", "preset", "--preset", "old-paper"],
        vec!["--mode", "hybrid", "--image", wall_a.to_str().unwrap()],
        vec![
            "--mode", "custom", "--custom", "#faf4ed", "#eee1d4", "#30241d", "#8b4e34",
        ],
        vec!["--mode", "dynamic", "--image", wall_b.to_str().unwrap()],
        vec!["--mode", "dynamic", "--image", wall_a.to_str().unwrap()],
    ] {
        let palette = ok(run(root, &[vec!["desktop", "render"], args].concat(), None));
        ok(run(root, &apply, Some(&palette)));
        let contents = fs::read_to_string(&file).unwrap();
        let colors: BTreeMap<_, _> = contents
            .lines()
            .skip(1)
            .map(|line| {
                let (key, value) = line.split_once(": ").unwrap();
                (key, value.trim_end_matches(';'))
            })
            .collect();

        for (fg, bg) in [
            ("windowFg", "windowBg"),
            ("dialogsTextFg", "dialogsBg"),
            ("dialogsTextFgOver", "dialogsBgOver"),
            ("dialogsTextFgActive", "dialogsBgActive"),
            ("dialogsUnreadFg", "dialogsUnreadBg"),
            ("historyTextInFg", "msgInBg"),
            ("historyTextOutFg", "msgOutBg"),
            ("historyLinkInFg", "msgInBg"),
            ("historyLinkOutFg", "msgOutBg"),
            ("historyTextOutFgSelected", "msgOutBgSelected"),
            ("historyComposeAreaFg", "historyComposeAreaBg"),
            ("historyComposeAreaFgService", "historyComposeAreaBg"),
            ("activeButtonFg", "activeButtonBg"),
            ("boxTextFg", "boxBg"),
            ("toastFg", "toastBg"),
        ] {
            let ratio = colors[fg]
                .parse::<Color>()
                .unwrap()
                .contrast(colors[bg].parse::<Color>().unwrap());
            assert!(ratio >= 4.5, "{fg}/{bg}: {ratio:.2}");
        }
        themes.push(contents);
    }
    assert_ne!(themes[0], themes[1]);
    assert_ne!(themes[4], themes[5]);
    assert_eq!(
        fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o600
    );

    fs::remove_file(executable).unwrap();
    assert!(!run(root, &apply, Some(b"{}")).status.success());
    ok(run(root, &["telegram", "rollback"], None));
    assert_eq!(fs::read_to_string(&file).unwrap(), themes[4]);

    fs::write(&file, "user edits").unwrap();
    assert!(!run(root, &["telegram", "rollback"], None).status.success());
    assert_eq!(fs::read_to_string(file).unwrap(), "user edits");
}
