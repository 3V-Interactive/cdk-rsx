use super::*;

impl Emitter<'_> {
    fn graph_description(&mut self) -> Result<(), Error> {
        self.add("fn graph(&self)->Option<flow::inspector::GraphView>{use flow::inspector as i;let mut states=Vec::new();let mut edges=Vec::new();", "/States");
        for (id, (name, node)) in self.nodes.clone().into_iter().enumerate() {
            let path = format!("/States/{}", pointer(name));
            let next = node["Next"]
                .as_str()
                .map(|n| format!("i::Next::Next({}u32.into())", self.ids[n]))
                .unwrap_or("i::Next::End".into());
            if let Some(to) = node["Next"].as_str() {
                self.graph_edge(id, self.ids[to], "Success", "Success", 0, &path);
            }
            for (order, b) in array(node.get("Branches")).enumerate() {
                self.graph_edge(
                    id,
                    self.ids[b["StartAt"].as_str().unwrap()],
                    "Branch",
                    &format!("Branch {}", order + 1),
                    order,
                    &path,
                );
            }
            let catches = array(node.get("Catch"))
                .map(|c| format!("{}u32.into()", self.ids[c["Next"].as_str().unwrap()]))
                .collect::<Vec<_>>()
                .join(",");
            for (order, catch) in array(node.get("Catch")).enumerate() {
                let label = catch["Label"]
                    .as_str()
                    .unwrap_or(catch["Next"].as_str().unwrap());
                self.graph_edge(
                    id,
                    self.ids[catch["Next"].as_str().unwrap()],
                    if catch["Recovery"] == true {
                        "Recovery"
                    } else {
                        "Catch"
                    },
                    label,
                    order,
                    &path,
                );
            }
            let mut execution = "None".to_owned();
            let mut timeout = "None".to_owned();
            let kind = match node["Type"].as_str().unwrap() {
                "Local" | "Remote" | "ScheduleWorkflow" => {
                    let defaults = &self.doc["Defaults"];
                    let safety = if node["Type"] == "Remote" {
                        format!("{}.safety", symbol(node["Contract"].as_str().unwrap()))
                    } else {
                        "flow::Safety::Idempotent".into()
                    };
                    let mut policy = if let Some(reference) = defaults.as_str() {
                        format!(
                            "let mut policy=({}).task;policy.safety={safety};",
                            self.value(reference, "flow::Policy<Error>", "/Defaults")?
                        )
                    } else {
                        format!(
                            "let mut policy=flow::TaskPolicy::default();policy.safety={safety};"
                        )
                    };
                    for (source, field) in [
                        ("TimeoutMillis", "timeout_millis"),
                        ("CallTimeoutMillis", "call_timeout_millis"),
                    ] {
                        if let Some(value) = node
                            .get(source)
                            .or_else(|| defaults.get(source))
                            .and_then(Value::as_u64)
                        {
                            policy.push_str(&format!("policy.{field}={value};"));
                        }
                    }
                    if let Some(value) = node
                        .get("OnExhausted")
                        .or_else(|| defaults.get("OnExhausted"))
                        .and_then(Value::as_str)
                    {
                        policy.push_str(&format!("policy.on_exhausted=flow::Exhausted::{value};"));
                    }
                    self.add(policy, &path);
                    let mut retry = Vec::new();
                    if node.get("Retry").is_none() && defaults.is_string() {
                        let value = self.value(
                            defaults.as_str().unwrap(),
                            "flow::Policy<Error>",
                            "/Defaults",
                        )?;
                        self.add(format!("let retry=({value}).retry.into_iter().map(|rule|rule.backoff).collect::<Vec<_>>();"),&path);
                    } else {
                        for rule in array(node.get("Retry").or_else(|| defaults.get("Retry"))) {
                            let backoff = if let Some(reference) = rule["Backoff"].as_str() {
                                self.value(reference, "flow::Backoff", &path)?
                            } else {
                                let b = &rule["Backoff"];
                                format!(
                                    "flow::Backoff{{interval_millis:{},multiplier:{},max_delay_millis:{},max_retries:{}}}",
                                    b["IntervalMillis"],
                                    b["Backoff"].as_u64().unwrap_or(2),
                                    b["MaxDelayMillis"],
                                    b["MaxRetries"].as_u64().unwrap_or(3)
                                )
                            };
                            retry.push(backoff);
                        }
                        self.add(
                            format!("let retry:Vec<flow::Backoff>=vec![{}];", retry.join(",")),
                            &path,
                        );
                    }
                    execution = format!(
                        "Some(i::ExecutionMode::{})",
                        if node["Type"] != "Remote" {
                            "Local"
                        } else {
                            "Remote"
                        }
                    );
                    // A coordinated Reactor operation has no individual physical timeout.
                    // Prebuilt adapter transport is opaque; do not execute preparation to inspect it.
                    if node["Type"] == "Remote"
                        && (node.get("Handler").is_some()
                            || node["Call"].get("Interface").is_some())
                    {
                        timeout = "Some(policy.call_timeout_millis.into())".into();
                    }
                    format!(
                        "i::Kind::Task(i::Task{{next:{next},catch_:vec![{catches}],retry:retry.into_iter().map(|b|i::Backoff{{intervalMillis:b.interval_millis.into(),backoff:b.multiplier.into(),maxDelayMillis:b.max_delay_millis.into(),maxRetries:b.max_retries.into()}}).collect(),safety:match policy.safety{{flow::Safety::ReadOnly=>i::Safety::ReadOnly,flow::Safety::Idempotent=>i::Safety::Idempotent,flow::Safety::Reconcile=>i::Safety::Reconcile}},timeoutMillis:policy.timeout_millis.into(),onExhausted:match policy.on_exhausted{{flow::Exhausted::Fail=>i::Exhausted::Fail,flow::Exhausted::Pause=>i::Exhausted::Pause}}}})"
                    )
                }
                "Transform" | "Read" => format!("i::Kind::Pass(i::Pass{{next:{next}}})"),
                "Wait" | "AwaitEvent" => format!("i::Kind::Wait(i::Pass{{next:{next}}})"),
                "Parallel" => {
                    let branches = array(node.get("Branches"))
                        .map(|b| format!("{}u32.into()", self.ids[b["StartAt"].as_str().unwrap()]))
                        .collect::<Vec<_>>()
                        .join(",");
                    format!(
                        "i::Kind::Parallel(i::Parallel{{branches:vec![{branches}],next:{next},catch_:vec![{catches}]}})"
                    )
                }
                "Choice" => {
                    let mut routes = Vec::new();
                    for (order, r) in array(node.get("Routes")).enumerate() {
                        let to = self.ids[r["Next"].as_str().unwrap()];
                        let label = r["Label"].as_str().unwrap_or(r["Next"].as_str().unwrap());
                        self.graph_edge(id, to, "Choice", label, order, &path);
                        routes.push(format!(
                            "i::Route{{next:{to}u32.into(),label_:{label:?}.into()}}"
                        ));
                    }
                    format!(
                        "i::Kind::Select(i::Select{{routes:vec![{}]}})",
                        routes.join(",")
                    )
                }
                "Succeed" => "i::Kind::Succeed".into(),
                "Fail" => "i::Kind::Fail".into(),
                _ => unreachable!(),
            };
            let label = node["Label"].as_str().unwrap_or(name);
            self.add(format!("states.push(i::StateView{{id:{id}u32.into(),stableId:{name:?}.into(),label_:{label:?}.into(),internal:false,kind:{kind},execution:{execution},callTimeoutMillis:{timeout}}});"),&path);
        }
        // Source Inspection.describe includes structural branch returns for both
        // successful terminals and task/parallel error exits.
        for (parent, (_, node)) in self.nodes.clone().into_iter().enumerate() {
            for (branch, b) in array(node.get("Branches")).enumerate() {
                let mut stack = vec![b["StartAt"].as_str().unwrap()];
                let mut seen = std::collections::BTreeSet::new();
                while let Some(name) = stack.pop() {
                    if !seen.insert(name) {
                        continue;
                    }
                    let state = &self.doc["States"][name];
                    let kind = state["Type"].as_str().unwrap();
                    if [
                        "Local",
                        "Remote",
                        "ScheduleWorkflow",
                        "Parallel",
                        "Succeed",
                        "Fail",
                    ]
                    .contains(&kind)
                        || state["End"] == true
                    {
                        self.graph_edge(self.ids[name], parent, "Join", "Join", branch, "/States");
                    }
                    // Nested branches return to their own parent, not this one.
                    let mut successors = Vec::new();
                    if let Some(next) = state["Next"].as_str() {
                        successors.push(next);
                    }
                    successors
                        .extend(array(state.get("Catch")).map(|c| c["Next"].as_str().unwrap()));
                    successors
                        .extend(array(state.get("Routes")).map(|r| r["Next"].as_str().unwrap()));
                    // Preserve the source's recursive next/catch/route order.
                    stack.extend(successors.into_iter().rev());
                }
            }
        }
        self.add("Some(i::GraphView{workflowId:WORKFLOW_ID.into(),version:DEFINITION_VERSION.into(),start:START.into(),states,edges})}","/States");
        Ok(())
    }
    fn graph_edge(
        &mut self,
        from: usize,
        to: usize,
        kind: &str,
        label: &str,
        order: usize,
        path: &str,
    ) {
        self.add(format!("edges.push(i::Edge{{from:{from}u32.into(),to:{to}u32.into(),kind:i::EdgeKind::{kind},label_:{label:?}.into(),order:{order}u32.into()}});"),path);
    }

    pub(super) fn inspection_profile(&mut self) -> Result<(), Error> {
        let Some(profile) = self.doc.get("Inspection") else {
            return Ok(());
        };
        let saved_methods = std::mem::take(&mut self.methods);
        let status_ty = symbol(profile["StatusType"].as_str().unwrap());
        self.add(
            format!("pub type InspectionStatus={status_ty};"),
            "/Inspection/StatusType",
        );
        self.add(
            format!(
                "pub const INSPECTION_TAG:&str={:?};",
                profile["Tag"].as_str().unwrap()
            ),
            "/Inspection/Tag",
        );
        self.add(format!("{}const SIGNATURE:Option<[u8;32]>=Some({:?});", "pub struct Profile<Ops=()>{pub operations:Ops} impl<Ops> Profile<Ops>{pub fn new(operations:Ops)->Self{Self{operations}}} #[allow(unused_variables)] impl<Ops:InspectionBindings> flow::inspector::Profile<Progress,Error> for Profile<Ops>{const ID:&'static str=WORKFLOW_ID;const VERSION:u32=DEFINITION_VERSION;type Status=InspectionStatus;", definition_signature(self.doc, self.bindings)), "/Inspection");
        let snapshot = "&flow::Snapshot<Progress,Error>".to_owned();
        let authorize = self.call(
            profile["Authorize"].as_str().unwrap(),
            &[
                ("caller", "flow::Principal".into()),
                ("snapshot", snapshot.clone()),
            ],
            "bool",
            "/Inspection/Authorize",
        )?;
        self.add(format!("fn authorize(&self,caller:flow::Principal,snapshot:{snapshot})->bool{{{authorize}}}"),"/Inspection/Authorize");
        let status = self.call(
            profile["Status"].as_str().unwrap(),
            &[("snapshot", snapshot.clone())],
            &status_ty,
            "/Inspection/Status",
        )?;
        self.add(
            format!("fn status(&self,snapshot:{snapshot})->InspectionStatus{{{status}}}"),
            "/Inspection/Status",
        );
        let details = self.call(
            profile["Details"].as_str().unwrap(),
            &[("value", "&Progress".into())],
            "Vec<flow::InspectionField>",
            "/Inspection/Details",
        )?;
        self.add(format!("fn details(&self,value:&Progress)->Vec<flow::inspector::Field>{{{details}.into_iter().map(|field|flow::inspector::Field{{name:field.name,text:field.text}}).collect()}}"),"/Inspection/Details");
        let error = self.call(
            profile["Error"].as_str().unwrap(),
            &[("error", "&Error".into())],
            "String",
            "/Inspection/Error",
        )?;
        self.add(
            format!("fn error(&self,error:&Error)->String{{{error}}}"),
            "/Inspection/Error",
        );
        if let Some(reference) = profile["AuthorizeArchive"].as_str() {
            let call = self.call(
                reference,
                &[("caller", "flow::Principal".into()), ("id", "u64".into())],
                "bool",
                "/Inspection/AuthorizeArchive",
            )?;
            self.add(format!("fn authorize_archive(&self,caller:flow::Principal,id:u64)->Option<bool>{{Some({call})}}"),"/Inspection/AuthorizeArchive");
        }
        if profile["ArchiveAccess"] == "CurrentOwner" {
            self.add(
                "fn archive_access_current(&self)->bool{true}",
                "/Inspection/ArchiveAccess",
            );
        }
        self.graph_description()?;
        self.add("}", "/Inspection");
        self.add("/// Read-only inspection dependencies; independent of executable Operations.\n#[allow(non_snake_case)] pub trait InspectionBindings{", "/Inspection");
        for method in self.methods.values().cloned().collect::<Vec<_>>() {
            self.add(method.declaration, &method.path);
        }
        self.add("}", "/Inspection");
        if self.methods.is_empty() {
            self.add(
                "impl InspectionBindings for (){} pub fn profile()->Profile{Profile::new(())}",
                "/Inspection",
            );
        }
        self.methods = saved_methods;
        Ok(())
    }
}
