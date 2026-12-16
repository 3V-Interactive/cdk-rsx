mod inspection;
mod proof;
use crate::{Diagnostic, Error, check, failure, pointer, validate::array};
pub use proof::{Proof, write_proof};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Target paths live outside the language-neutral graph. Values are Rust paths,
/// not source snippets: e.g. `M -> crate::purchase::data`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RustBindings {
    pub modules: BTreeMap<String, String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct OperationStages {
    input: String,
    output: String,
    kind: String,
}
#[derive(Clone, Debug)]
struct Method {
    declaration: String,
    path: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SourceLine {
    pub line: usize,
    pub path: String,
}
#[derive(Clone, Debug)]
pub struct Generated {
    pub code: String,
    pub source_map: Vec<SourceLine>,
}

pub fn generate(source: &str, bindings: &RustBindings) -> Result<Generated, Error> {
    let doc = check(source)?;
    Emitter::new(&doc, bindings)?.emit()
}

/// Resolve graph overrides in one place. A Rust policy supplies any unset fields
/// at run time, so those fields cannot be materialized as JSON defaults.
struct TaskSettings<'a> {
    timeout: Option<u64>,
    call: Option<u64>,
    exhausted: Option<&'a str>,
    rules: Option<&'a Value>,
}

fn task_settings<'a>(node: &'a Value, defaults: &'a Value) -> TaskSettings<'a> {
    let get = |field: &str| node.get(field).or_else(|| defaults.get(field));
    let literal = !defaults.is_string();
    TaskSettings {
        timeout: get("TimeoutMillis")
            .and_then(Value::as_u64)
            .or(literal.then_some(30_000)),
        call: get("CallTimeoutMillis")
            .and_then(Value::as_u64)
            .or(literal.then_some(10_000)),
        exhausted: get("OnExhausted")
            .and_then(Value::as_str)
            .or(literal.then_some("Fail")),
        rules: get("Retry"),
    }
}

fn backoff_limits(value: &Value) -> (u64, u64) {
    (
        value["Backoff"].as_u64().unwrap_or(2),
        value["MaxRetries"].as_u64().unwrap_or(3),
    )
}

struct Emitter<'a> {
    doc: &'a Value,
    bindings: &'a RustBindings,
    nodes: Vec<(&'a str, &'a Value)>,
    ids: BTreeMap<&'a str, usize>,
    methods: BTreeMap<String, Method>,
    lines: Vec<String>,
    map: Vec<SourceLine>,
    /// A successful branch terminal repacks into the declared Result carrier.
    returns: BTreeMap<&'a str, &'a str>,
    operations: BTreeMap<String, OperationStages>,
}
impl<'a> Emitter<'a> {
    fn new(doc: &'a Value, bindings: &'a RustBindings) -> Result<Self, Error> {
        let mut errors = Vec::new();
        for field in ["DataBytes", "ErrorBytes"] {
            if doc["Storage"][field]
                .as_str()
                .is_some_and(|symbol| symbol.starts_with("ops."))
            {
                errors.push(Diagnostic {
                    path: format!("/Storage/{field}"),
                    message: "Rust payload bounds must name pure module functions, independent of scoped Operations".into(),
                });
            }
        }
        for alias in doc["Modules"].as_object().unwrap().keys() {
            match bindings.modules.get(alias) {
                Some(path) if rust_path(path) => (),
                Some(_) => errors.push(Diagnostic {
                    path: format!("/Modules/{alias}"),
                    message: "Rust binding must be a module path, not a source expression".into(),
                }),
                None => errors.push(Diagnostic {
                    path: format!("/Modules/{alias}"),
                    message: "missing Rust target module binding".into(),
                }),
            }
        }
        for alias in bindings.modules.keys() {
            if doc["Modules"].get(alias).is_none() {
                errors.push(Diagnostic {
                    path: format!("/Modules/{alias}"),
                    message: "Rust binding does not name a declared module".into(),
                });
            }
        }
        if doc["Workflow"]["Version"].as_u64().unwrap() > u32::MAX as u64 {
            errors.push(Diagnostic {
                path: "/Workflow/Version".into(),
                message: "Rust definition version must fit u32".into(),
            });
        }
        let nodes: Vec<_> = doc["States"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(n, v)| (n.as_str(), v))
            .collect();
        let mut operations = BTreeMap::new();
        for (name, node) in &nodes {
            let path = format!("/States/{}", pointer(name));
            if node["Contract"]
                .as_str()
                .is_some_and(|contract| contract.starts_with("ops."))
            {
                errors.push(Diagnostic{path:format!("{path}/Contract"),message:"Rust participant contracts must be module constants so safety is checked during compilation".into()});
            }

            if let Some(operation) = node.get("Operation").and_then(Value::as_str) {
                if !["Remote", "Local", "Read", "Transform"]
                    .iter()
                    .any(|kind| node["Type"] == *kind)
                    || !operation.starts_with("ops.")
                    || operation[4..].contains('.')
                {
                    errors.push(Diagnostic {path:format!("{path}/Operation"),message:"prebuilt Rust adapters require a typed operation injected as ops.method".into()});
                } else {
                    let stages = OperationStages {
                        input: node["Input"].as_str().unwrap().to_owned(),
                        output: node["Output"].as_str().unwrap().to_owned(),
                        kind: node["Type"].as_str().unwrap().to_owned(),
                    };
                    if let Some(prior) = operations.insert(operation.to_owned(), stages.clone()) {
                        if prior != stages {
                            errors.push(Diagnostic {path:format!("{path}/Operation"),message:format!("{operation} is used with incompatible node kinds or Input/Output stages")});
                        }
                    }
                }
            }
        }
        let mut associated_names = BTreeMap::new();
        for operation in operations.keys() {
            let name = associated(operation.strip_prefix("ops.").unwrap());
            if let Some(prior) = associated_names.insert(name, operation) {
                errors.push(Diagnostic {path: "/Types/Operations".into(), message: format!("Rust associated adapter names collide for {prior} and {operation}; choose distinct operation method names")});
            }
        }
        for alias in doc["Modules"].as_object().unwrap().keys() {
            if ["Self", "self", "super", "crate"].contains(&alias.as_str()) {
                errors.push(Diagnostic {
                    path: format!("/Modules/{alias}"),
                    message: "this module alias is reserved by Rust".into(),
                });
            }
        }
        if !errors.is_empty() {
            return Err(Error(errors));
        }
        let ids = nodes
            .iter()
            .enumerate()
            .map(|(i, (n, _))| (*n, i))
            .collect();
        let mut returns = BTreeMap::new();
        for (_, node) in &nodes {
            for branch in array(node.get("Branches")) {
                let mut pending = vec![branch["StartAt"].as_str().unwrap()];
                let mut seen = std::collections::BTreeSet::new();
                while let Some(name) = pending.pop() {
                    if !seen.insert(name) {
                        continue;
                    }
                    let state = &doc["States"][name];
                    if state["Type"] == "Succeed" || state["End"] == true {
                        returns.insert(name, branch["Result"].as_str().unwrap());
                    }
                    pending.extend(
                        crate::validate::connections(state)
                            .into_iter()
                            .map(|(to, _)| to),
                    );
                }
            }
        }
        Ok(Self {
            doc,
            bindings,
            nodes,
            ids,
            methods: BTreeMap::new(),
            lines: Vec::new(),
            map: Vec::new(),
            returns,
            operations,
        })
    }
    fn add(&mut self, source: impl Into<String>, path: &str) {
        let source = source.into();
        for line in source.lines() {
            self.lines.push(line.into());
            self.map.push(SourceLine {
                line: self.lines.len(),
                path: path.into(),
            });
        }
    }
    fn ty(&self, tag: &str) -> String {
        let (owner, carrier) = self.doc["Types"]["Data"]
            .as_str()
            .unwrap()
            .rsplit_once('.')
            .unwrap();
        format!(
            "<Progress as {}::__takt_{carrier}::{}>::Payload",
            symbol(owner),
            ident(tag)
        )
    }
    fn input(&self, name: &str) -> &str {
        let node = &self.doc["States"][name];
        node["Input"].as_str().unwrap()
    }
    fn output(&self, name: &str) -> &str {
        let node = &self.doc["States"][name];
        node["Output"].as_str().unwrap()
    }
    fn operation(&self, name: &str) -> String {
        format!(
            "self.operations.{}()",
            ident(
                self.doc["States"][name]["Operation"]
                    .as_str()
                    .unwrap()
                    .strip_prefix("ops.")
                    .unwrap()
            )
        )
    }
    fn pack_input(&self, name: &str, value: &str) -> String {
        if self.doc["States"][name].get("Operation").is_some() {
            format!("({}.input().put)({value})", self.operation(name))
        } else {
            self.packed(self.input(name), value)
        }
    }
    fn unpack(&mut self, name: &str, path: &str) {
        if self.doc["States"][name].get("Operation").is_some() {
            let node = &self.doc["States"][name];
            if node["Type"] == "Remote" {
                let operation = associated(
                    node["Operation"]
                        .as_str()
                        .unwrap()
                        .strip_prefix("ops.")
                        .unwrap(),
                );
                let contract = symbol(node["Contract"].as_str().unwrap());
                self.add(format!("const {{ let actual=<Ops::{operation}<'_> as flow::RemoteOperation<Progress,Error>>::SAFETY; assert!(matches!((actual,{contract}.safety),(flow::Safety::ReadOnly,flow::Safety::ReadOnly)|(flow::Safety::Idempotent,flow::Safety::Idempotent)|(flow::Safety::Reconcile,flow::Safety::Reconcile)),\"operation and participant safety differ\"); }}"),path);
            }
            self.add(format!("let operation={}; let value=(operation.input().get)(input).expect(\"Takt operation carrier mismatch\");",self.operation(name)),path);
        } else {
            let tag = self.input(name).to_owned();
            self.destructure(&tag, path);
        }
    }
    fn next(&self, node: &Value) -> String {
        node.get("Next")
            .map(|n| format!("Some({})", self.ids[n.as_str().unwrap()]))
            .unwrap_or_else(|| "None".into())
    }
    fn call(
        &mut self,
        reference: &str,
        parameters: &[(&str, String)],
        output: &str,
        path: &str,
    ) -> Result<String, Error> {
        let names = parameters
            .iter()
            .map(|(n, _)| *n)
            .collect::<Vec<_>>()
            .join(", ");
        if let Some(method) = reference.strip_prefix("ops.") {
            if method.contains('.') {
                return Err(failure(
                    path,
                    "nested ops paths need an explicit typed Operations method in Rust",
                ));
            }
            let method = ident(method);
            let signature = format!(
                "fn {method}(&self{}{}) -> {output};",
                if parameters.is_empty() { "" } else { ", " },
                parameters
                    .iter()
                    .map(|(n, t)| format!("{n}: {t}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            self.method(method.clone(), signature, path);
            Ok(format!("self.operations.{method}({names})"))
        } else {
            Ok(format!("{}({names})", symbol(reference)))
        }
    }
    fn value(&mut self, reference: &str, ty: &str, path: &str) -> Result<String, Error> {
        if reference.starts_with("ops.") {
            self.call(reference, &[], ty, path)
        } else {
            Ok(symbol(reference))
        }
    }
    fn method(&mut self, name: String, declaration: String, path: &str) {
        // Different stage projections can resolve to the same concrete type.
        // Keep one declaration; rustc checks every typed call and result.
        self.methods.entry(name).or_insert_with(|| Method {
            declaration,
            path: path.into(),
        });
    }
    fn destructure(&mut self, tag: &str, path: &str) {
        if self.doc["Progress"].as_array().unwrap().len() == 1 {
            self.add(format!("let Progress::{}(value)=input;", ident(tag)), path);
        } else {
            self.add(format!("let Progress::{}(value) = input else {{ panic!(\"Takt carrier does not match installed node\") }};",ident(tag)),path);
        }
    }
    fn packed(&self, target: &str, value: &str) -> String {
        format!("Progress::{}({value})", ident(target))
    }
    fn emit(mut self) -> Result<Generated, Error> {
        self.add("// Generated from Takt format 1. Edit JSON, data and typed bindings; do not edit this file.","/");
        self.add("#[allow(unused_imports)] use cdk_rsx_takt::{self as flow, Definition as _, RemoteOperation as _, LocalOperation as _, ReadOperation as _, TransformOperation as _};","/");
        for (alias, path) in &self.bindings.modules {
            self.add(
                format!("#[allow(unused_imports)] use {path} as {};", ident(alias)),
                &format!("/Modules/{alias}"),
            );
        }
        // Resolve the declared name without instantiating scoped/generic
        // Operations or constraining the Workflow<Ops> implementation family.
        self.add(
            format!(
                "#[allow(unused_imports)] use {} as __TaktDeclaredOperations;",
                symbol(self.doc["Types"]["Operations"].as_str().unwrap())
            ),
            "/Types/Operations",
        );
        self.add("#[allow(unused_imports)] use flow::coordination::{ReactorBinding as _,Coordination as _};", "/Coordination");
        self.add(
            format!(
                "pub type Progress = {};",
                symbol(self.doc["Types"]["Data"].as_str().unwrap())
            ),
            "/Types/Data",
        );
        self.add(
            format!(
                "pub type Error = {};",
                symbol(self.doc["Types"]["Error"].as_str().unwrap())
            ),
            "/Types/Error",
        );
        self.add("pub type Engine = flow::Engine<Progress,Error>;", "/Types");
        self.add(
            format!(
                "#[allow(dead_code)] fn check_memory(value:{}) -> flow::memory::current::Workflow<Progress,Error> {{ value }}",
                symbol(self.doc["Types"]["Memory"].as_str().unwrap())
            ),
            "/Types/Memory",
        );
        self.add(format!("pub const WORKFLOW_ID: &str = {:?};\npub const DEFINITION_VERSION: u32 = {};\npub const START: u32 = {};",self.doc["Workflow"]["Id"].as_str().unwrap(),self.doc["Workflow"]["Version"],self.ids[self.doc["StartAt"].as_str().unwrap()]),"/Workflow");
        self.add("#[derive(Clone, Copy, Debug)] pub struct NodeDescriptor { pub id: u32, pub name: &'static str, pub label: &'static str, pub kind: &'static str }\npub const NODES: &[NodeDescriptor] = &[","/States");
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            self.add(
                format!(
                    "NodeDescriptor {{ id: {id}, name: {name:?}, label: {:?}, kind: {:?} }},",
                    node.get("Label").and_then(Value::as_str).unwrap_or(name),
                    node["Type"].as_str().unwrap()
                ),
                &format!("/States/{}", pointer(name)),
            );
        }
        self.add("];", "/States");
        for (name, node) in self.nodes.clone() {
            if let Some(contract) = node["Contract"].as_str() {
                self.add(
                    format!("const _:()={}.validate();", symbol(contract)),
                    &format!("/States/{}/Contract", pointer(name)),
                );
            }
        }
        self.add("// An exhaustive match proves that JSON and the version-owned enum agree.\n#[allow(dead_code)] fn check_carrier(value: &Progress) { match value {","/Types/Data");
        for (index, tag) in self.doc["Progress"].as_array().unwrap().iter().enumerate() {
            let tag = tag.as_str().unwrap();
            self.add(
                format!(
                    "Progress::{}(payload) => {{ let _: &{} = payload; }},",
                    ident(tag),
                    self.ty(tag)
                ),
                &format!("/Progress/{index}"),
            );
        }
        self.add("} }", "/Types/Data");
        self.add(
            "#[allow(non_snake_case)] pub mod ports { use super::*;",
            "/Progress",
        );
        for (index, tag) in self.doc["Progress"].as_array().unwrap().iter().enumerate() {
            let tag = tag.as_str().unwrap();
            let method = ident(&format!("{}{}", tag[..1].to_ascii_lowercase(), &tag[1..]));
            let variant = ident(tag);
            let ty = self.ty(tag);
            let get = if self.doc["Progress"].as_array().unwrap().len() == 1 {
                format!("{{let Progress::{variant}(payload)=value;Some(payload)}}")
            } else {
                format!("if let Progress::{variant}(payload)=value{{Some(payload)}}else{{None}}")
            };
            self.add(format!("pub fn {method}()->flow::Port<Progress,{ty}> {{ flow::Port {{put:Progress::{variant},get:|value|{get}}} }}"),&format!("/Progress/{index}"));
        }
        self.add("}", "/Progress");
        self.node_references();
        for (operation, ports) in self.operations.clone() {
            let method = ident(&operation[4..]);
            let associated = associated(&operation[4..]);
            let kind = &ports.kind;
            let operation_trait = if kind == "Remote" || kind == "Local" {
                format!(
                    "flow::{kind}Operation<Progress,Error,Input={},Output={}>",
                    self.ty(&ports.input),
                    self.ty(&ports.output)
                )
            } else {
                format!(
                    "flow::{kind}Operation<Progress,Input={},Output={}>",
                    self.ty(&ports.input),
                    self.ty(&ports.output)
                )
            };
            let path = self
                .nodes
                .iter()
                .find_map(|(name, node)| {
                    (node["Operation"] == operation)
                        .then(|| format!("/States/{}/Operation", pointer(name)))
                })
                .unwrap();
            self.method(method.clone(),format!("type {associated}<'a>: {operation_trait} where Self:'a;\nfn {method}(&self)->Self::{associated}<'_>;"), &path);
        }
        self.add(concat!(
            "pub struct Workflow<Ops> { pub operations: Ops }\n",
            "impl<Ops> Workflow<Ops> { pub fn new(operations: Ops) -> Self { Self { operations } } }\n",
            "#[allow(unused_variables)] impl<Ops: Bindings> flow::Definition for Workflow<Ops> {\n",
            "type Data = Progress; type Error = Error; ",
            "const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = Ops::LOCAL_UPGRADE_SOURCE;\n",
            "const ID: &'static str = WORKFLOW_ID; const VERSION: u32 = DEFINITION_VERSION; const START: u32 = START;",
        ), "/Types/Operations");
        let signature = definition_signature(self.doc, self.bindings);
        self.add(
            format!("const SIGNATURE:Option<[u8;32]>=Some({signature:?});"),
            "/Workflow",
        );
        self.add(
            "fn kind(&self, node:u32)->flow::NodeKind { match node {",
            "/States",
        );
        for (id, (_, node)) in self.nodes.clone().into_iter().enumerate() {
            if node["Type"] == "Remote" {
                self.add(format!("{id} => flow::NodeKind::Remote,"), "/States");
            }
            if node["Type"] == "Local" || node["Type"] == "ScheduleWorkflow" {
                self.add(format!("{id} => flow::NodeKind::Local,"), "/States");
            }
            if node["Type"] == "AwaitEvent" {
                self.add(format!("{id} => flow::NodeKind::Await,"), "/States");
            }
        }
        self.add("_ => flow::NodeKind::Control } }", "/States");
        self.add("fn step(&self, node:u32, input:&Progress, context:&flow::Context)->flow::Step<Progress,Error> { match node {", "/States");
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            self.step(id, name, node)?;
        }
        self.add(
            "_ => panic!(\"invalid installed Takt node\") } }",
            "/States",
        );
        self.policies()?;
        self.coordination_links()?;
        self.estimators()?;
        self.catch()?;
        self.retry()?;
        self.replies()?;
        self.handlers()?;
        self.send_errors()?;
        self.events()?;
        self.joins()?;
        self.add("}", "/States");
        self.inspection_profile()?;
        self.receive()?;
        self.declared_references()?;
        self.add(concat!(
            "/// Implement on the application's scoped Operations value. Every edge is statically typed.\n",
            "#[allow(non_snake_case)] pub trait Bindings { ",
            "const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = None;",
        ), "/Types/Operations");
        for method in self.methods.values().cloned().collect::<Vec<_>>() {
            self.add(method.declaration, &method.path);
        }
        self.add("}", "/Types/Operations");
        if self.methods.is_empty() {
            self.add("impl Bindings for () {}", "/Types/Operations");
        }
        let max_data = self.doc["Storage"]["MaxDataBytes"]
            .as_u64()
            .unwrap_or(16384);
        let max_error = self.doc["Storage"]["MaxErrorBytes"]
            .as_u64()
            .unwrap_or(1024);
        if max_data > u32::MAX as u64 || max_error > u32::MAX as u64 {
            return Err(failure("/Storage", "Rust payload bounds must fit u32"));
        }
        let tracing = match self.doc.get("Tracing").and_then(Value::as_bool) {
            Some(true) => " settings.trace_events = settings.trace_events.max(128);",
            Some(false) => " settings.trace_events = 0;",
            None => "",
        };
        self.add(
            format!(
                "pub fn settings(mut settings: flow::Settings) -> flow::Settings {{ settings.max_data_bytes = {max_data}; settings.max_error_bytes = {max_error};{tracing} settings }}"
            ),
            "/Storage",
        );
        self.participant_records(signature);
        Ok(Generated {
            code: self.lines.join("\n") + "\n",
            source_map: self.map,
        })
    }

    // Keep proof metadata in a private custom section only. The canonical
    // builder enables used(compiler), so the linker can drop the data segment.
    // The section may concatenate records from multiple generated modules.
    fn participant_records(&mut self, signature: [u8; 32]) {
        if !self.nodes.iter().any(|(_, node)| node["Type"] == "Remote") {
            return;
        }
        self.add(
            format!(
                r#"#[cfg(any(test, target_family="wasm"))]
#[allow(dead_code)]
const fn __takt_participant<const N:usize>(node:u32, contract:flow::ParticipantContract)->[u8;N] {{
    let mut record = [0;N];
    let (signature, tail) = record.split_at_mut(32);
    signature.copy_from_slice(&{signature:?});
    let (index, tail) = tail.split_at_mut(4);
    index.copy_from_slice(&node.to_le_bytes());
    let (tags, tail) = tail.split_at_mut(2);
    tags[0] = match contract.safety {{ flow::Safety::ReadOnly=>0, flow::Safety::Idempotent=>1, flow::Safety::Reconcile=>2 }};
    tags[1] = match contract.evidence {{ flow::Evidence::ReadOnly=>0, flow::Evidence::Receipt=>1, flow::Evidence::Reconcile=>2 }};
    let (size, id) = tail.split_at_mut(4);
    assert!(contract.id.len() <= u32::MAX as usize);
    size.copy_from_slice(&(contract.id.len() as u32).to_le_bytes());
    id.copy_from_slice(contract.id.as_bytes());
    record
}}"#
            ),
            "/Workflow",
        );
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            if node["Type"] == "Remote" {
                let contract = symbol(node["Contract"].as_str().unwrap());
                self.add(
                    format!(
                        r#"#[cfg(any(test, target_family="wasm"))]
#[cfg_attr(target_family="wasm", used(compiler), unsafe(link_section="icp:private cdk-rsx-takt-participants-v1"))]
#[allow(dead_code)]
static __TAKT_PARTICIPANT_{id}:[u8;42+{contract}.id.len()]=__takt_participant({id},{contract});"#
                    ),
                    &format!("/States/{}/Contract", pointer(name)),
                );
            }
        }
    }

    fn node_references(&mut self) {
        self.add("/// Typed migration references from this exact compiled graph.\n#[allow(non_snake_case)] pub mod nodes { use super::*;", "/States");
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            let input = self.input(name);
            let input_ty = self.ty(input);
            let port = ident(&format!(
                "{}{}",
                input[..1].to_ascii_lowercase(),
                &input[1..]
            ));
            let shape = match node["Type"].as_str().unwrap() {
                "Local" | "ScheduleWorkflow" => "flow::migration::Shape::Local".to_owned(),
                "Remote" => "flow::migration::Shape::Remote".to_owned(),
                "AwaitEvent" => "flow::migration::Shape::Await".to_owned(),
                "Wait" => format!("flow::migration::Shape::Wait{{next:{}}}", self.next(node)),
                "Parallel" => {
                    let branches = array(node.get("Branches"))
                        .map(|branch| self.ids[branch["StartAt"].as_str().unwrap()].to_string())
                        .collect::<Vec<_>>()
                        .join(",");
                    let scopes = array(node.get("Branches"))
                        .map(|branch| {
                            let mut ids = crate::validate::walk(
                                branch["StartAt"].as_str().unwrap(),
                                self.doc["States"].as_object().unwrap(),
                                true,
                            )
                            .into_iter()
                            .map(|name| self.ids[name])
                            .collect::<Vec<_>>();
                            ids.sort_unstable();
                            format!(
                                "&[{}]",
                                ids.into_iter()
                                    .map(|id| id.to_string())
                                    .collect::<Vec<_>>()
                                    .join(",")
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(",");
                    format!(
                        "flow::migration::Shape::Parallel{{branches:&[{branches}],scopes:&[{scopes}],next:{}}}",
                        self.next(node)
                    )
                }
                _ => "flow::migration::Shape::Plain".to_owned(),
            };
            let results = if node["Type"] == "Parallel" {
                let projections = array(node.get("Branches"))
                    .map(|branch| {
                        let result = branch["Result"].as_str().unwrap();
                        let port = ident(&format!(
                            "{}{}",
                            result[..1].to_ascii_lowercase(),
                            &result[1..]
                        ));
                        format!("|value|(ports::{port}().get)(value).is_some()")
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                format!(".with_parallel_results(&[{projections}])")
            } else {
                String::new()
            };
            self.add(format!("pub fn {}<Ops:Bindings>()->flow::migration::Node<Workflow<Ops>,{input_ty}> {{ unsafe {{ flow::migration::Node::from_compiled({id},ports::{port}(),{shape}){results} }} }}", node_ident(name, id)), &format!("/States/{}", pointer(name)));
        }
        self.add("}", "/States");
    }

    fn step(&mut self, id: usize, name: &str, node: &Value) -> Result<(), Error> {
        let path = format!("/States/{}", pointer(name));
        let tag = self.input(name).to_owned();
        let input_ty = self.ty(&tag);
        self.add(format!("{id} => {{"), &path);
        self.unpack(name, &format!("{path}/Input"));
        match node["Type"].as_str().unwrap() {
            "Transform" | "Read" | "Local" => {
                let output = self.output(name).to_owned();
                let out_ty = self.ty(&output);
                let ret_ty = if node["Type"] == "Local" {
                    format!("flow::Known<{out_ty}, Error>")
                } else {
                    out_ty.clone()
                };
                let mut params = Vec::new();
                if node["Type"] == "Local" {
                    params.push(("context", "&flow::Context".into()));
                }
                params.push(("value", format!("&{input_ty}")));
                let call = if node.get("Operation").is_some() {
                    if node["Type"] == "Local" {
                        "operation.run(context,value)".into()
                    } else {
                        "operation.run(value)".into()
                    }
                } else if let Some(dispatch) = node.get("Dispatch") {
                    self.dispatch(id, dispatch, &input_ty, &out_ty, &path)?
                } else {
                    self.call(
                        node["Handler"].as_str().unwrap(),
                        &params,
                        &ret_ty,
                        &format!("{path}/Handler"),
                    )?
                };
                let target = if let Some(next) = node.get("Next") {
                    self.input(next.as_str().unwrap())
                } else {
                    self.returns.get(name).copied().unwrap_or(&output)
                };
                let dest_ty = self.ty(target);
                let packed = node
                    .get("Next")
                    .and_then(Value::as_str)
                    .map(|name| self.pack_input(name, "output"))
                    .unwrap_or_else(|| self.packed(target, "output"));
                self.add(
                    format!("let output: {ret_ty} = {call};"),
                    &format!("{path}/Handler"),
                );
                if node["Type"] == "Local" {
                    self.add(format!("flow::Step::Local {{ reply: match output {{ flow::Known::Ok(output) => {{ let output: {dest_ty} = output; flow::Known::Ok({packed}) }}, flow::Known::Err(error) => flow::Known::Err(error) }}, next: {} }}",self.next(node)),&format!("{path}/Next"));
                } else {
                    self.add(format!("let output: {dest_ty} = output; flow::Step::Next {{ node: {}, data: {packed} }}",self.ids[node["Next"].as_str().unwrap()]),&format!("{path}/Next"));
                }
            }
            "Remote" if node.get("Handler").is_some() => {
                self.add(
                    format!("flow::Step::Handler{{next:{}}}", self.next(node)),
                    &path,
                );
            }
            "Remote" => {
                let next = node.get("Next").and_then(Value::as_str);
                let target = next.map(|n| self.input(n)).unwrap_or_else(|| {
                    self.returns
                        .get(name)
                        .copied()
                        .unwrap_or_else(|| self.output(name))
                });
                let ty = self.ty(target);
                let packed = next
                    .map(|n| self.pack_input(n, "output"))
                    .unwrap_or_else(|| self.packed(target, "output"));
                let (prepare, source) = if node.get("Call").is_some() {
                    (
                        self.prepare_call(name, node, &path)?,
                        format!("{path}/Call"),
                    )
                } else {
                    (
                        "operation.prepare(context,value)".into(),
                        format!("{path}/Operation"),
                    )
                };
                self.add(format!("match {prepare} {{ flow::RemotePreparation::Request(request)=>flow::Step::Remote {{request,next:{}}}, flow::RemotePreparation::Reply(reply)=>flow::Step::RemoteReply {{reply:flow::map_reply(reply,|output|{{let output:{ty}=output; {packed}}}),next:{}}} }}",self.next(node),self.next(node)),&source);
            }
            "ScheduleWorkflow" => {
                let child = self.value(
                    node["Child"].as_str().unwrap(),
                    &format!("flow::coordination::Child<'_,{input_ty},Error>"),
                    &format!("{path}/Child"),
                )?;
                let coordinator = self.reactor(
                    self.doc["Coordination"]["Reactor"].as_str().unwrap(),
                    "/Coordination/Reactor",
                )?;
                let next = node["Next"].as_str().unwrap();
                let await_node = &self.doc["States"][next];
                let event_output = self.ty(self.input(await_node["Next"].as_str().unwrap()));
                let event = self.value(
                    await_node["Event"].as_str().unwrap(),
                    &format!("flow::Event<{input_ty},{event_output}>"),
                    &format!("/States/{next}/Event"),
                )?;
                let target = self.ty(self.input(next));
                let packed = self.pack_input(next, "output");
                self.add(format!("let child={child};let event:flow::Event<{input_ty},{event_output}>={event};let reply={coordinator}.schedule(context,&child,value,(event.source)(value)).expect(\"child scheduling storage failure\");flow::Step::Local{{reply:match reply{{flow::Known::Ok(output)=>{{let output:{target}=output;flow::Known::Ok({packed})}},flow::Known::Err(error)=>flow::Known::Err(error)}},next:{}}}",self.next(node)),&path);
            }
            "Succeed" => {
                let target = self.returns.get(name).copied().unwrap_or(&tag);
                self.add(
                    format!(
                        "let output: {} = value.clone(); flow::Step::Succeed({})",
                        self.ty(target),
                        self.packed(target, "output")
                    ),
                    &path,
                );
            }
            "Fail" => {
                let call = self.call(
                    node["Error"].as_str().unwrap(),
                    &[("value", format!("&{input_ty}"))],
                    "Error",
                    &format!("{path}/Error"),
                )?;
                self.add(format!("flow::Step::Fail({call})"), &path);
            }
            "Choice" => {
                for (index, route) in array(node.get("Routes")).enumerate() {
                    let target = self.input(route["Next"].as_str().unwrap()).to_owned();
                    let ty = self.ty(&target);
                    let packed = self.pack_input(route["Next"].as_str().unwrap(), "output");
                    let call = self.call(
                        route["Select"].as_str().unwrap(),
                        &[("value", format!("&{input_ty}"))],
                        &format!("Option<{ty}>"),
                        &format!("{path}/Routes/{index}/Select"),
                    )?;
                    self.add(format!("if let Some(output) = {call} {{ let output: {ty} = output; return flow::Step::Next {{ node: {}, data: {packed} }}; }}",self.ids[route["Next"].as_str().unwrap()]),&format!("{path}/Routes/{index}"));
                }
                self.add("panic!(\"no matching declared Takt choice route\")", &path);
            }
            "Wait" => {
                let target = self.input(node["Next"].as_str().unwrap()).to_owned();
                let ty = self.ty(&target);
                let packed = self.pack_input(node["Next"].as_str().unwrap(), "output");
                let call = self.call(
                    node["Delay"].as_str().unwrap(),
                    &[("value", format!("&{input_ty}"))],
                    "flow::Delay",
                    &format!("{path}/Delay"),
                )?;
                self.add(format!("let until = match {call} {{ flow::Delay::Millis(delay) => context.now.saturating_add(delay.saturating_mul(1_000_000)), flow::Delay::Until(at) => at }}; let output: {ty} = value.clone(); flow::Step::Wait {{ until, next: {}, data: {packed} }}",self.next(node)),&path);
            }
            "AwaitEvent" => {
                let target = self.input(node["Next"].as_str().unwrap()).to_owned();
                let ty = self.ty(&target);
                let event = self.value(
                    node["Event"].as_str().unwrap(),
                    &format!("flow::Event<{input_ty}, {ty}>"),
                    &format!("{path}/Event"),
                )?;
                self.add(format!("let event: flow::Event<{input_ty}, {ty}> = {event}; flow::Step::Await {{ producer:(event.source)(value), next:{} }}",self.next(node)),&path);
            }
            "Parallel" => {
                self.add("let mut branches = Vec::new();", &path);
                for (index, branch) in array(node.get("Branches")).enumerate() {
                    let start = branch["StartAt"].as_str().unwrap();
                    let target = self.input(start);
                    let ty = self.ty(target);
                    let packed = self.pack_input(start, "output");
                    self.add(
                        format!(
                            "let output: {ty} = value.clone(); branches.push(({}, {packed}));",
                            self.ids[start]
                        ),
                        &format!("{path}/Branches/{index}/StartAt"),
                    );
                }
                self.add(
                    format!(
                        "flow::Step::Parallel {{ branches, next: {} }}",
                        self.next(node)
                    ),
                    &path,
                );
            }
            _ => unreachable!("executable coverage gate"),
        }
        self.add("},", &path);
        Ok(())
    }
    fn dispatch(
        &mut self,
        id: usize,
        dispatch: &Value,
        input: &str,
        output: &str,
        path: &str,
    ) -> Result<String, Error> {
        let action = symbol(dispatch["ActionType"].as_str().unwrap());
        let plan = self.call(
            dispatch["Plan"].as_str().unwrap(),
            &[
                ("context", "&flow::Context".into()),
                ("value", format!("&{input}")),
            ],
            &format!("flow::DispatchPlan<{action},{output},Error>"),
            &format!("{path}/Dispatch/Plan"),
        )?;
        // The error is an associated type, allowing each reducer's typed error
        // without naming its implementation or erasing it to a string.
        let error = format!("DispatchError{id}");
        self.method(
            format!("__dispatch_error_{id}"),
            format!("type {error};"),
            &format!("{path}/Dispatch/Submit"),
        );
        let submit = self.call(
            dispatch["Submit"].as_str().unwrap(),
            &[("action", action.clone())],
            &format!("flow::Result<Result<u64,Self::{error}>>"),
            &format!("{path}/Dispatch/Submit"),
        )?;
        let map = self.call(
            dispatch["Error"].as_str().unwrap(),
            &[("error", format!("Self::{error}"))],
            "Error",
            &format!("{path}/Dispatch/Error"),
        )?;
        Ok(format!(
            "{{let plan:flow::DispatchPlan<{action},{output},Error>={plan};match plan {{ flow::DispatchPlan::Done(output)=>flow::Known::Ok(output),flow::DispatchPlan::Reject(error)=>flow::Known::Err(error),flow::DispatchPlan::Dispatch{{action,on_success}}=>match {submit}.expect(\"Rechain dispatch storage failure\") {{Ok(block)=>flow::Known::Ok(on_success(block)),Err(error)=>flow::Known::Err({map})}} }} }}"
        ))
    }
    fn prepare_call(&mut self, name: &str, node: &Value, path: &str) -> Result<String, Error> {
        let call = &node["Call"];
        let input = self.ty(self.input(name));
        let output = self.ty(self.output(name));
        let request = symbol(call["RequestType"].as_str().unwrap());
        let reply = symbol(call["ReplyType"].as_str().unwrap());
        let plan = self.call(
            call["Request"].as_str().unwrap(),
            &[("value", format!("&{input}"))],
            &format!("flow::RemotePlan<{request},{output},Error>"),
            &format!("{path}/Call/Request"),
        )?;
        let expires = if let Some(deadline) = node["SafeUntil"].as_str() {
            self.call(
                deadline,
                &[("value", format!("&{input}"))],
                "Option<u64>",
                &format!("{path}/SafeUntil"),
            )?
        } else {
            "None".into()
        };
        let body = if let Some(reactor) = call["Reactor"].as_str() {
            let reactor = self.reactor(reactor, &format!("{path}/Call/Reactor"))?;
            let endpoint = self.value(
                call["Endpoint"].as_str().unwrap(),
                &format!("cdk_rsx_reactor::typed::Endpoint<{request},{reply}>"),
                &format!("{path}/Call/Endpoint"),
            )?;
            let caller = self.call(
                call["Caller"].as_str().unwrap(),
                &[("value", format!("&{input}"))],
                "flow::Principal",
                &format!("{path}/Call/Caller"),
            )?;
            let priority = call["Priority"].as_str().unwrap_or("Interactive");
            format!(
                "let reactor:flow::ReactorContext={reactor}.context();let endpoint:cdk_rsx_reactor::typed::Endpoint<{request},{reply}>={endpoint}; flow::Request{{canister,caller:{caller},route:endpoint.route.into(),reader_version:reactor.reader_version,args:flow::encode_message(&args).expect(\"typed request encoding\").into(),expires_at:{expires},transport:flow::Transport::Reactor,priority:flow::Priority::{priority}}}"
            )
        } else {
            let interface = symbol(call["Interface"].as_str().unwrap());
            let method = ident(call["Method"].as_str().unwrap());
            let kind = call["MethodKind"].as_str().unwrap_or("Update");
            // `Interface::method` is a typed endpoint constant. Both request and
            // response invariant types and method kind are compile-time checks.
            format!(
                "const {{ assert!(matches!({interface}::{method}.kind,flow::MethodKind::{kind}),\"native method kind differs from workflow\"); }} let endpoint:flow::Endpoint<{request},{reply}>={interface}::{method};flow::Request{{canister,caller:flow::Principal::anonymous(),route:endpoint.method.into(),reader_version:0,args:flow::encode_message(&args).expect(\"typed request encoding\").into(),expires_at:{expires},transport:flow::Transport::Native{kind},priority:flow::Priority::Interactive}}"
            )
        };
        Ok(format!(
            "{{let plan:flow::RemotePlan<{request},{output},Error>={plan};match plan {{flow::RemotePlan::Reply(reply)=>flow::RemotePreparation::Reply(reply),flow::RemotePlan::Call{{canister,args}}=>flow::RemotePreparation::Request({{{body}}})}}}}"
        ))
    }
    fn send_errors(&mut self) -> Result<(), Error> {
        if !self
            .nodes
            .iter()
            .any(|(_, n)| n["Call"].get("SendError").is_some())
        {
            return Ok(());
        }
        self.add("fn send_error(&self,node:u32,error:cdk_rsx_reactor::wire::SendError)->Option<Error>{match node{","/States");
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            if let Some(reference) = node["Call"]["SendError"].as_str() {
                let path = format!("/States/{}/Call/SendError", pointer(name));
                let call = self.call(
                    reference,
                    &[("error", "cdk_rsx_reactor::wire::SendError".into())],
                    "Error",
                    &path,
                )?;
                self.add(format!("{id}=>Some({call}),"), &path);
            }
        }
        self.add("_=>None}}", "/States");
        Ok(())
    }

    fn reactor(&mut self, reference: &str, path: &str) -> Result<String, Error> {
        if let Some(method) = reference.strip_prefix("ops.") {
            let name = associated(method).replace("Operation", "Reactor");
            let bound = if self.doc["Coordination"]["Reactor"] == reference {
                "Coordination"
            } else {
                "ReactorBinding"
            };
            let method = ident(method);
            self.method(method.clone(),format!("type {name}<'a>:flow::coordination::{bound} where Self:'a;\nfn {method}(&self)->Self::{name}<'_>;"),path);
            Ok(format!("self.operations.{method}()"))
        } else {
            Ok(symbol(reference))
        }
    }
    fn receive(&mut self) -> Result<(), Error> {
        let Some(receive) = self.doc.get("Receive") else {
            return Ok(());
        };
        let tag = receive["Input"].as_str().unwrap();
        let input = self.ty(tag);
        let wire = receive["WireType"]
            .as_str()
            .map(symbol)
            .unwrap_or_else(|| input.clone());
        self.add(format!("pub mod client {{ pub type Input={wire}; pub const CLIENT:super::flow::coordination::Client<Input>=super::flow::coordination::Client::new(super::WORKFLOW_ID,super::DEFINITION_VERSION); }}"),"/Receive");
        // The client module uses the same aliases, but never instantiates Ops or
        // touches engine state. Rust resolves mutually referring modules.
        let last = self.lines.last_mut().unwrap();
        *last = last.replace("pub mod client { ", "pub mod client { use super::*; ");
        self.add("impl<Ops:Bindings> Workflow<Ops>{", "/Receive");
        let authorize = self.call(
            receive["Authorize"].as_str().unwrap(),
            &[
                ("context", "&cdk_rsx_reactor::Context".into()),
                ("value", format!("&{wire}")),
            ],
            "bool",
            "/Receive/Authorize",
        )?;
        let topic = self.call(
            receive["Topic"].as_str().unwrap(),
            &[("value", format!("&{wire}"))],
            "flow::coordination::Topic",
            "/Receive/Topic",
        )?;
        let mapped = if let Some(reference) = receive["Map"].as_str() {
            self.call(
                reference,
                &[("value", wire.clone())],
                &input,
                "/Receive/Map",
            )?
        } else {
            "value".into()
        };
        let start = self.doc["StartAt"].as_str().unwrap();
        let start_ty = self.ty(self.input(start));
        let packed = self.pack_input(start, "output");
        self.add(format!("pub fn receive(&self,reactor:&cdk_rsx_reactor::ReactorView<'_,cdk_rsx_store::Scope<'_>>,context:cdk_rsx_reactor::Context,bytes:&[u8],send:impl FnOnce(Progress)->flow::Outcome<u64>)->flow::Result<cdk_rsx_reactor::Decision<Vec<u8>>>{{flow::coordination::Receiver::<{wire}>::new(WORKFLOW_ID,DEFINITION_VERSION).dispatch(reactor,context,bytes,|context,value|{authorize},|value|{topic},|value|{{let output:{input}={mapped};let output:{start_ty}=output;send({packed})}})}}\n}}"),"/Receive");
        Ok(())
    }
    fn coordination_links(&mut self) -> Result<(), Error> {
        self.add("fn next_event(&self,node:u32)->bool{", "/States");
        let schedules = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, (_, n))| n["Type"] == "ScheduleWorkflow")
            .map(|(id, _)| id.to_string())
            .collect::<Vec<_>>();
        self.add(
            if schedules.is_empty() {
                "let _=node;false}".into()
            } else {
                format!("matches!(node,{})}}", schedules.join("|"))
            },
            "/States",
        );
        Ok(())
    }

    fn estimators(&mut self) -> Result<(), Error> {
        for (field, constant, ty) in [
            ("DataBytes", "DATA_BYTES", "Progress"),
            ("ErrorBytes", "ERROR_BYTES", "Error"),
        ] {
            if let Some(reference) = self.doc["Storage"][field].as_str() {
                self.add(
                    format!(
                        "const {constant}:Option<fn(&{ty})->usize>=Some({});",
                        symbol(reference)
                    ),
                    &format!("/Storage/{field}"),
                );
            }
        }
        Ok(())
    }
    /// Defaults can be overridden everywhere, and Coordination may have no
    /// scheduling node yet. Their declared names/signatures still belong to
    /// the compiled contract. This private, uncalled body has no runtime path.
    fn declared_references(&mut self) -> Result<(), Error> {
        if self.doc.get("Defaults").is_none() && self.doc.get("Coordination").is_none() {
            return Ok(());
        }
        self.add("impl<Ops:Bindings> Workflow<Ops>{ #[allow(dead_code,unused_variables)] fn __takt_check_declared_references(&self,error:&Error){", "/Defaults");
        if let Some(reference) = self.doc["Defaults"].as_str() {
            let value = self.value(reference, "flow::Policy<Error>", "/Defaults")?;
            self.add(format!("let _:flow::Policy<Error>={value};"), "/Defaults");
        }
        for (index, rule) in array(self.doc["Defaults"].get("Retry")).enumerate() {
            let path = format!("/Defaults/Retry/{index}");
            let when = self.call(
                rule["When"].as_str().unwrap(),
                &[("error", "&Error".into())],
                "bool",
                &format!("{path}/When"),
            )?;
            self.add(format!("let _:bool={when};"), &format!("{path}/When"));
            let backoff = self.backoff(&rule["Backoff"], &format!("{path}/Backoff"))?;
            self.add(
                format!("let _:flow::Backoff={backoff};"),
                &format!("{path}/Backoff"),
            );
        }
        if let Some(reference) = self.doc["Coordination"]["Reactor"].as_str() {
            let reactor = self.reactor(reference, "/Coordination/Reactor")?;
            self.add(format!("fn coordination<T:flow::coordination::Coordination>(_:&T){{}} coordination(&{reactor});"), "/Coordination/Reactor");
        }
        self.add("}}", "/Defaults");
        Ok(())
    }
    fn backoff(&mut self, value: &Value, path: &str) -> Result<String, Error> {
        if let Some(reference) = value.as_str() {
            return self.value(reference, "flow::Backoff", path);
        }
        let (multiplier, retries) = backoff_limits(value);
        if multiplier > u32::MAX as u64 || retries > u32::MAX as u64 {
            return Err(failure(
                path,
                "Rust retry multiplier and count must fit u32",
            ));
        }
        Ok(format!(
            "flow::Backoff {{ interval_millis:{},multiplier:{multiplier},max_delay_millis:{},max_retries:{retries} }}",
            value["IntervalMillis"], value["MaxDelayMillis"]
        ))
    }
    fn policies(&mut self) -> Result<(), Error> {
        self.add(
            "fn policy(&self,node:u32)->flow::TaskPolicy { match node {",
            "/Defaults",
        );
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            if node["Type"] != "Local"
                && node["Type"] != "Remote"
                && node["Type"] != "ScheduleWorkflow"
            {
                continue;
            }
            let defaults = &self.doc["Defaults"];
            let TaskSettings {
                timeout,
                call,
                exhausted,
                ..
            } = task_settings(node, defaults);
            let safety = if node["Type"] == "Remote" {
                format!(
                    "{}.safety",
                    self.value(
                        node["Contract"].as_str().unwrap(),
                        "flow::ParticipantContract",
                        &format!("/States/{name}/Contract")
                    )?
                )
            } else {
                "flow::Safety::Idempotent".into()
            };
            if let Some(reference) = defaults.as_str() {
                let policy = self.value(reference, "flow::Policy<Error>", "/Defaults")?;
                let mut changes = format!("let mut policy=({policy}).task;policy.safety={safety};");
                if let Some(timeout) = timeout {
                    changes.push_str(&format!("policy.timeout_millis={timeout};"));
                }
                if let Some(call) = call {
                    changes.push_str(&format!("policy.call_timeout_millis={call};"));
                }
                if let Some(exhausted) = exhausted {
                    changes.push_str(&format!(
                        "policy.on_exhausted=flow::Exhausted::{exhausted};"
                    ));
                }
                self.add(format!("{id}=>{{{changes}policy}},"), "/Defaults");
            } else {
                let (timeout, call, exhausted) =
                    (timeout.unwrap(), call.unwrap(), exhausted.unwrap());
                self.add(format!("{id} => flow::TaskPolicy {{ safety:{safety}, timeout_millis:{timeout},call_timeout_millis:{call},on_exhausted:flow::Exhausted::{exhausted} }},"),&format!("/States/{}/TimeoutMillis",pointer(name)));
            }
        }
        self.add("_ => flow::TaskPolicy::default() } }\nfn safe_until(&self,node:u32,input:&Progress)->Option<u64> { match node {","/States");
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            if node.get("Operation").is_some()
                && (node["Type"] == "Local" || node["Type"] == "Remote")
            {
                let path = format!("/States/{}/Operation", pointer(name));
                self.add(format!("{id} => {{"), &path);
                self.unpack(name, &path);
                self.add("operation.safe_until(value) },", &path);
            }
            if let Some(reference) = node.get("SafeUntil").and_then(Value::as_str) {
                let path = format!("/States/{}/SafeUntil", pointer(name));
                let tag = node["Input"].as_str().unwrap();
                self.add(format!("{id} => {{"), &path);
                self.destructure(tag, &path);
                let call = self.call(
                    reference,
                    &[("value", format!("&{}", self.ty(tag)))],
                    "Option<u64>",
                    &path,
                )?;
                self.add(format!("{call} }},"), &path);
            }
        }
        self.add("_ => None } }", "/States");
        Ok(())
    }
    fn catch(&mut self) -> Result<(), Error> {
        self.add("fn catch(&self,node:u32,input:&Progress,failure:&flow::Failure<Error>)->Option<(u32,Progress)> { let flow::Failure::App(error)=failure else {return None}; match node {","/States");
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            if node.get("Catch").is_none() {
                continue;
            }
            let path = format!("/States/{}/Catch", pointer(name));
            let tag = self.input(name).to_owned();
            let ty = self.ty(&tag);
            self.add(format!("{id} => {{"), &path);
            self.unpack(name, &path);
            for (i, rule) in array(node.get("Catch")).enumerate() {
                let target = self.input(rule["Next"].as_str().unwrap()).to_owned();
                let out = self.ty(&target);
                let when = self.call(
                    rule["When"].as_str().unwrap(),
                    &[("error", "&Error".into())],
                    "bool",
                    &format!("{path}/{i}/When"),
                )?;
                let map = self.call(
                    rule["Map"].as_str().unwrap(),
                    &[("value", format!("&{ty}")), ("error", "&Error".into())],
                    &out,
                    &format!("{path}/{i}/Map"),
                )?;
                self.add(
                    format!(
                        "if {when} {{ let output:{out}={map}; return Some(({},{})); }}",
                        self.ids[rule["Next"].as_str().unwrap()],
                        self.pack_input(rule["Next"].as_str().unwrap(), "output")
                    ),
                    &format!("{path}/{i}"),
                );
            }
            self.add("None },", &path);
        }
        self.add("_=>None } }", "/States");
        Ok(())
    }
    fn retry(&mut self) -> Result<(), Error> {
        self.add("fn retry_rule(&self,node:u32,failure:&flow::Failure<Error>)->Option<(u8,flow::Backoff)> { match node {","/States");
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            if node["Type"] != "Local"
                && node["Type"] != "Remote"
                && node["Type"] != "ScheduleWorkflow"
            {
                continue;
            }
            let rules = task_settings(node, &self.doc["Defaults"]).rules;
            let path = format!("/States/{}/Retry", pointer(name));
            self.add(format!("{id} => {{"), &path);
            if node.get("Retry").is_none() {
                if let Some(reference) = self.doc["Defaults"].as_str() {
                    let policy = self.value(reference, "flow::Policy<Error>", "/Defaults")?;
                    self.add(format!("if let Some(rule)=({policy}).retry{{if match failure{{flow::Failure::App(error)=>(rule.when)(error),flow::Failure::Unknown|flow::Failure::Timeout=>true,flow::Failure::Capacity=>false}}{{return Some((0,rule.backoff))}}}}"),"/Defaults");
                }
            }
            for (i, rule) in array(rules).enumerate() {
                let when = self.call(
                    rule["When"].as_str().unwrap(),
                    &[("error", "&Error".into())],
                    "bool",
                    &format!("{path}/{i}/When"),
                )?;
                let backoff = self.backoff(&rule["Backoff"], &format!("{path}/{i}/Backoff"))?;
                self.add(format!("if match failure {{ flow::Failure::App(error)=>{when}, flow::Failure::Unknown|flow::Failure::Timeout=>true,flow::Failure::Capacity=>false }} {{ return Some(({i},{backoff})); }}"),&format!("{path}/{i}"));
            }
            self.add("None },", &path);
        }
        self.add("_=>None } }", "/States");
        Ok(())
    }
    fn replies(&mut self) -> Result<(), Error> {
        self.add("fn reply(&self,node:u32,input:&Progress,bytes:&[u8],context:&flow::Context)->flow::Reply<Progress,Error> { match node {","/States");
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            if node["Type"] != "Remote" || node.get("Handler").is_some() {
                continue;
            }
            let path = format!(
                "/States/{}/{}",
                pointer(name),
                if node.get("Call").is_some() {
                    "Call/Reply"
                } else {
                    "Operation"
                }
            );
            self.add(format!("{id} => {{"), &path);
            self.unpack(name, &path);
            let next = node.get("Next").and_then(Value::as_str);
            let target = next.map(|n| self.input(n)).unwrap_or_else(|| {
                self.returns
                    .get(name)
                    .copied()
                    .unwrap_or_else(|| self.output(name))
            });
            let ty = self.ty(target);
            let output = self.ty(self.output(name));
            let packed = next
                .map(|n| self.pack_input(n, "output"))
                .unwrap_or_else(|| self.packed(target, "output"));
            let reply = if let Some(call) = node.get("Call") {
                let result = symbol(call["ReplyType"].as_str().unwrap());
                self.add(format!("let Ok(result)=flow::decode_message::<{result}>(bytes) else {{return flow::Reply::Unknown}};"),&path);
                self.call(
                    call["Reply"].as_str().unwrap(),
                    &[
                        ("value", format!("&{}", self.ty(self.input(name)))),
                        ("result", result),
                    ],
                    &format!("flow::Reply<{},Error>", self.ty(self.output(name))),
                    &path,
                )?
            } else {
                "operation.reply(value,bytes,context)".into()
            };
            self.add(
                format!("let reply:flow::Reply<{output},Error>={reply};flow::map_reply(reply,|output|{{let output:{ty}=output;{packed}}}) }},"),
                &path,
            );
        }
        self.add("_=>flow::Reply::Unknown } }", "/States");
        Ok(())
    }
    fn handlers(&mut self) -> Result<(), Error> {
        self.add("fn handler(&self,node:u32,input:Progress,context:flow::Context,reply:flow::ReplySink<Progress,Error>)->Option<flow::HandlerFuture>{match node{", "/States");
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            let Some(handler) = node["Handler"]
                .as_str()
                .filter(|_| node["Type"] == "Remote")
            else {
                continue;
            };
            let path = format!("/States/{}/Handler", pointer(name));
            let input_ty = self.ty(self.input(name));
            let output_ty = self.ty(self.output(name));
            self.add(format!("{id}=>{{"), &path);
            self.destructure(self.input(name).to_owned().as_str(), &path);
            let next = node["Next"].as_str();
            let target = next.map(|n| self.input(n)).unwrap_or_else(|| {
                self.returns
                    .get(name)
                    .copied()
                    .unwrap_or_else(|| self.output(name))
            });
            let dest_ty = self.ty(target);
            let packed = if let Some(next) =
                next.filter(|n| self.doc["States"][*n].get("Operation").is_some())
            {
                self.add(
                    format!("let put={}.input().put;", self.operation(next)),
                    &path,
                );
                "put(output)".to_owned()
            } else {
                self.packed(target, "output")
            };
            let call = self.call(
                handler,
                &[("context", "flow::Context".into()), ("value", input_ty)],
                &format!("impl std::future::Future<Output=flow::Reply<{output_ty},Error>>+'static"),
                &path,
            )?;
            self.add(format!("let future={call};Some(Box::pin(async move{{reply(flow::map_reply(future.await,|output|{{let output:{output_ty}=output;let output:{dest_ty}=output;{packed}}}));}}))}},"),&path);
        }
        self.add("_=>None}}", "/States");
        Ok(())
    }
    fn events(&mut self) -> Result<(), Error> {
        self.add(
            "fn event_source(&self,node:u32,input:&Progress)->Option<flow::Principal>{match node{",
            "/States",
        );
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            if node["Type"] != "AwaitEvent" {
                continue;
            }
            let path = format!("/States/{}/Event", pointer(name));
            let tag = node["Input"].as_str().unwrap();
            let ty = self.ty(tag);
            let output = self.ty(self.input(node["Next"].as_str().unwrap()));
            self.add(format!("{id}=>{{"), &path);
            self.destructure(tag, &path);
            let event = self.value(
                node["Event"].as_str().unwrap(),
                &format!("flow::Event<{ty},{output}>"),
                &path,
            )?;
            self.add(
                format!(
                    "let event:flow::Event<{ty},{output}>={event};Some((event.source)(value))}},"
                ),
                &path,
            );
        }
        self.add("_=>None}}", "/States");
        self.add("fn event(&self,node:u32,input:&Progress,producer:cdk_rsx_takt::Principal,bytes:&[u8])->Option<Progress> { match node {","/States");
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            if node["Type"] != "AwaitEvent" {
                continue;
            }
            let path = format!("/States/{}/Event", pointer(name));
            let tag = node["Input"].as_str().unwrap();
            let ty = self.ty(tag);
            let target = self.input(node["Next"].as_str().unwrap()).to_owned();
            let out = self.ty(&target);
            self.add(format!("{id} => {{"), &path);
            self.destructure(tag, &path);
            let event = self.value(
                node["Event"].as_str().unwrap(),
                &format!("flow::Event<{ty},{out}>"),
                &path,
            )?;
            self.add(format!("let event:flow::Event<{ty},{out}>={event}; if (event.source)(value)!=producer {{return None}}; let output=(event.receive)(value,bytes)?; Some({}) }},",self.pack_input(node["Next"].as_str().unwrap(),"output")),&path);
        }
        self.add("_=>None } }", "/States");
        Ok(())
    }
    fn joins(&mut self) -> Result<(), Error> {
        self.add(
            "fn join(&self,node:u32,input:&Progress,branches:&[Progress])->Progress { match node {",
            "/States",
        );
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            if node["Type"] != "Parallel" {
                continue;
            }
            let path = format!("/States/{}/Branches", pointer(name));
            let tag = self.input(name).to_owned();
            let ty = self.ty(&tag);
            self.add(format!("{id} => {{"), &path);
            self.unpack(name, &path);
            self.add(format!("let mut merged:{ty}=value.clone();"), &path);
            for (i, branch) in array(node.get("Branches")).enumerate() {
                let result = branch["Result"].as_str().unwrap();
                let rty = self.ty(result);
                let call = self.call(
                    branch["Merge"].as_str().unwrap(),
                    &[("value", format!("&{ty}")), ("result", format!("&{rty}"))],
                    &ty,
                    &format!("{path}/{i}/Merge"),
                )?;
                self.add(format!("let Progress::{}(result)=&branches[{i}] else {{panic!(\"invalid Takt branch result carrier\")}}; let value=&merged; merged={call};",ident(result)),&format!("{path}/{i}/Result"));
            }
            let target = self.input(node["Next"].as_str().unwrap());
            self.add(
                format!(
                    "let output:{}=merged; {} }},",
                    self.ty(target),
                    self.pack_input(node["Next"].as_str().unwrap(), "output")
                ),
                &format!("/States/{}/Next", pointer(name)),
            );
        }
        self.add("_=>input.clone() } }", "/States");
        Ok(())
    }
}
fn rust_path(path: &str) -> bool {
    !path.is_empty()
        && path.split("::").all(|part| {
            let part = part.strip_prefix("r#").unwrap_or(part);
            let mut chars = part.chars();
            chars
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
}
fn ident(value: &str) -> String {
    if [
        "as", "async", "await", "break", "const", "continue", "dyn", "else", "enum", "extern",
        "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut",
        "pub", "ref", "return", "static", "struct", "trait", "true", "type", "unsafe", "use",
        "where", "while", "yield", "try", "gen", "abstract", "become", "box", "do", "final",
        "macro", "override", "priv", "typeof", "unsized", "virtual",
    ]
    .contains(&value)
    {
        format!("r#{value}")
    } else {
        value.to_owned()
    }
}
fn node_ident(value: &str, id: usize) -> String {
    // Reserve numeric fallbacks so arbitrary source names cannot collide with
    // Unicode, spaces, keywords that Rust cannot escape, or another fallback.
    let mut chars = value.chars();
    let ordinary = chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
    let fallback = value
        .strip_prefix('n')
        .is_some_and(|tail| !tail.is_empty() && tail.bytes().all(|byte| byte.is_ascii_digit()));
    if ordinary && !fallback && !["_", "Self", "self", "super", "crate"].contains(&value) {
        ident(value)
    } else {
        format!("n{id}")
    }
}
fn symbol(value: &str) -> String {
    value.split('.').map(ident).collect::<Vec<_>>().join("::")
}

fn associated(method: &str) -> String {
    format!(
        "Operation{}",
        method
            .split('_')
            .filter(|s| !s.is_empty())
            .map(|s| format!("{}{}", s[..1].to_ascii_uppercase(), &s[1..]))
            .collect::<String>()
    )
}

fn definition_signature(doc: &Value, bindings: &RustBindings) -> [u8; 32] {
    fn canonical(value: &Value) -> Value {
        match value {
            Value::Object(object) => {
                let ordered: BTreeMap<_, _> = object
                    .iter()
                    .map(|(key, value)| (key.clone(), canonical(value)))
                    .collect();
                Value::Object(ordered.into_iter().collect())
            }
            Value::Array(values) => Value::Array(values.iter().map(canonical).collect()),
            value => value.clone(),
        }
    }
    let mut hash = blake3::Hasher::new();
    hash.update(b"cdk-rsx-takt-definition-v1\0");
    hash.update(&serde_json::to_vec(&canonical(doc)).unwrap());
    hash.update(&[0]);
    // Object canonicalization alone would erase the ordering that assigns node IDs.
    let order: Vec<_> = doc["States"].as_object().unwrap().keys().collect();
    hash.update(&serde_json::to_vec(&order).unwrap());
    hash.update(&[0]);
    hash.update(&serde_json::to_vec(bindings).unwrap());
    *hash.finalize().as_bytes()
}
