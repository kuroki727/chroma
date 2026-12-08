use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};
use tempfile::{TempDir, tempdir};

const APPEARANCE: &str = ".obsidian/appearance.json";
const SNIPPET: &str = ".obsidian/snippets/chroma.css";
const ORIGINAL: &str = r#"{"enabledCssSnippets":["personal"],"cssTheme":"The Field Notes","showRibbon":false,"extra":{"keep":true}}"#;

struct Fixture {
    _root: TempDir,
    config: PathBuf,
    vault: PathBuf,
}

fn ok(output: Output) -> Vec<u8> {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

impl Fixture {
    fn new() -> Self {
        let root = tempdir().unwrap();
        let config = root.path().join("chroma");
        let vault = root.path().join("vault with spaces");
        fs::create_dir(&config).unwrap();
        fs::create_dir_all(vault.join(".obsidian/snippets")).unwrap();
        fs::write(vault.join(APPEARANCE), ORIGINAL).unwrap();
        fs::write(
            vault.join(".obsidian/snippets/personal.css"),
            "/* personal */",
        )
        .unwrap();
        fs::write(
            config.join("obsidian.toml"),
            format!(
                "vault = {:?}\nexecutable = '/usr/bin/true'\n",
                vault.to_str().unwrap()
            ),
        )
        .unwrap();
        Self {
            _root: root,
            config,
            vault,
        }
    }

    fn git(&self, arguments: &[&str]) -> Vec<u8> {
        ok(Command::new("git")
            .current_dir(&self.vault)
            .args(arguments)
            .output()
            .unwrap())
    }

    fn run(&self, arguments: &[&str], input: Option<&[u8]>) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_chroma"))
            .arg("--config-dir")
            .arg(&self.config)
            .args(arguments)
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

    fn palette(&self, mode: &str, extra: &[&str]) -> Vec<u8> {
        let mut args = vec!["desktop", "render", "--mode", mode];
        args.extend(extra);
        ok(self.run(&args, None))
    }

    fn image(&self, name: &str, color: [u8; 3]) -> PathBuf {
        let file = self.vault.parent().unwrap().join(name);
        image::RgbImage::from_pixel(100, 100, image::Rgb(color))
            .save(&file)
            .unwrap();
        file
    }

    fn apply(&self, palette: &[u8]) -> String {
        ok(self.run(&["obsidian", "apply"], Some(palette)));
        fs::read_to_string(self.vault.join(SNIPPET)).unwrap()
    }
}

#[test]
fn palette_modes_wallpaper_updates_and_disable_restore_only_chroma() {
    let f = Fixture::new();
    ok(f.run(&["obsidian", "status"], None));
    let dark = f.palette("preset", &[]);
    let first = f.apply(&dark);
    assert!(first.contains("color-scheme: dark"));
    for token in [
        "--field-ground",
        "--code-keyword",
        "graph-view.color-fill",
        "--table-border-color",
        "--checkbox-color",
        "--callout-warning",
        "--tab-background-active",
    ] {
        assert!(first.contains(token), "missing {token}");
    }
    let appearance = fs::read(f.vault.join(APPEARANCE)).unwrap();
    let mut expected: serde_json::Value = serde_json::from_str(ORIGINAL).unwrap();
    expected["enabledCssSnippets"] = serde_json::json!(["personal", "chroma"]);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&appearance).unwrap(),
        expected
    );

    let light = f.palette(
        "custom",
        &["--custom", "#FFF8EE", "#F2EDE3", "#181818", "#63452F"],
    );
    assert!(f.apply(&light).contains("color-scheme: light"));
    let wallpaper_a = f.image("wallpaper-a.png", [160, 54, 35]);
    let wallpaper_b = f.image("wallpaper-b.png", [28, 91, 166]);
    let render_image =
        |mode: &str, image: &Path| f.palette(mode, &["--image", image.to_str().unwrap()]);
    let dynamic_a = f.apply(&render_image("dynamic", &wallpaper_a));
    let dynamic_b = f.apply(&render_image("dynamic", &wallpaper_b));
    assert_ne!(dynamic_a, dynamic_b);
    assert_ne!(f.apply(&render_image("hybrid", &wallpaper_b)), dynamic_b);
    assert_eq!(fs::read(f.vault.join(APPEARANCE)).unwrap(), appearance);

    ok(f.run(&["obsidian", "disable"], None));
    assert!(
        !fs::read_to_string(f.vault.join(SNIPPET))
            .unwrap()
            .contains("--")
    );
    expected["enabledCssSnippets"] = serde_json::json!(["personal"]);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&fs::read(f.vault.join(APPEARANCE)).unwrap())
            .unwrap(),
        expected
    );
    assert_eq!(
        fs::read_to_string(f.vault.join(".obsidian/snippets/personal.css")).unwrap(),
        "/* personal */"
    );
    ok(f.run(&["obsidian", "rollback"], None));
    assert_eq!(fs::read(f.vault.join(APPEARANCE)).unwrap(), appearance);
    ok(f.run(&["obsidian", "rollback"], None));
    assert_eq!(
        fs::read_to_string(f.vault.join(SNIPPET)).unwrap(),
        dynamic_b
    );
}

#[test]
fn git_migration_preserves_local_settings_and_palette_updates_keep_index_clean() {
    let f = Fixture::new();
    f.git(&["init", "-q"]);
    fs::write(
        f.vault.join(".gitignore"),
        format!("{APPEARANCE}\n{SNIPPET}\n**/.chroma-*.tmp\n"),
    )
    .unwrap();
    f.git(&["add", "-f", "--", APPEARANCE]);
    let commit = |message| {
        f.git(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            message,
        ]);
    };
    f.git(&["add", "--", ".obsidian/snippets/personal.css"]);
    commit("Shared appearance before migration");
    let mobile = f.vault.with_file_name("second device");
    ok(Command::new("git")
        .arg("clone")
        .arg("-q")
        .arg(&f.vault)
        .arg(&mobile)
        .output()
        .unwrap());
    let mobile_git = |arguments: &[&str]| {
        ok(Command::new("git")
            .current_dir(&mobile)
            .args(arguments)
            .output()
            .unwrap())
    };
    let mobile_appearance = ORIGINAL.replace("The Field Notes", "Mobile theme");
    fs::write(mobile.join(APPEARANCE), &mobile_appearance).unwrap();
    let mobile_backup = fs::read(mobile.join(APPEARANCE)).unwrap();
    // Simulate resolving the tracked file before pulling, with a verified backup.
    mobile_git(&["restore", "--", APPEARANCE]);
    assert!(!f.run(&["obsidian", "status"], None).status.success());
    let palette = f.palette("preset", &[]);
    assert!(
        !f.run(&["obsidian", "apply"], Some(&palette))
            .status
            .success()
    );
    assert_eq!(
        fs::read_to_string(f.vault.join(APPEARANCE)).unwrap(),
        ORIGINAL
    );
    assert!(!f.vault.join(SNIPPET).exists());

    f.git(&["rm", "--cached", "--", APPEARANCE]);
    f.git(&["add", "--", ".gitignore", ".obsidian/snippets/personal.css"]);
    commit("Ignore local appearance");
    mobile_git(&["pull", "-q", "--ff-only"]);
    assert!(!mobile.join(APPEARANCE).exists());
    fs::write(mobile.join(APPEARANCE), &mobile_backup).unwrap();
    assert!(mobile_git(&["status", "--porcelain"]).is_empty());
    assert_eq!(
        fs::read_to_string(mobile.join(APPEARANCE)).unwrap(),
        mobile_appearance
    );
    f.apply(&palette);
    assert!(f.git(&["status", "--porcelain"]).is_empty());

    ok(f.run(&["obsidian", "rollback"], None));
    assert_eq!(
        fs::read_to_string(f.vault.join(APPEARANCE)).unwrap(),
        ORIGINAL
    );
    assert!(!f.vault.join(SNIPPET).exists());
    assert!(f.git(&["status", "--porcelain"]).is_empty());
}

#[test]
fn preserves_unmanaged_css_invalid_json_and_external_edits() {
    let f = Fixture::new();
    let palette = f.palette("preset", &[]);
    let snippet = f.vault.join(SNIPPET);
    fs::write(&snippet, "/* user chroma.css */").unwrap();
    assert!(
        !f.run(&["obsidian", "apply"], Some(&palette))
            .status
            .success()
    );
    assert_eq!(
        fs::read_to_string(&snippet).unwrap(),
        "/* user chroma.css */"
    );
    fs::remove_file(&snippet).unwrap();
    let appearance = f.vault.join(APPEARANCE);
    fs::write(&appearance, "{invalid").unwrap();
    assert!(
        !f.run(&["obsidian", "apply"], Some(&palette))
            .status
            .success()
    );
    assert!(!snippet.exists());
    fs::write(&appearance, ORIGINAL).unwrap();
    f.apply(&palette);
    fs::write(&snippet, "/* external edit */").unwrap();
    assert!(!f.run(&["obsidian", "rollback"], None).status.success());
    assert_eq!(fs::read_to_string(&snippet).unwrap(), "/* external edit */");
}
