use std::process::Command;

#[test]
fn tool_help_lists_commands_without_writing_files() {
    let working_directory = tempfile::tempdir().unwrap();
    for args in [
        ["tool", "--help"].as_slice(),
        ["tool", "wire-runtime-js", "--help"].as_slice(),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_cdk-rsx"))
            .current_dir(working_directory.path())
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        let help = String::from_utf8(output.stdout).unwrap();
        assert!(help.contains("wire-runtime-js <output-directory>"));
        assert!(help.contains("check-wire <wasm> <wire.json>"));
    }
    assert!(
        working_directory
            .path()
            .read_dir()
            .unwrap()
            .next()
            .is_none()
    );
}
