use cdk_rsx_takt_generator::{RustBindings, check, generate};
use serde_json::{Value, json};

fn graph() -> Value {
    json!({
        "FormatVersion": 1,
        "Workflow": { "Id": "authoring", "Version": 1 },
        "Modules": { "M": "./memory/lib", "R": "./rules", "O": "./operations" },
        "Types": { "Data": "M.Progress", "Error": "M.Error", "Memory": "M.Memory", "Operations": "O.Operations" },
        "Progress": ["Request", "Result"],
        "StartAt": "Done",
        "States": { "Done": { "Type": "Succeed", "Input": "Request" } }
    })
}
fn bindings() -> RustBindings {
    RustBindings {
        modules: [
            ("M".into(), "crate::memory".into()),
            ("R".into(), "crate::rules".into()),
            ("O".into(), "crate::operations".into()),
        ]
        .into(),
    }
}
fn mapped(document: &Value, text: &str, path: &str) {
    let generated = generate(&document.to_string(), &bindings()).unwrap();
    let lines: Vec<_> = generated.code.lines().collect();
    assert!(
        generated
            .source_map
            .iter()
            .any(|entry| entry.path == path && lines[entry.line - 1].contains(text)),
        "{path}: missing {text}"
    );
}

#[test]
fn declared_operations_name_resolves_without_instantiating_its_generic_family() {
    let mut document = graph();
    document["Types"]["Operations"] = json!("O.Missing");
    mapped(
        &document,
        "use O::Missing as __TaktDeclaredOperations;",
        "/Types/Operations",
    );
}

#[test]
fn taskless_and_overridden_defaults_keep_typechecked_references() {
    let mut document = graph();
    document["Defaults"] = json!("R.policy");
    mapped(
        &document,
        "let _:flow::Policy<Error>=R::policy;",
        "/Defaults",
    );
    document["Defaults"] = json!({"Retry": [{"When": "R.retry", "Backoff": "R.backoff"}]});
    mapped(
        &document,
        "let _:bool=R::retry(error);",
        "/Defaults/Retry/0/When",
    );
    mapped(
        &document,
        "let _:flow::Backoff=R::backoff;",
        "/Defaults/Retry/0/Backoff",
    );
    // Supplying a task-level retry does not hide a bad default declaration.
    document["StartAt"] = json!("Task");
    document["States"]["Task"] = json!({"Type": "Local", "Input": "Request", "Output": "Request", "Handler": "ops.task", "Capabilities": ["State"], "Retry": [], "Next": "Done"});
    mapped(
        &document,
        "let _:bool=R::retry(error);",
        "/Defaults/Retry/0/When",
    );
}

#[test]
fn unused_scoped_defaults_and_coordination_still_declare_typed_dependencies() {
    let mut document = graph();
    document["Defaults"] = json!("ops.policy");
    document["Coordination"] = json!({"Reactor": "ops.coordinator"});
    let generated = generate(&document.to_string(), &bindings()).unwrap();
    assert!(
        generated
            .code
            .contains("fn policy(&self) -> flow::Policy<Error>;")
    );
    assert!(
        generated
            .code
            .contains("type ReactorCoordinator<'a>:flow::coordination::Coordination")
    );
    mapped(&document, "fn policy(&self)", "/Defaults");
    mapped(
        &document,
        "type ReactorCoordinator",
        "/Coordination/Reactor",
    );
    mapped(
        &document,
        "coordination(&self.operations.coordinator());",
        "/Coordination/Reactor",
    );
}

#[test]
fn carrier_types_come_from_the_selected_enum_and_keep_array_locations() {
    let mut document = graph();
    document["Types"]["Data"] = json!("M.v1.Carrier");
    mapped(
        &document,
        "<Progress as M::v1::__takt_Carrier::Request>::Payload",
        "/Progress/0",
    );
    mapped(
        &document,
        "<Progress as M::v1::__takt_Carrier::Result>::Payload",
        "/Progress/1",
    );
    document["Progress"] = json!(["Request", "Request"]);
    assert!(
        check(&document.to_string()).is_err(),
        "stage names are unique"
    );
    document["Progress"] = json!({"Request": "M.Request"});
    assert!(
        check(&document.to_string()).is_err(),
        "the current format owns only stage names"
    );
}

#[test]
fn prebuilt_operations_require_explicit_consistent_stages() {
    let mut document = graph();
    document["StartAt"] = json!("First");
    document["States"]["First"] = json!({"Type": "Transform", "Operation": "ops.transform", "Input": "Request", "Output": "Result", "Next": "Second"});
    document["States"]["Second"] = json!({"Type": "Transform", "Operation": "ops.transform", "Input": "Result", "Output": "Request", "Next": "Done"});
    assert!(check(&document.to_string()).is_ok());
    let error = generate(&document.to_string(), &bindings()).unwrap_err();
    assert!(
        error
            .0
            .iter()
            .any(|entry| entry.path == "/States/Second/Operation"
                && entry.message.contains("incompatible"))
    );
    document["States"]["Second"]["Input"] = json!("Request");
    document["States"]["Second"]["Output"] = json!("Result");
    assert!(generate(&document.to_string(), &bindings()).is_ok());
    mapped(
        &document,
        "type OperationTransform",
        "/States/First/Operation",
    );
    document["States"]["First"]
        .as_object_mut()
        .unwrap()
        .remove("Input");
    assert!(
        check(&document.to_string())
            .unwrap_err()
            .0
            .iter()
            .any(|entry| entry.path == "/States/First/Input")
    );
}

#[test]
fn scoped_handler_reuse_leaves_projection_equality_to_rustc() {
    let mut document = graph();
    document["StartAt"] = json!("First");
    document["States"]["First"] = json!({"Type": "Transform", "Handler": "ops.step", "Input": "Request", "Output": "Result", "Next": "Second"});
    document["States"]["Second"] = json!({"Type": "Transform", "Handler": "ops.step", "Input": "Result", "Output": "Request", "Next": "Done"});
    let generated = generate(&document.to_string(), &bindings()).unwrap();
    assert_eq!(generated.code.matches("fn step(&self, value:").count(), 1);
    mapped(&document, "fn step(&self, value:", "/States/First/Handler");
    mapped(
        &document,
        "let output: <Progress as M::__takt_Progress::Request>::Payload = self.operations.step(value);",
        "/States/Second/Handler",
    );
}

#[test]
fn recipes_check_declared_request_action_and_reply_types_at_their_use() {
    let mut document = graph();
    document["StartAt"] = json!("Send");
    document["States"]["Send"] = json!({
        "Type": "Remote", "Input": "Request", "Output": "Result", "Contract": "R.contract", "Next": "Apply",
        "Call": {"Interface": "R.Service", "Method": "send", "RequestType": "R.Arguments", "ReplyType": "R.Response", "Request": "R.prepare", "Reply": "R.reply"}
    });
    document["States"]["Apply"] = json!({
        "Type": "Local", "Input": "Request", "Output": "Result", "Capabilities": ["Dispatch"], "Next": "Done",
        "Dispatch": {"ActionType": "R.Action", "Plan": "R.plan", "Submit": "ops.submit", "Error": "ops.error"}
    });
    let generated = generate(&document.to_string(), &bindings()).unwrap();
    assert!(generated.code.contains("let plan:flow::RemotePlan<R::Arguments,<Progress as M::__takt_Progress::Result>::Payload,Error>=R::prepare(value);"));
    assert!(generated.code.contains("let plan:flow::DispatchPlan<R::Action,<Progress as M::__takt_Progress::Result>::Payload,Error>=R::plan(context, value);"));
    mapped(
        &document,
        "let reply:flow::Reply<<Progress as M::__takt_Progress::Result>::Payload,Error>=R::reply(value, result);",
        "/States/Send/Call/Reply",
    );
    mapped(
        &document,
        "type DispatchError",
        "/States/Apply/Dispatch/Submit",
    );
}
