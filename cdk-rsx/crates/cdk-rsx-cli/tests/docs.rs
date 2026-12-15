use std::{fs, process::Command};

#[test]
fn docs_uses_the_selected_locked_features() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let app = root.join("app");
    let dep = root.join("takt");
    fs::create_dir_all(app.join("src"))?;
    fs::create_dir_all(dep.join("src"))?;
    fs::create_dir_all(dep.join("docs"))?;
    fs::write(app.join("src/lib.rs"), "")?;
    fs::write(dep.join("src/lib.rs"), "")?;
    let guide = dep.join("docs/authoring.md");
    fs::write(&guide, "Optional guide")?;
    fs::write(
        dep.join("Cargo.toml"),
        "[package]\nname = 'cdk-rsx-takt'\nversion = '0.1.0'\n",
    )?;
    fs::write(
        app.join("Cargo.toml"),
        r#"[workspace]
[package]
name = "app"
version = "0.1.0"
edition = "2024"
[dependencies]
cdk-rsx-takt = { path = "../takt", optional = true }
[features]
extra = []
workflow = ["dep:cdk-rsx-takt"]
"#,
    )?;
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_cdk-rsx"))
            .current_dir(&app)
            .args(args)
            .arg("--offline")
            .output()
    };
    let lock = run(&["lock"])?;
    assert!(lock.status.success(), "{lock:?}");
    let lookup = |features: &[&str]| {
        let mut args = vec!["docs", "cdk-rsx-takt", "docs/authoring.md"];
        args.extend_from_slice(features);
        run(&args)
    };
    let missing = lookup(&[])?;
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("missing from this app's locked"));
    for flags in [
        &[
            "--features",
            "workflow",
            "-F",
            "extra",
            "--no-default-features",
        ][..],
        &["--all-features"],
    ] {
        let found = lookup(flags)?;
        assert!(found.status.success(), "{found:?}");
        assert_eq!(
            String::from_utf8(found.stdout)?.trim(),
            guide.to_str().unwrap()
        );
    }
    Ok(())
}
