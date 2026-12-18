use crate::{Diagnostic, Error, SCHEMA, pointer};
use serde_json::{Map, Value};
use std::{collections::BTreeSet, sync::OnceLock};

fn schema() -> &'static jsonschema::Validator {
    static SCHEMA_VALIDATOR: OnceLock<jsonschema::Validator> = OnceLock::new();
    SCHEMA_VALIDATOR.get_or_init(|| {
        jsonschema::validator_for(
            &serde_json::from_str::<Value>(SCHEMA).expect("embedded schema JSON"),
        )
        .expect("embedded source schema is valid")
    })
}

pub fn validate(doc: &Value) -> Result<(), Error> {
    let mut schema_errors = Vec::new();
    for error in schema().iter_errors(doc) {
        schema_diagnostics(&error, &mut schema_errors);
    }
    schema_errors.dedup();
    if !schema_errors.is_empty() {
        return Err(Error(schema_errors));
    }
    let nodes = doc["States"].as_object().unwrap();
    let modules = doc["Modules"].as_object().unwrap();
    let progress: BTreeSet<_> = doc["Progress"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tag| tag.as_str().unwrap())
        .collect();
    let mut errors = Vec::new();
    let mut problem = |path: String, message: String| errors.push(Diagnostic { path, message });
    let target = |name: &str, path: String, problem: &mut dyn FnMut(String, String)| {
        if !nodes.contains_key(name) {
            problem(path, format!("unknown destination {name:?}"));
        }
    };
    let text_limit = |text: &str, path: String, problem: &mut dyn FnMut(String, String)| {
        if text.len() > 128 {
            problem(path, "identity and label must fit 128 UTF-8 bytes".into());
        }
    };
    text_limit(
        doc["Workflow"]["Id"].as_str().unwrap(),
        "/Workflow/Id".into(),
        &mut problem,
    );
    check_retry(
        doc.pointer("/Defaults/Retry"),
        "/Defaults/Retry",
        &mut problem,
    );
    target(
        doc["StartAt"].as_str().unwrap(),
        "/StartAt".into(),
        &mut problem,
    );
    if let Some(receive) = doc.get("Receive") {
        if !progress.contains(receive["Input"].as_str().unwrap()) {
            problem(
                "/Receive/Input".into(),
                "Receive requires a declared Progress input".into(),
            );
        }
    }
    for (name, node) in nodes {
        let path = format!("/States/{}", pointer(name));
        if node["Type"] == "ScheduleWorkflow" {
            if !progress.contains(node["Input"].as_str().unwrap()) {
                problem(format!("{path}/Input"), "unknown Progress tag".into());
            }
            if doc.get("Coordination").is_none() {
                problem(
                    format!("{path}/Child"),
                    "ScheduleWorkflow requires Coordination.Reactor".into(),
                );
            }
            if nodes
                .get(node["Next"].as_str().unwrap())
                .map(|n| &n["Type"])
                != Some(&Value::String("AwaitEvent".into()))
            {
                problem(
                    format!("{path}/Next"),
                    "ScheduleWorkflow must lead directly to AwaitEvent".into(),
                );
            }
        }
        if ["Operation", "Handler", "Call", "Dispatch"]
            .iter()
            .any(|field| node.get(*field).is_some())
        {
            for field in ["Input", "Output"] {
                if !progress.contains(node[field].as_str().unwrap()) {
                    problem(format!("{path}/{field}"), "unknown Progress tag".into());
                }
            }
        }
        for (destination, property) in connections(node) {
            target(destination, format!("{path}/{property}"), &mut problem);
        }
        for (index, branch) in array(node.get("Branches")).enumerate() {
            target(
                branch["StartAt"].as_str().unwrap(),
                format!("{path}/Branches/{index}/StartAt"),
                &mut problem,
            );
        }
        text_limit(name, path.clone(), &mut problem);
        text_limit(
            node.get("Label").and_then(Value::as_str).unwrap_or(name),
            format!("{path}/Label"),
            &mut problem,
        );
        for key in ["Catch", "Routes"] {
            for (index, item) in array(node.get(key)).enumerate() {
                text_limit(
                    item.get("Label")
                        .and_then(Value::as_str)
                        .unwrap_or_else(|| item["Next"].as_str().unwrap()),
                    format!("{path}/{key}/{index}/Label"),
                    &mut problem,
                );
            }
        }
        check_retry(node.get("Retry"), &format!("{path}/Retry"), &mut problem);
    }
    references(doc, "", &mut |path, value, kind| {
        if matches!(kind, Reference::Progress) {
            if !progress.contains(value) {
                problem(path, "unknown Progress tag".into());
            }
        } else {
            let root = owner(value);
            if (root != "ops" || matches!(kind, Reference::Type)) && !modules.contains_key(root) {
                problem(path, format!("unknown module or binding {root}"));
            }
        }
    });
    let memory_owner = owner(doc["Types"]["Memory"].as_str().unwrap());
    let operations_owner = owner(doc["Types"]["Operations"].as_str().unwrap());
    for field in ["Data", "Error"] {
        if owner(doc["Types"][field].as_str().unwrap()) != memory_owner {
            problem(
                format!("/Types/{field}"),
                "stored data and errors must use the selected Memory module".into(),
            );
        }
    }
    if modules.get(memory_owner) == modules.get(operations_owner) {
        problem(
            "/Types/Memory".into(),
            "Memory must be separate from Operations".into(),
        );
    }
    let mut ports = BTreeSet::new();
    for (index, tag) in doc["Progress"].as_array().unwrap().iter().enumerate() {
        let tag = tag.as_str().unwrap();
        let path = format!("/Progress/{index}");
        let port = format!("{}{}", tag[..1].to_ascii_lowercase(), &tag[1..]);
        if !ports.insert(port) {
            problem(path.clone(), "generated port name is duplicated".into());
        }
        if tag == "TaktRequest" && nodes.values().any(|n| n.get("Call").is_some()) {
            problem(
                path,
                "TaktRequest is reserved for generated saved requests".into(),
            );
        }
    }
    for name in modules.keys() {
        if [
            "Flow",
            "Authoring",
            "Storage",
            "Retention",
            "Coordination",
            "ReactorCoordination",
            "TaktReactor",
            "Events",
            "Workflow",
            "Connections",
            "ops",
            "TaktReactorCalls",
            "TaktPrincipal",
            "TaktCalls",
            "TaktRuntime",
            "TaktCandidX",
            "TaktRechain",
            "GeneratedData",
            "Progress",
            "Ports",
            "Q",
            "InspectionRequest",
            "InspectionResponse",
            "InspectionEndpoint",
        ]
        .contains(&name.as_str())
        {
            problem(
                format!("/Modules/{}", pointer(name)),
                "reserved generated binding".into(),
            );
        }
    }
    let reachable = walk(doc["StartAt"].as_str().unwrap(), nodes, true);
    for name in nodes.keys() {
        if !reachable.contains(name.as_str()) {
            problem(
                format!("/States/{}", pointer(name)),
                "node is unreachable from StartAt".into(),
            );
        }
    }
    let mut scopes = Vec::new();
    let mut edge_count = nodes
        .values()
        .map(|n| connections(n).len() + array(n.get("Branches")).count())
        .sum::<usize>();
    for (name, node) in nodes {
        for (index, branch) in array(node.get("Branches")).enumerate() {
            let scope = walk(branch["StartAt"].as_str().unwrap(), nodes, true);
            let path = format!("/States/{}/Branches/{index}", pointer(name));
            if scope.contains(name.as_str()) || scope.contains(node["Next"].as_str().unwrap()) {
                problem(
                    path.clone(),
                    "a branch must terminate before returning to its parallel join".into(),
                );
            }
            if !scope.iter().any(|id| terminal(&nodes[*id])) {
                problem(path.clone(), "a branch needs a terminal state".into());
            }
            let control = walk(branch["StartAt"].as_str().unwrap(), nodes, false);
            if !control.iter().any(|id| terminal(&nodes[*id])) {
                problem(
                    path,
                    "a branch needs a terminal state on its own control path".into(),
                );
            }
            edge_count += control
                .iter()
                .filter(|id| {
                    matches!(
                        nodes[**id]["Type"].as_str().unwrap(),
                        "Remote" | "Local" | "ScheduleWorkflow" | "Parallel" | "Succeed" | "Fail"
                    )
                })
                .count();
            scopes.push((name, index, scope));
        }
    }
    for (parent, index, scope) in &scopes {
        for (other_parent, other_index, other_scope) in &scopes {
            if parent == other_parent && index != other_index && !scope.is_disjoint(other_scope) {
                problem(
                    format!("/States/{}/Branches/{index}", pointer(parent)),
                    "sibling branches cannot share states".into(),
                );
            }
        }
        for (name, node) in nodes {
            if scope.contains(name.as_str()) {
                continue;
            }
            for (destination, property) in connections(node) {
                if scope.contains(destination) {
                    problem(
                        format!("/States/{}/{property}", pointer(name)),
                        format!("connection enters the isolated branch of {parent}"),
                    );
                }
            }
            // The parent enters its own branches here. Nested parents are
            // already inside the scope, and sibling overlap is checked above.
            if name != *parent {
                for (branch_index, branch) in array(node.get("Branches")).enumerate() {
                    if scope.contains(branch["StartAt"].as_str().unwrap()) {
                        problem(
                            format!("/States/{}/Branches/{branch_index}/StartAt", pointer(name)),
                            format!("branch start enters the isolated branch of {parent}"),
                        );
                    }
                }
            }
        }
    }
    if edge_count > 512 {
        problem(
            "/States".into(),
            "exported graph exceeds 512 connections".into(),
        );
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(Error(errors))
    }
}

pub(crate) fn array(value: Option<&Value>) -> impl Iterator<Item = &Value> {
    value.and_then(Value::as_array).into_iter().flatten()
}
pub(crate) fn connections(node: &Value) -> Vec<(&str, String)> {
    let mut result = Vec::new();
    if let Some(next) = node.get("Next").and_then(Value::as_str) {
        result.push((next, "Next".into()));
    }
    for key in ["Catch", "Routes"] {
        for (index, item) in array(node.get(key)).enumerate() {
            result.push((
                item["Next"].as_str().unwrap(),
                format!("{key}/{index}/Next"),
            ));
        }
    }
    result
}
fn terminal(node: &Value) -> bool {
    matches!(node["Type"].as_str(), Some("Succeed" | "Fail")) || node["End"] == true
}
pub(crate) fn walk<'a>(
    start: &'a str,
    nodes: &'a Map<String, Value>,
    branches: bool,
) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    let mut pending = vec![start];
    while let Some(name) = pending.pop() {
        let Some(node) = nodes.get(name) else {
            continue;
        };
        if !seen.insert(name) {
            continue;
        }
        pending.extend(connections(node).into_iter().map(|(to, _)| to));
        if branches {
            pending.extend(array(node.get("Branches")).map(|b| b["StartAt"].as_str().unwrap()));
        }
    }
    seen
}
fn check_retry(value: Option<&Value>, path: &str, problem: &mut dyn FnMut(String, String)) {
    for (index, rule) in array(value).enumerate() {
        if rule["Backoff"].is_object()
            && rule["Backoff"]["MaxDelayMillis"].as_u64()
                < rule["Backoff"]["IntervalMillis"].as_u64()
        {
            problem(
                format!("{path}/{index}/Backoff"),
                "maximum delay cannot be less than the initial delay".into(),
            );
        }
    }
}
fn owner(symbol: &str) -> &str {
    symbol.split('.').next().unwrap()
}
pub(crate) enum Reference {
    Progress,
    Type,
    Symbol,
}

/// Native Call.Method selects a typed endpoint on the declared interface.
pub(crate) fn native_method(call: &Value) -> Option<String> {
    Some(format!(
        "{}.{}",
        call["Interface"].as_str()?,
        call["Method"].as_str()?
    ))
}

/// The validator and proof inventory must recognize the same reference fields.
pub(crate) fn references(
    value: &Value,
    path: &str,
    visit: &mut dyn FnMut(String, &str, Reference),
) {
    if path == "/Modules" {
        return;
    }
    if let Some(values) = value.as_array() {
        for (index, item) in values.iter().enumerate() {
            references(item, &format!("{path}/{index}"), visit);
        }
        return;
    }
    let Some(values) = value.as_object() else {
        return;
    };
    for (key, item) in values {
        let here = format!("{path}/{}", pointer(key));
        if key == "Method"
            && let Some(method) = native_method(value)
        {
            visit(here, &method, Reference::Symbol);
            continue;
        }
        // A state named Input is itself an object, even if another state is
        // named Call. Only skip the checked progress tags inside a task.
        if item.is_string()
            && ["Operation", "Handler", "Call", "Dispatch"]
                .iter()
                .any(|field| values.contains_key(*field))
            && ["Input", "Output"].contains(&key.as_str())
        {
            continue;
        }
        if path != "/Progress" && item.is_string() && ["Input", "Result"].contains(&key.as_str()) {
            visit(here, item.as_str().unwrap(), Reference::Progress);
            continue;
        }
        if item.is_string()
            && [
                "Operation",
                "Handler",
                "Contract",
                "SafeUntil",
                "Interface",
                "Endpoint",
                "Caller",
                "SendError",
                "RequestType",
                "ReplyType",
                "WireType",
                "Request",
                "Reply",
                "ActionType",
                "Plan",
                "Submit",
                "Input",
                "Select",
                "When",
                "Map",
                "Delay",
                "Event",
                "Child",
                "Reactor",
                "Topic",
                "Result",
                "Merge",
                "Error",
                "Data",
                "Memory",
                "Operations",
                "Defaults",
                "Backoff",
                "Authorize",
                "Details",
                "StatusType",
                "Status",
                "AuthorizeArchive",
                "DataBytes",
                "ErrorBytes",
            ]
            .contains(&key.as_str())
        {
            let type_reference = path == "/Types"
                && ["Data", "Error", "Memory", "Operations"].contains(&key.as_str())
                || path == "/Inspection" && key == "StatusType"
                || path == "/Receive" && key == "WireType"
                || matches!(
                    key.as_str(),
                    "Interface" | "RequestType" | "ReplyType" | "ActionType"
                );
            visit(
                here,
                item.as_str().unwrap(),
                if type_reference {
                    Reference::Type
                } else {
                    Reference::Symbol
                },
            );
        } else {
            references(item, &here, visit);
        }
    }
}

fn schema_diagnostics(error: &jsonschema::ValidationError<'_>, out: &mut Vec<Diagnostic>) {
    use jsonschema::error::ValidationErrorKind as Kind;
    let path = error.instance_path().to_string();
    match error.kind() {
        Kind::OneOfNotValid { context } | Kind::AnyOf { context } => {
            // Pick the relevant discriminated alternative, not ten irrelevant
            // node-kind failures; retain ordinary source-property diagnostics.
            let branch = context
                .iter()
                .filter(|branch| {
                    !branch.iter().any(|e| {
                        e.instance_path().to_string() == format!("{path}/Type")
                            && matches!(e.kind(), Kind::Constant { .. })
                    })
                })
                .min_by_key(|branch| branch.len());
            if let Some(branch) = branch {
                for error in branch {
                    schema_diagnostics(error, out);
                }
                return;
            }
        }
        Kind::Required { property } => {
            out.push(Diagnostic {
                path: format!("{path}/{}", pointer(property.as_str().unwrap_or(""))),
                message: "required property is missing".into(),
            });
            return;
        }
        Kind::AdditionalProperties { unexpected } => {
            for property in unexpected {
                out.push(Diagnostic {
                    path: format!("{path}/{}", pointer(property)),
                    message: "unknown property".into(),
                });
            }
            return;
        }
        Kind::PropertyNames { error } => {
            schema_diagnostics(error, out);
            return;
        }
        _ => (),
    }
    let message = match error.kind() {
        Kind::OneOfNotValid { .. } | Kind::AnyOf { .. } => {
            "value does not match an allowed form".into()
        }
        Kind::OneOfMultipleValid { .. } => "choose exactly one allowed form".into(),
        Kind::Not { .. } => "properties cannot be combined in this form".into(),
        Kind::FalseSchema => "property is forbidden in this form".into(),
        _ => error.to_string(),
    };
    out.push(Diagnostic { path, message });
}
