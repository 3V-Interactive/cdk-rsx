//! Build a finite projection alongside the Rust emitter. No model executes
//! participant code or interprets a Rust path as evidence of its behavior.
use super::{Emitter, backoff_limits, definition_signature, symbol, task_settings};
use crate::{
    Workflow, WorkflowError, check,
    diagnostics::SourceLocations,
    generated_name, pointer,
    validate::{Reference, array, connections, native_method, references},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fmt::Write as _, fs, io, path::Path};

/// Deterministic output from one validated workflow and resolved Rust bindings.
#[derive(Clone, Debug)]
pub struct Proof {
    pub manifest: Value,
    pub module: String,
    configs: Vec<(&'static str, String)>,
}

/// Write a proof bundle to a new or empty directory. Publish workflow.json last.
pub fn write_proof(output: &Path, proof: &Proof) -> io::Result<()> {
    fs::create_dir_all(output)?;
    if fs::read_dir(output)?.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "expected an empty proof directory",
        ));
    }
    fs::write(output.join("WorkflowData.tla"), &proof.module)?;
    for (name, config) in &proof.configs {
        fs::write(output.join(format!("{name}.cfg")), config)?;
    }
    fs::write(
        output.join("workflow.json"),
        serde_json::to_vec_pretty(&proof.manifest)?,
    )
}

impl Workflow<'_> {
    /// Resolve exactly the registration used by Rust generation. This does
    /// not run TLC or turn a participant declaration into a proof.
    pub fn proof(&self) -> Result<Proof, WorkflowError> {
        generated_name(self.document()).map_err(|error| self.error(error))?;
        let doc = check(self.source()).map_err(|error| self.error(error))?;
        let bindings = self.bindings_for(&doc)?;
        let emitter = Emitter::new(&doc, &bindings).map_err(|error| self.error(error))?;
        let locations = SourceLocations::new(self.source());
        let states = emitter.proof_states(&locations);
        let (mut obligations, unsupported) = emitter.obligations(&locations);
        let generated = emitter.emit().map_err(|error| self.error(error))?;
        // A single emitted expression may cover a whole recipe or retry rule.
        // Report the mapped scope so a parent line never looks field-specific.
        let mut lines = BTreeMap::<&str, Vec<usize>>::new();
        for line in &generated.source_map {
            lines.entry(&line.path).or_default().push(line.line);
        }
        for obligation in &mut obligations {
            let path = obligation["pointer"].as_str().unwrap();
            let parent = path.rsplit_once('/').unwrap().0;
            if let Some((scope, mapped)) = lines
                .get_key_value(path)
                .or_else(|| lines.get_key_value(parent))
            {
                obligation["generated"] = json!({"pointer":scope, "lines":mapped});
            }
        }
        let signature = blake3::Hash::from_bytes(definition_signature(&doc, &bindings))
            .to_hex()
            .to_string();
        let digest = |bytes: &[u8]| blake3::hash(bytes).to_hex().to_string();
        let mut proof = Proof {
            module: module(&states, &signature, doc["StartAt"].as_str().unwrap()),
            configs: Vec::new(),
            manifest: json!({
                "schema": "cdk-rsx-takt-proof-v1",
                "workflow": {"id": doc["Workflow"]["Id"], "version": doc["Workflow"]["Version"], "signature": signature},
                "document": self.document(),
                "sourceBlake3": digest(self.source().as_bytes()),
                "rustBlake3": digest(generated.code.as_bytes()),
                "mapBlake3": digest(&serde_json::to_vec_pretty(&generated.source_map).unwrap()),
                "bindings": bindings.modules, "scope": self.rust_scope()?,
                "startAt": doc["StartAt"], "states": states,
                "obligations": obligations, "unsupported": unsupported,
                "checks": [],
            }),
        };
        proof.checks(&states);
        Ok(proof)
    }
}

impl Emitter<'_> {
    fn proof_states(&self, locations: &SourceLocations<'_>) -> Vec<Value> {
        let mut states = Vec::new();
        for (id, &(name, node)) in self.nodes.iter().enumerate() {
            let path = format!("/States/{}", pointer(name));
            let location = locations.get(&path);
            let mut edges = connections(node);
            for (i, branch) in array(node.get("Branches")).enumerate() {
                edges.push((
                    branch["StartAt"].as_str().unwrap(),
                    format!("Branches/{i}/StartAt"),
                ));
            }
            let edges: Vec<_> = edges.into_iter().map(|(target, field)| {
                json!({"pointer":format!("{path}/{field}"), "target":self.ids[target]})
            }).collect();
            let transport = match node["Type"].as_str() {
                Some("Remote") if node["Operation"].is_string() => Some("Operation"),
                Some("Remote") if node["Handler"].is_string() => Some("Handler"),
                Some("Remote") if node["Call"]["Reactor"].is_string() => Some("Reactor"),
                Some("Remote") => Some("Native"),
                _ => None,
            };
            let operation = match transport {
                Some("Handler") => node["Handler"].clone(),
                Some("Reactor") => node["Call"]["Endpoint"].clone(),
                Some("Native") => json!(native_method(&node["Call"])),
                _ => node["Operation"].clone(),
            };
            states.push(json!({
                "id":id, "name":name, "kind":node["Type"], "pointer":path,
                "line":location.line, "column":location.column, "edges":edges,
                "operation":operation, "contract":node["Contract"], "transport":transport,
                "policy":self.proof_policy(node, &path), "definition":node,
            }));
        }
        states
    }

    fn proof_policy(&self, node: &Value, path: &str) -> Value {
        if !matches!(
            node["Type"].as_str(),
            Some("Local" | "Remote" | "ScheduleWorkflow")
        ) {
            return Value::Null;
        }
        let defaults = &self.doc["Defaults"];
        let settings = task_settings(node, defaults);
        let mut rules = Vec::new();
        let base = if node.get("Retry").is_some() {
            path
        } else {
            "/Defaults"
        };
        for (i, rule) in array(settings.rules).enumerate() {
            let mut backoff = rule["Backoff"].clone();
            if backoff.is_object() {
                let (multiplier, limit) = backoff_limits(&backoff);
                backoff["Backoff"] = multiplier.into();
                backoff["MaxRetries"] = limit.into();
            }
            rules.push(json!({"pointer":format!("{base}/Retry/{i}"), "when":rule["When"], "backoff":backoff}));
        }
        // Timeout and Unknown select rule zero regardless of its When
        // predicate. Capacity never retries. Typed errors require Rust.
        let automatic = match rules.first() {
            Some(rule) => rule["backoff"]["MaxRetries"]
                .as_u64()
                .map(|count| count > 0),
            None if defaults.is_string() && settings.rules.is_none() => None,
            _ => Some(false),
        };
        let expiry = if node["Operation"].is_string() && node["Type"] != "ScheduleWorkflow" {
            Some("operation.safe_until")
        } else {
            node["SafeUntil"].as_str()
        };
        json!({"timeoutMillis":settings.timeout, "callTimeoutMillis":settings.call,
                    "onExhausted":settings.exhausted, "safeUntil":expiry, "defaults":defaults.as_str(),
                    "retry":rules, "automatic":automatic})
    }

    fn binding(&self, reference: &str, ty: bool) -> String {
        let Some((alias, tail)) = reference.split_once('.') else {
            return self
                .bindings
                .modules
                .get(reference)
                .cloned()
                .unwrap_or_else(|| symbol(reference));
        };
        let owner = if alias == "ops" && !ty {
            self.binding(self.doc["Types"]["Operations"].as_str().unwrap(), true)
        } else {
            self.bindings.modules[alias].clone()
        };
        format!("{owner}::{}", symbol(tail))
    }

    fn obligations(&self, locations: &SourceLocations<'_>) -> (Vec<Value>, Vec<Value>) {
        let mut obligations = Vec::new();
        let mut unsupported = Vec::new();
        references(self.doc, "", &mut |path, reference, role| {
            if matches!(role, Reference::Progress) {
                return;
            }
            let state = path
                .strip_prefix("/States/")
                .and_then(|rest| rest.split_once('/'))
                .map(|(name, _)| name.replace("~1", "/").replace("~0", "~"));
            let field = path.rsplit('/').next().unwrap();
            let binding = self.binding(reference, matches!(role, Reference::Type));
            let location = locations.get(&path);
            let method = reference.strip_prefix("ops.");
            let declared = method.is_some() || path == "/Types/Operations";
            let dispatch = method.map(|name| {
                let port = if path.starts_with("/Inspection/") {
                    "InspectionBindings"
                } else {
                    "Bindings"
                };
                format!("<Ops as {port}>::{}", symbol(name))
            });
            let mut add = |kind: &str| {
                obligations.push(json!({"id": format!("{kind}:{path}"), "kind":kind,
                    "state":state, "pointer":path, "line":location.line, "column":location.column,
                    "symbol":reference, "binding":binding, "dispatch":dispatch,
                    "bindingKind":if declared { "declared" } else { "module" },
                    "implementation":"unresolved"}));
            };
            match field {
                "Operation" => {
                    add("operation");
                    if state
                        .as_ref()
                        .is_some_and(|s| self.doc["States"][s]["Type"] == "Remote")
                    {
                        add("expiry");
                    }
                }
                "Method" | "Endpoint" => add("operation"),
                "Handler" | "SendError" => add("handler"),
                "Request" => add("request"),
                "Reply" => add("reply"),
                "Contract" => {
                    add("participant");
                    add("receipt-retention");
                }
                "SafeUntil" => add("expiry"),
                "When" if path.rsplit('/').nth(2) == Some("Retry") => add("retry-rule"),
                "When" | "Select" | "Authorize" | "AuthorizeArchive" => add("predicate"),
                _ => add("binding"),
            }
            if matches!(field, "Defaults" | "Backoff") {
                unsupported.push(json!({"pointer":path, "binding":binding,
                    "reason":format!("Rust {field} value {binding} is opaque to the finite retry model")}));
            } else if method.is_some_and(|name| name.contains('.')) {
                unsupported.push(json!({"pointer":path, "binding":binding,
                    "reason":"Nested ops paths do not identify a single generated Rust method"}));
            }
        });
        if !self.nodes.iter().any(|(_, node)| node["Type"] == "Remote") {
            unsupported.push(
                json!({"pointer":"/States", "reason":"No remote operation for the retry model"}),
            );
        }
        (obligations, unsupported)
    }
}

// TLC's string parser and arithmetic are narrower than JSON. Preserve bytes
// using %HH for non-ASCII, control bytes and TLA+ delimiters. Keep potentially
// large millisecond values and retry counts as decimal strings.
fn quoted(text: &str) -> String {
    let mut output = String::from("\"");
    for byte in text.bytes() {
        match byte {
            b'"' | b'\\' | b'%' => write!(output, "%{byte:02X}").unwrap(),
            b' '..=b'~' => output.push(char::from(byte)),
            _ => write!(output, "%{byte:02X}").unwrap(),
        }
    }
    output.push('"');
    output
}

fn text(value: &Value) -> String {
    match value {
        Value::Null => "\"\"".into(),
        Value::String(s) => quoted(s),
        _ => quoted(&value.to_string()),
    }
}

fn module(states: &[Value], signature: &str, start: &str) -> String {
    let mut output = format!(
        "---- MODULE WorkflowData ----\nEXTENDS Naturals, Sequences\n\nWorkflowSignature == \"{signature}\"\nStartAt == {}\nStateData == <<\n",
        quoted(start)
    );
    for state in states {
        let policy = &state["policy"];
        let edges = array(state.get("edges"))
            .map(|edge| {
                format!(
                    "[target |-> {}, pointer |-> {}]",
                    edge["target"],
                    text(&edge["pointer"])
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        let rules = array(policy.get("retry")).map(|rule| {
            let b = &rule["backoff"];
            format!("[pointer |-> {}, predicate |-> {}, intervalMillis |-> {}, multiplier |-> {}, maxDelayMillis |-> {}, maxRetries |-> {}, rustBackoff |-> {}]",
                text(&rule["pointer"]), text(&rule["when"]), text(&b["IntervalMillis"]), text(&b["Backoff"]),
                text(&b["MaxDelayMillis"]), text(&b["MaxRetries"]), quoted(b.as_str().unwrap_or("")))
        }).collect::<Vec<_>>().join(", ");
        if state["id"] != 0 {
            output.push_str(",\n");
        }
        write!(output,
            "  [id |-> {}, name |-> {}, kind |-> {}, pointer |-> {}, edges |-> <<{edges}>>,\n   operation |-> {}, handler |-> {}, call |-> {}, contract |-> {}, transport |-> {},\n   timeoutMillis |-> {}, callTimeoutMillis |-> {}, onExhausted |-> {}, safeUntil |-> {},\n   rustDefaults |-> {}, retries |-> <<{rules}>>, automatic |-> {}]",
            state["id"], text(&state["name"]), text(&state["kind"]), text(&state["pointer"]),
            text(&state["operation"]), text(&state["definition"]["Handler"]), text(&state["definition"]["Call"]), text(&state["contract"]), text(&state["transport"]),
            text(&policy["timeoutMillis"]),text(&policy["callTimeoutMillis"]),text(&policy["onExhausted"]),text(&policy["safeUntil"]),
            text(&policy["defaults"]), match policy["automatic"].as_bool() {
                Some(true) => "\"enabled\"", Some(false) => "\"disabled\"", None => "\"unknown\""
            }
        ).unwrap();
    }
    output.push_str("\n>>\n");
    output.push_str(include_str!("retry.tla"));
    output
}

impl Proof {
    fn check(&mut self, name: &'static str, kind: &str, violation: Option<&str>) {
        let mut config =
            format!("SPECIFICATION Spec\nCONSTANT Mode = \"{name}\"\nINVARIANTS TypeOK\n");
        match violation {
            None => config.push_str(
                "    PendingPreserved\n    NoBlindRetry\n    NoExpiredSchedule\n    NoExpiredReplay\n    SingleEffect\n",
            ),
            Some(property) => writeln!(config, "    {property}").unwrap(),
        }
        self.configs.push((name, config));
        self.manifest["checks"].as_array_mut().unwrap().push(json!({
            "name":name, "module":"WorkflowData", "kind":kind,
            "config":format!("{name}.cfg"), "expectedViolation":violation,
        }));
    }

    fn checks(&mut self, states: &[Value]) {
        let remotes = states.iter().filter(|state| state["kind"] == "Remote");
        if remotes.clone().next().is_none() {
            return;
        }
        self.check("Safety", "positive", None);
        self.check("ReachBlocked", "witness", Some("NeverBlocked"));
        self.check("BlindRetry", "mutant", Some("NoBlindRetry"));
        let expiry = |state: &Value| state["policy"]["safeUntil"].is_string();
        let automatic = |state: &Value| state["policy"]["automatic"] == true;
        if remotes.clone().any(expiry) {
            self.check("ReachBeforeExpiry", "witness", Some("NeverBeforeExpiry"));
            self.check("ReachAtExpiry", "witness", Some("NeverAtExpiry"));
            self.check("ReachAfterExpiry", "witness", Some("NeverAfterExpiry"));
            self.check("ShortReceipt", "mutant", Some("SingleEffect"));
        }
        if remotes.clone().any(automatic) {
            self.check("ReachAutomatic", "witness", Some("NeverAutomatic"));
        }
        if remotes.filter(|state| expiry(state)).any(automatic) {
            self.check("RetryAtExpiry", "mutant", Some("NoExpiredSchedule"));
        }
    }
}
