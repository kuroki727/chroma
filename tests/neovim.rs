use serde_json::Value;
use std::{
    fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Output, Stdio},
};

fn run(root: &Path, args: &[&str], input: Option<&[u8]>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_chroma"))
        .env("PATH", root)
        .arg("--config-dir")
        .arg(root.join("config"))
        .arg("--state-dir")
        .arg(root.join("state"))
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
fn generates_valid_palette_and_journals_disable_and_rollback() {
    let sandbox = tempfile::tempdir().unwrap();
    let root = sandbox.path();
    let file = root.join("config/generated/neovim/palette.json");
    let status = ["neovim", "status"];
    let apply = ["neovim", "apply"];
    let disable = ["neovim", "disable"];
    let rollback = ["neovim", "rollback"];
    assert!(!run(root, &status, None).status.success());
    ok(run(root, &disable, None));
    assert!(!root.join("config").exists());
    let executable = root.join("nvim");
    fs::write(&executable, "#!/bin/sh\nexit 42\n").unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).unwrap();
    let report: Value = serde_json::from_slice(&ok(run(root, &status, None))).unwrap();
    assert_eq!(report["path"].as_str(), file.to_str());
    assert!(!root.join("config").exists());

    let dark = ok(run(
        root,
        &[
            "desktop",
            "render",
            "--mode",
            "preset",
            "--preset",
            "field-notes",
        ],
        None,
    ));
    let light = ok(run(
        root,
        &[
            "desktop",
            "render",
            "--mode",
            "preset",
            "--preset",
            "old-paper",
        ],
        None,
    ));
    let mut input: Value = serde_json::from_slice(&dark).unwrap();
    input["ansi"] = serde_json::json!(["#000000"]);
    assert!(
        !run(root, &apply, Some(&serde_json::to_vec(&input).unwrap()))
            .status
            .success()
    );
    assert!(!file.exists());
    ok(run(root, &apply, Some(&dark)));
    let first = fs::read(&file).unwrap();
    let generated: Value = serde_json::from_slice(&first).unwrap();
    let expected: Value = serde_json::from_slice(&dark).unwrap();
    assert_eq!(
        generated["colors"]["background"],
        expected["colors"]["background"]
    );
    assert_eq!(generated["name"], expected["name"]);
    assert_eq!(generated["ansi"], expected["ansi"]);
    assert_eq!(generated["enabled"], true);
    ok(run(root, &apply, Some(&dark)));
    ok(run(root, &apply, Some(&light)));
    let second = fs::read(&file).unwrap();
    assert_ne!(first, second);

    fs::remove_file(executable).unwrap();
    ok(run(root, &disable, None));
    let disabled: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(
        disabled,
        serde_json::json!({"version": 1, "enabled": false})
    );
    ok(run(root, &disable, None));
    ok(run(root, &rollback, None));
    assert_eq!(fs::read(&file).unwrap(), second);
    ok(run(root, &rollback, None));
    assert_eq!(fs::read(&file).unwrap(), first);
    ok(run(root, &rollback, None));
    assert!(!file.exists());
}

#[test]
fn protects_unmanaged_palette() {
    let sandbox = tempfile::tempdir().unwrap();
    let root = sandbox.path();
    let directory = root.join("config/generated/neovim");
    fs::create_dir_all(&directory).unwrap();
    let file = directory.join("palette.json");
    fs::write(&file, "user data").unwrap();
    let executable = root.join("nvim");
    fs::write(&executable, "").unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).unwrap();
    let input = ok(run(
        root,
        &[
            "desktop",
            "render",
            "--mode",
            "preset",
            "--preset",
            "field-notes",
        ],
        None,
    ));
    let result = run(root, &["neovim", "apply"], Some(&input));
    assert!(!result.status.success());
    assert_eq!(fs::read_to_string(file).unwrap(), "user data");
}
