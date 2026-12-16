use cdk_rsx_takt_generator::{RustBindings, Workflow, generate, workflow, write_workflows};
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

fn document() -> Value {
    json!({
        "FormatVersion": 1,
        "Workflow": {"Id": "fixture.registration", "Version": 1},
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
fn json_module_paths_select_the_real_rust_modules() {
    let source = document().to_string();
    let workflow = Workflow::new("src/workflows/local/local.takt.json", &source);
    let expected = RustBindings {
        modules: [
            ("M".into(), "crate::workflows::local::memory::v1".into()),
            ("R".into(), "crate::workflows::local::rules".into()),
            ("O".into(), "crate::workflows::local::operations".into()),
        ]
        .into(),
    };
    assert_eq!(
        serde_json::to_value(workflow.bindings().unwrap()).unwrap(),
        serde_json::to_value(&expected).unwrap(),
    );
    let inferred = workflow.generate().unwrap();
    let manual = generate(&source, &expected).unwrap();
    assert_eq!(inferred.code, manual.code);
    assert_eq!(
        serde_json::to_value(inferred.source_map).unwrap(),
        serde_json::to_value(manual.source_map).unwrap(),
    );
}

#[test]
fn workflow_macro_embeds_the_declared_compiler_tracked_source() {
    let workflow = workflow!("tests/fixtures/contract.takt.json").scope("crate::purchase");
    assert_eq!(
        workflow.document(),
        std::path::Path::new("tests/fixtures/contract.takt.json")
    );
    assert_eq!(
        workflow.source(),
        include_str!("fixtures/contract.takt.json")
    );
}

#[test]
fn custom_layouts_and_external_aliases_are_explicit() {
    let mut document = document();
    document["Modules"]["R"] = "mo:shared/rules".into();
    let source = document.to_string();
    let workflow = Workflow::new("graphs/local.takt.json", &source)
        .scope("crate::jobs::local")
        .module("R", "shared::rules");
    let bindings = workflow.bindings().unwrap();
    assert_eq!(bindings.modules["M"], "crate::jobs::local::memory::v1");
    assert_eq!(bindings.modules["R"], "shared::rules");
    assert!(workflow.generate().is_ok());
}

#[test]
fn relative_parent_acronym_and_keyword_modules_resolve_without_a_registry() {
    let mut document = document();
    document["Modules"]["R"] = "../HTTPRules".into();
    document["Modules"]["O"] = "./type".into();
    let source = document.to_string();
    let workflow = Workflow::new("src/workflows/local/local.takt.json", &source);
    let bindings = workflow.bindings().unwrap();
    assert_eq!(bindings.modules["R"], "crate::workflows::http_rules");
    assert_eq!(bindings.modules["O"], "crate::workflows::local::r#type");
}

#[test]
fn diagnostics_name_the_document_alias_and_solution() {
    let mut document = document();
    document["Modules"]["R"] = "mo:shared/rules".into();
    let source = document.to_string();
    let error = Workflow::new("src/workflows/local/local.takt.json", &source)
        .bindings()
        .unwrap_err();
    assert_eq!(error.error.0[0].path, "/Modules/R");
    let message = error.to_string();
    assert!(message.contains("local.takt.json"), "{message}");
    assert!(message.contains("/Modules/R"), "{message}");
    assert!(message.contains(".module("), "{message}");
}

#[test]
fn undeclared_and_invalid_overrides_are_rejected_together() {
    let source = document().to_string();
    let error = Workflow::new("src/workflows/local/local.takt.json", &source)
        .module("R", "crate::rules()")
        .module("Api", "crate::api")
        .bindings()
        .unwrap_err();
    assert_eq!(error.error.0.len(), 2);
    assert_eq!(error.error.0[0].path, "/Modules/R");
    assert_eq!(error.error.0[1].path, "/Modules/Api");
}

#[test]
fn custom_layouts_cannot_silently_infer_an_unrelated_scope() {
    let source = document().to_string();
    let error = Workflow::new("graphs/local.takt.json", &source)
        .bindings()
        .unwrap_err();
    assert!(error.to_string().contains(".scope("));
    for scope in ["workflows::local", "crate::local()", "crate::type"] {
        assert!(
            Workflow::new("graphs/local.takt.json", &source)
                .scope(scope)
                .bindings()
                .is_err(),
            "{scope}"
        );
    }
}

#[test]
fn module_resolution_rejects_crate_escape_and_non_module_segments() {
    for module in [
        "../../../rules",
        "./not-a-module",
        "./memory/v1.rs",
        "./",
        "./self",
    ] {
        let mut document = document();
        document["Modules"]["R"] = module.into();
        let source = document.to_string();
        let error = Workflow::new("src/local/local.takt.json", &source)
            .bindings()
            .unwrap_err();
        assert_eq!(error.error.0[0].path, "/Modules/R", "{module}");
    }
}

#[test]
fn prebuilt_operation_ports_come_from_the_graph() {
    let mut document = document();
    document["Progress"] = json!(["Request", "Result"]);
    document["States"]["Run"] = json!({"Type":"Local", "Capabilities":["Read"], "Operation":"ops.run", "Input":"Request", "Output":"Result", "Next":"Done"});
    document["States"]["Done"]["Input"] = "Result".into();
    let source = document.to_string();
    let workflow = Workflow::new("src/workflows/local/local.takt.json", &source);
    let generated = workflow.generate().unwrap();
    assert!(generated.code.contains("type OperationRun<'a>"));
    assert!(workflow.bindings().unwrap().modules.contains_key("M"));
}

struct Temporary(PathBuf);
impl Temporary {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "takt-registration-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn graph(&self, path: &str, source: &str) -> PathBuf {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, source).unwrap();
        path
    }
}
impl Drop for Temporary {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn batch_preflights_all_graphs_and_name_collisions_before_replacing_output() {
    let temporary = Temporary::new();
    let source = document().to_string();
    let first = temporary.graph("first/local.takt.json", &source);
    let second = temporary.graph("second/local.takt.json", &source);
    let output = temporary.0.join("out");
    fs::create_dir(&output).unwrap();
    fs::write(output.join("local.rs"), "previous generated code").unwrap();
    let error = write_workflows(
        &output,
        [
            Workflow::new(&first, &source).scope("crate::first"),
            Workflow::new(&second, &source).scope("crate::second"),
        ],
    )
    .unwrap_err();
    assert!(error.to_string().contains("already registered"));
    assert_eq!(
        fs::read_to_string(output.join("local.rs")).unwrap(),
        "previous generated code"
    );
    let broken = temporary.graph("broken.takt.json", "{}");
    assert!(
        write_workflows(
            &output,
            [
                Workflow::new(&first, &source).scope("crate::first"),
                Workflow::new(&broken, "{}").scope("crate::broken"),
            ]
        )
        .is_err()
    );
    assert_eq!(
        fs::read_to_string(output.join("local.rs")).unwrap(),
        "previous generated code"
    );
}

#[test]
fn batch_writes_graph_maps_and_original_source_descriptors() {
    let temporary = Temporary::new();
    let source = document().to_string();
    let path = temporary.graph("local.takt.json", &source);
    let output = temporary.0.join("out");
    let written = write_workflows(
        &output,
        [Workflow::new(&path, &source).scope("crate::local")],
    )
    .unwrap();
    assert_eq!(written, [output.join("local.rs")]);
    assert!(
        fs::read_to_string(&written[0])
            .unwrap()
            .contains("crate::local::memory::v1")
    );
    assert!(output.join("local.rs.map.json").is_file());
    let descriptor = fs::read_to_string(output.join("local.rs.source.json")).unwrap();
    assert!(descriptor.contains("local.takt.json"));
}

#[test]
fn proof_cli_matches_build_registration_and_refuses_to_mix_outputs() {
    let temporary = Temporary::new();
    let source = include_str!("fixtures/remote.takt.json");
    let document = temporary.graph("send.takt.json", source);
    let output = temporary.0.join("generated");
    let bindings = temporary.graph(
        "bindings.json",
        r#"{"modules":{"R":"crate::shared::rules"}}"#,
    );
    let registration = Workflow::new(&document, source)
        .scope("crate::delivery")
        .module("R", "crate::shared::rules");
    write_workflows(&output, [registration.clone()]).unwrap();
    let read = |file: PathBuf| serde_json::from_slice::<Value>(&fs::read(file).unwrap()).unwrap();
    let descriptor = read(output.join("send.rs.source.json"));
    let proof = temporary.0.join("proof");
    let command = || {
        std::process::Command::new(env!("CARGO_BIN_EXE_takt-gen"))
            .arg("proof")
            .arg(&document)
            .arg(&proof)
            .args(["--scope", "crate::delivery", "--bindings"])
            .arg(&bindings)
            .output()
            .unwrap()
    };
    let result = command();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let manifest = read(proof.join("workflow.json"));
    assert_eq!(manifest, registration.proof().unwrap().manifest);
    assert_eq!(manifest["sourceBlake3"], descriptor["source_hash"]);
    assert_eq!(manifest["rustBlake3"], descriptor["code_hash"]);
    assert_eq!(manifest["mapBlake3"], descriptor["map_hash"]);
    assert_eq!(manifest["bindings"]["R"], "crate::shared::rules");
    assert!(proof.join("WorkflowData.tla").is_file());
    for check in manifest["checks"].as_array().unwrap() {
        let config = fs::read_to_string(proof.join(check["config"].as_str().unwrap())).unwrap();
        if let Some(invariant) = check["expectedViolation"].as_str() {
            assert!(config.lines().any(|line| line.trim() == invariant));
        }
    }
    assert!(!command().status.success());
}
