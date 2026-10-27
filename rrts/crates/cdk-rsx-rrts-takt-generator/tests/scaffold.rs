use cdk_rsx_takt_generator::Workflow;
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

fn document() -> Value {
    json!({
        "FormatVersion": 1,
        "Workflow": {"Id": "fixture.scaffold", "Version": 1},
        "Modules": {"M": "./memory/v1", "R": "./Rules", "O": "./Operations"},
        "Types": {"Memory": "M.Memory", "Data": "M.Progress", "Error": "M.Error", "Operations": "O.Operations"},
        "Progress": ["Request"],
        "StartAt": "Run",
        "States": {
            "Run": {"Type": "Local", "Capabilities": ["Read"], "Input": "Request", "Output": "Request", "Handler": "ops.run", "Next": "Done"},
            "Done": {"Type": "Succeed", "Input": "Request"}
        }
    })
}

#[test]
fn draft_uses_generated_handler_signatures_and_leaves_schema_to_the_author() {
    let source = document().to_string();
    let workflow = Workflow::new("src/workflows/local/local.takt.json", &source);
    let scaffold = workflow.scaffold().unwrap();
    let operations = &scaffold.files[Path::new("operations.rs")];
    assert!(operations.contains("impl generated::Bindings for Operations"));
    let generated = workflow.generate().unwrap();
    let signature = generated
        .code
        .lines()
        .find(|line| line.starts_with("fn run("))
        .unwrap();
    assert!(operations.contains(signature.trim_end_matches(';')));
    assert!(operations.contains("todo!(\"Implement this operation\")"));
    let memory = &scaffold.files[Path::new("memory/v1.rs")];
    assert!(memory.contains("compile_error!"));
    assert!(!memory.contains("pub enum Progress"));
    assert!(!memory.contains("pub struct Request"));
    assert!(!memory.contains("use super"));
    assert!(scaffold.files[Path::new("mod.rs")].contains("cdk_rsx_takt::workflow!(\"local\")"));
}

#[test]
fn remote_handler_draft_returns_a_future_and_does_not_invent_participant_contracts() {
    let mut document = document();
    document["States"]["Run"]["Type"] = "Remote".into();
    document["States"]["Run"]
        .as_object_mut()
        .unwrap()
        .remove("Capabilities");
    document["States"]["Run"]["Contract"] = "R.contract".into();
    let source = document.to_string();
    let scaffold = Workflow::new("src/workflows/local/local.takt.json", &source)
        .scaffold()
        .unwrap();
    let operations = &scaffold.files[Path::new("operations.rs")];
    assert!(operations.contains("async move { todo!"));
    let rules = &scaffold.files[Path::new("rules.rs")];
    assert!(!rules.contains("ParticipantContract {"));
    assert!(!rules.contains("safety:"));
}

#[test]
fn prebuilt_adapter_draft_requires_an_explicit_associated_type() {
    let mut document = document();
    document["States"]["Run"]
        .as_object_mut()
        .unwrap()
        .remove("Handler");
    document["States"]["Run"]["Operation"] = "ops.run".into();
    let source = document.to_string();
    let scaffold = Workflow::new("src/workflows/local/local.takt.json", &source)
        .scaffold()
        .unwrap();
    let operations = &scaffold.files[Path::new("operations.rs")];
    assert!(operations.contains("// type OperationRun<'a>"));
    assert!(!operations.contains("type OperationRun<'a> = ()"));
}

#[test]
fn shared_modules_are_referenced_without_creating_local_replacements() {
    let source = document().to_string();
    let scaffold = Workflow::new("src/workflows/local/local.takt.json", &source)
        .module("R", "crate::shared::rules")
        .scaffold()
        .unwrap();
    assert!(!scaffold.files.contains_key(Path::new("rules.rs")));
    assert!(!scaffold.files[Path::new("mod.rs")].contains("pub mod rules;"));
    assert!(scaffold.files[Path::new("operations.rs")].contains("use crate::shared::rules as R;"));
}

#[test]
fn reserved_module_filenames_reject_the_plan_before_writing() {
    for module in [
        "./mod",
        "./Mod",
        "./memory",
        "./Memory",
        "./generated",
        "./Generated",
    ] {
        let mut document = document();
        document["Modules"]["O"] = module.into();
        let source = document.to_string();
        let error = Workflow::new("src/workflows/local/local.takt.json", &source)
            .scaffold()
            .unwrap_err();
        assert_eq!(error.error.0.len(), 1, "{module}: {error}");
        assert_eq!(error.error.0[0].path, "/Modules/O", "{module}: {error}");
        assert!(
            error.error.0[0]
                .message
                .contains("reserves mod, memory and generated"),
            "{module}: {error}"
        );
    }
}

#[test]
fn raw_identifier_overrides_cannot_bypass_reserved_filenames() {
    let source = document().to_string();
    for module in ["r#mod", "r#memory", "r#generated"] {
        let error = Workflow::new("src/workflows/local/local.takt.json", &source)
            .module("O", format!("crate::workflows::local::{module}"))
            .scaffold()
            .unwrap_err();
        assert_eq!(error.error.0.len(), 1, "{module}: {error}");
        assert_eq!(error.error.0[0].path, "/Modules/O", "{module}: {error}");
        assert!(
            error.error.0[0]
                .message
                .contains("reserves mod, memory and generated"),
            "{module}: {error}"
        );
    }
}

#[test]
fn repeated_scaffolding_preserves_all_handwritten_code() {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let directory = std::env::temp_dir().join(format!(
        "takt-scaffold-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(directory.join("memory")).unwrap();
    fs::write(
        directory.join("memory/v1.rs"),
        "handwritten complete schema",
    )
    .unwrap();
    fs::write(directory.join("operations.rs"), "handwritten handlers").unwrap();
    let source = document().to_string();
    let scaffold = Workflow::new("src/workflows/local/local.takt.json", &source)
        .scaffold()
        .unwrap();
    let report = scaffold.write_to(&directory).unwrap();
    assert_eq!(report.existing.len(), 2);
    assert_eq!(report.created.len(), 3);
    assert_eq!(
        fs::read_to_string(directory.join("memory/v1.rs")).unwrap(),
        "handwritten complete schema"
    );
    assert_eq!(
        fs::read_to_string(directory.join("operations.rs")).unwrap(),
        "handwritten handlers"
    );
    let again = scaffold.write_to(&directory).unwrap();
    assert!(again.created.is_empty());
    assert_eq!(again.existing.len(), scaffold.files.len());
    fs::remove_dir_all(directory).unwrap();
}
