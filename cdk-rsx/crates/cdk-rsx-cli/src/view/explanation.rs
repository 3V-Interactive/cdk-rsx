//! App-authored explanations are display copy. Never use them as proof inputs
//! or as a substitute for execution evidence.
use crate::{compat, receipt};
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value, json};
use std::path::Path;

fn title(node: &Value) -> String {
    let name = node["label"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| node["name"].as_str().unwrap());
    // Split a camel-case identifier without spelling out acronyms like NFT.
    let mut result = String::new();
    let mut lower = false;
    for ch in name.chars() {
        if lower && ch.is_uppercase() {
            result.push(' ');
        }
        lower = ch.is_lowercase();
        result.push(if ch == '_' { ' ' } else { ch });
    }
    result
}

fn summary(node: &Value, recorded: bool) -> Value {
    // Limit automatic text to the behavior implied by the node type.
    let what = match node["kind"].as_str().unwrap_or("") {
        "Choice" => "Checks the available options in order and takes the first one that applies.",
        "Remote" => {
            "Asks another service to do this work. A lost reply can leave the outcome unknown."
        }
        "Read" => "Looks up the current information without changing it.",
        "Transform" | "Pass" => "Prepares the information needed for the next step.",
        "Local" => "Runs this part of the task inside the current service.",
        "Task" => "Runs an operation. This recording does not say where it runs.",
        "ScheduleWorkflow" => {
            "Requests another workflow. Starting it and finishing it are separate events."
        }
        "Parallel" => {
            "Starts several branches. The normal route resumes after every branch succeeds and their results are combined."
        }
        // Inspector recordings use Wait for timed waits and AwaitEvent.
        "Wait" if recorded => "Pauses this run until a deadline or a matching event.",
        "Wait" => "Pauses this run until its scheduled time.",
        "AwaitEvent" => "Waits for a matching event before the run can continue.",
        "Succeed" => "Returns a successful result for this path.",
        "Fail" => "Ends this path with a failure. Earlier actions may already have taken effect.",
        _ => {
            "The application defines what happens here. Ask the developer to explain the business rule."
        }
    };
    json!({"title":title(node),"what":what,"author":"summary"})
}

fn identity(graph: &Value) -> String {
    // A guide belongs to the definition, independent of which path a run took.
    let mut definition = graph.clone();
    for node in definition["nodes"].as_array_mut().unwrap() {
        for edge in node["edges"].as_array_mut().unwrap() {
            edge.as_object_mut().unwrap().remove("selected");
        }
    }
    receipt::hash_bytes(&compat::canonical_bytes(&definition))
}

pub(super) fn write(data: &Value, path: &Path) -> Result<()> {
    let mut workflows = Map::new();
    for graph in data["workflows"].as_array().unwrap() {
        let steps: Map<_, _> = graph["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|node| {
                (
                    node["name"].as_str().unwrap().to_owned(),
                    json!({
                        "title":title(node), "what":"", "next":"", "risk":""
                    }),
                )
            })
            .collect();
        workflows.insert(
            graph["id"].as_str().unwrap().to_owned(),
            json!({
                "version":graph["version"],"graphSha256":identity(graph),"steps":steps
            }),
        );
    }
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .with_context(|| format!("write a new explanation template at {}", path.display()))?;
    serde_json::to_writer_pretty(file, &json!({"workflows":workflows}))?;
    println!(
        "Explain each step in {} before using --guide",
        path.display()
    );
    Ok(())
}

pub(super) fn apply(data: &mut Value, path: Option<&Path>) -> Result<()> {
    let guide = path.map(compat::load_document).transpose()?;
    let recorded = data.get("recording").is_some();
    let flows = data["workflows"].as_array_mut().unwrap();
    if let Some(g) = &guide {
        ensure!(
            g["workflows"]
                .as_object()
                .is_some_and(|m| m.len() == flows.len()),
            "the guide must cover exactly these workflows"
        );
    }
    for graph in flows {
        let id = graph["id"].as_str().unwrap().to_owned();
        let entry = guide.as_ref().map(|g| &g["workflows"][&id]);
        if let Some(v) = entry {
            ensure!(
                v["version"] == graph["version"]
                    && v["graphSha256"] == identity(graph)
                    && v["steps"].as_object().is_some_and(
                        |steps| steps.len() == graph["nodes"].as_array().unwrap().len()
                    ),
                "stale or incomplete explanation guide for {id}, review the current graph"
            );
        }
        for node in graph["nodes"].as_array_mut().unwrap() {
            node["explanation"] = if let Some(v) = entry {
                let name = node["name"].as_str().unwrap();
                let step = &v["steps"][name];
                let mut copy = json!({"author":"agent"});
                for (field, max) in [("title", 100), ("what", 640), ("next", 480), ("risk", 480)] {
                    let text = match step.get(field) {
                        None if matches!(field, "next" | "risk") => continue,
                        value => value
                            .and_then(Value::as_str)
                            .with_context(|| format!("explain {id}/{name} in {field}"))?
                            .trim(),
                    };
                    ensure!(
                        text.chars().count() <= max
                            && (!text.is_empty() || matches!(field, "next" | "risk")),
                        "write a concise {field} for {id}/{name} (up to {max} characters)"
                    );
                    if !text.is_empty() {
                        copy[field] = json!(text);
                    }
                }
                copy
            } else {
                summary(node, recorded)
            };
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guide_is_bound_to_step_behavior_and_omits_unused_text() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("guide.json");
        let graph = json!({"workflows":[{"id":"shop","version":1,"nodes":[
            {"name":"DeliverNFT","kind":"Remote","edges":[{"selected":false,"target":"DeliverNFT"}]}
        ]}]});
        write(&graph, &path)?;
        assert!(write(&graph, &path).is_err());
        assert!(apply(&mut graph.clone(), Some(&path)).is_err());
        let mut template = compat::load_document(&path)?;
        let step = &mut template["workflows"]["shop"]["steps"]["DeliverNFT"];
        assert_eq!(step["title"], "Deliver NFT");
        step["what"] = json!("Ask the registry to transfer the collectible to the buyer.");
        step["notes"] = json!("private");
        receipt::write_json(&path, &template)?;
        let mut view = graph.clone();
        view["workflows"][0]["nodes"][0]["edges"][0]["selected"] = json!(true);
        apply(&mut view, Some(&path))?;
        assert!(!view.to_string().contains("private"));
        assert_eq!(
            view["workflows"][0]["nodes"][0]["explanation"]["author"],
            "agent"
        );
        let mut changed = graph.clone();
        changed["workflows"][0]["nodes"][0]["kind"] = json!("Local");
        assert!(apply(&mut changed, Some(&path)).is_err());
        apply(&mut changed, None)?;
        assert_eq!(
            changed["workflows"][0]["nodes"][0]["explanation"]["author"],
            "summary"
        );
        Ok(())
    }
}
