use serde_json::Value;
use std::{fs, path::Path, process::Command};

fn proof(dir: &Path, args: &[&str], success: bool) -> Vec<u8> {
    let output = Command::new(env!("CARGO_BIN_EXE_cdk-rsx"))
        .current_dir(dir)
        .env_remove("TLC_JAR")
        .env_remove("POCKET_IC_BIN")
        .arg("proof")
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.success(), success, "{args:?} {output:?}");
    output.stdout
}

#[test]
fn starters_select_the_target_and_preserve_existing_work() {
    for (args, model, target) in [
        (&["init"][..], "Pickup", "ic"),
        (&["init", "--target", "ic"][..], "Pickup", "ic"),
        (&["init", "--target", "portable"][..], "Vault", "portable"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        proof(path, args, true);
        let plan = path.join("proof/verification.toml");
        let contents = fs::read_to_string(&plan).unwrap();
        assert!(contents.contains(&format!("\"--target\", \"{target}\"")));
        assert!(contents.contains(&format!("proof/{model}.tla")));
        let source = fs::read_to_string(path.join(format!("proof/{model}.tla"))).unwrap();
        assert_eq!(source.contains("EXTENDS ICRules"), target == "ic");
        for file in [format!("{model}.cfg"), "Broken.cfg".into()] {
            assert!(path.join("proof").join(file).is_file());
        }
        fs::write(&plan, "my plan").unwrap();
        proof(path, args, false);
        proof(path, &["init", "--manifest-only"], false);
        assert_eq!(fs::read_to_string(plan).unwrap(), "my plan");
    }

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    fs::create_dir(path.join("proof")).unwrap();
    fs::write(path.join("proof/Application.tla"), "my model").unwrap();
    proof(path, &["init", "--manifest-only"], true);
    assert_eq!(fs::read_dir(path.join("proof")).unwrap().count(), 2);
    assert_eq!(
        fs::read_to_string(path.join("proof/Application.tla")).unwrap(),
        "my model"
    );
}

#[test]
fn doctor_selects_plan_tools_and_never_runs_custom_commands() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    let doctor = |args: &[&str]| -> Value {
        let command = [&["doctor", "--json"][..], args].concat();
        serde_json::from_slice(&proof(path, &command, false)).unwrap()
    };
    assert!(
        doctor(&[])["checks"][1]["fix"]
            .as_str()
            .unwrap()
            .contains("proof init")
    );
    proof(path, &["init"], true);
    let plan = path.join("proof/verification.toml");
    let contents = fs::read_to_string(&plan).unwrap()
        + r#"
[[check]]
name = "owner"
kind = "contracts"
command = ["{cli}", "proof", "contracts", "--require=owner-index"]

[[check]]
name = "trace"
kind = "workflow"
claims = ["SafeStock"]
command = ["{cli}", "prove", "--tlc-jar={tlc}", "--trace-scenario=test.mjs"]

[[check]]
name = "manual"
kind = "workflow"
claims = ["SafeStock"]
command = ["{cli}", "prove", "--tlc-jar", "{tlc}", "--takt-producer", "absent"]

[[check]]
name = "other"
kind = "custom"
claims = ["SafeStock"]
command = ["python3", "-c", "open('ran', 'w').close()"]
"#;
    fs::write(&plan, &contents).unwrap();
    let design = doctor(&["--design-only"]);
    assert_eq!(design["ready"], false);
    let checks = design["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 3);
    assert_eq!(checks[2]["tool"], "TLC");
    assert!(checks[2]["fix"].as_str().unwrap().contains("TLC_JAR"));
    assert_eq!(design["notes"], serde_json::json!([]));
    fs::write(path.join("wrong.jar"), "tampered").unwrap();
    let full = doctor(&["--tlc-jar", "wrong.jar"]);
    let check = |tool| {
        full["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["tool"] == tool)
            .unwrap()
    };
    assert_eq!(check("TLC")["path"], "wrong.jar");
    assert_eq!(check("TLC")["ready"], false);
    assert_eq!(check("PocketIC")["ready"], false);
    assert_eq!(check("Kani")["ready"], false);
    for tool in ["Rust", "Node.js", "Z3"] {
        assert!(check(tool)["ready"].is_boolean());
    }
    assert_eq!(full["notes"].as_array().unwrap().len(), 1);
    assert!(!path.join("ran").exists());
    assert!(!path.join("target").exists());
    assert_eq!(fs::read_to_string(plan).unwrap(), contents);
}

#[test]
fn qualification_reaches_the_runner_only_for_full_checks() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    proof(path, &["check", "--qualify", "--design-only"], false);
    assert!(!path.join("target").exists());
    proof(path, &["init"], true);
    proof(path, &["check", "--qualify", "--out-dir", "result"], false);
    let report: Value =
        serde_json::from_slice(&fs::read(path.join("result/report.json")).unwrap()).unwrap();
    assert_eq!(report["qualificationRequested"], true);
    assert_eq!(report["qualified"], false);
    assert_eq!(report["status"], "unresolved");
}
