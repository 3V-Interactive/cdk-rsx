use serde_json::Value;
use std::process::Command;

#[test]
fn target_discovery_matches_the_cli_and_does_not_create_files() {
    let dir = tempfile::tempdir().unwrap();
    let invoke = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_cdk-rsx"))
            .current_dir(dir.path())
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?} {output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    let listing = invoke(&["model", "targets"]);
    let catalog: Value = serde_json::from_str(&invoke(&["model", "targets", "--json"])).unwrap();
    assert_eq!(catalog["default"], "ic");
    let targets = catalog["targets"].as_array().unwrap();
    let find = |id: &str| targets.iter().find(|t| t["id"] == id).unwrap();
    let supports_icrc = |id| {
        find(id)["standards"]
            .as_array()
            .unwrap()
            .iter()
            .any(|name| name == "icrc")
    };
    assert_eq!(find("ic")["installed"], true);
    assert!(supports_icrc("ic"));
    assert_eq!(find("portable")["installed"], false);
    assert!(!supports_icrc("portable"));
    for target in targets {
        let id = target["id"].as_str().unwrap();
        assert!(listing.contains(id));
        assert!(listing.contains(target["witness"].as_str().unwrap()));
        assert!(
            listing.contains(
                target["starter"][0]
                    .as_str()
                    .unwrap()
                    .rsplit('/')
                    .next()
                    .unwrap()
            )
        );
        for operation in ["init", "check", "compare", "export"] {
            let help = invoke(&["model", operation, "--help"]);
            assert!(help.contains("--target") && help.contains(id), "{help}");
        }
    }
    assert!(dir.path().read_dir().unwrap().next().is_none());
}
