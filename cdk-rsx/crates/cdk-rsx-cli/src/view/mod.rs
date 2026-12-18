//! Self-contained snapshots for inline HTML hosts or an ordinary local browser.
//! These views never fetch data, run app code or change verification results.
mod explanation;
mod inspector;
mod profile;
mod system;
mod takt;

use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::{
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Args)]
pub(crate) struct Workflow {
    /// Actual .takt.json documents, each with a distinct workflow ID.
    #[arg(required_unless_present = "recording")]
    documents: Vec<PathBuf>,
    /// Inspect a saved Takt snapshot with its graph and visits.
    #[arg(long, conflicts_with_all = ["documents", "report", "connect"])]
    recording: Option<PathBuf>,
    /// Choose the initial view.
    #[arg(long, value_parser = ["graph", "steps", "timeline", "history", "instructions"], default_value = "graph")]
    tab: String,
    /// Include app-authored plain-language explanations for each step.
    #[arg(long)]
    guide: Option<PathBuf>,
    /// Write an editable explanation template instead of HTML.
    #[arg(long, conflicts_with_all = ["guide", "output"])]
    write_guide: Option<PathBuf>,
    /// Workflow proof report.json containing a matched --trace-scenario.
    #[arg(long)]
    report: Option<PathBuf>,
    /// Start at STATE or WORKFLOW/STATE.
    #[arg(long)]
    focus: Option<String>,
    /// Describe an app-defined handoff as WORKFLOW/STATE=OTHER_WORKFLOW (repeatable).
    #[arg(long, value_name = "FROM=TO")]
    connect: Vec<String>,
    /// Write a new standalone HTML file.
    #[arg(long, required_unless_present = "write_guide")]
    output: Option<PathBuf>,
}

fn select(data: &Value, selector: &str) -> Result<Value> {
    let mut found = None;
    for flow in data["workflows"].as_array().unwrap() {
        let id = flow["id"].as_str().unwrap();
        for node in flow["nodes"].as_array().unwrap() {
            let name = node["name"].as_str().unwrap();
            if name == selector || format!("{id}/{name}") == selector {
                ensure!(
                    found.is_none(),
                    "ambiguous state {selector}, use WORKFLOW/STATE"
                );
                found = Some(json!({"workflow":id, "name":name}));
            }
        }
    }
    found.with_context(|| format!("unknown state {selector}"))
}

impl Workflow {
    pub(crate) fn render(&self) -> Result<()> {
        let mut data = if let Some(path) = &self.recording {
            inspector::data(path)?
        } else {
            takt::data(&self.documents, self.report.as_deref())?
        };
        if let Some(path) = &self.write_guide {
            return explanation::write(&data, path);
        }
        ensure!(
            self.tab != "timeline" || self.recording.is_some() || self.report.is_some(),
            "timeline needs --report or --recording"
        );
        ensure!(
            !matches!(self.tab.as_str(), "instructions" | "history") || self.recording.is_some(),
            "recorded history and costs require --recording"
        );
        data["initialTab"] = json!(self.tab);
        explanation::apply(&mut data, self.guide.as_deref())?;
        if let Some(selector) = &self.focus {
            data["focus"] = select(&data, selector)?;
        }
        let mut links = vec![];
        for spec in &self.connect {
            let (selector, to) = spec
                .split_once('=')
                .context("use --connect WORKFLOW/STATE=OTHER_WORKFLOW")?;
            let mut link = select(&data, selector)?;
            ensure!(
                data["workflows"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|f| f["id"] == to),
                "no document for workflow {to}"
            );
            link["to"] = json!(to);
            links.push(link);
        }
        data["links"] = json!(links);
        save(
            self.output.as_deref().context("missing --output")?,
            "Takt workflow",
            data,
            include_str!("takt.js"),
            include_str!("takt.css"),
        )
    }
}

#[derive(Args)]
pub(crate) struct Profile {
    /// RSX Profiler trace, summary or cdk-rsx profile symbolize output (JSON or gzip).
    capture: PathBuf,
    /// Read a whole-system .icprofile or RSX Profiler rounds export.
    #[arg(long, conflicts_with = "baseline")]
    system: bool,
    /// Choose the initial view. System captures support overview, components and rounds.
    #[arg(long, value_parser = ["compute", "executions", "memory", "functions", "compare", "overview", "components", "rounds"])]
    tab: Option<String>,
    /// Another capture of the same kind for side-by-side inspection.
    #[arg(long)]
    baseline: Option<PathBuf>,
    /// Select an execution or a round by position in the displayed list, starting at 1.
    #[arg(long)]
    focus: Option<usize>,
    /// Write a new standalone HTML file.
    #[arg(long)]
    output: PathBuf,
}

impl Profile {
    pub(crate) fn render(&self) -> Result<()> {
        if self.system {
            let mut data = system::data(&self.capture)?;
            let rounds = data["rounds"].as_array().context("missing rounds")?;
            let overview = !data["elapsedNs"].is_null();
            let tab = self
                .tab
                .as_deref()
                .unwrap_or(if overview { "overview" } else { "rounds" });
            ensure!(
                (matches!(tab, "overview" | "components") && overview)
                    || (tab == "rounds" && !rounds.is_empty()),
                "select an available whole-system view (overview, components or rounds)"
            );
            if let Some(focus) = self.focus {
                ensure!(
                    tab == "rounds" && (1..=rounds.len()).contains(&focus),
                    "use --tab rounds --focus N with a retained row, starting at 1"
                );
                data["focus"] = json!(focus - 1);
            }
            data["initialTab"] = json!(tab);
            return save(
                &self.output,
                "RSX system profile",
                data,
                include_str!("system.js"),
                concat!(include_str!("profile.css"), include_str!("system.css")),
            );
        }
        let current = profile::data(&self.capture)?;
        let tab = self.tab.as_deref().unwrap_or("compute");
        ensure!(
            !matches!(tab, "overview" | "components" | "rounds"),
            "use --system for whole-system views"
        );
        ensure!(
            tab != "functions"
                || current["functions"]
                    .as_array()
                    .is_some_and(|f| !f.is_empty()),
            "functions needs a summary or symbolized export with attributed functions"
        );
        ensure!(
            tab != "compare" || self.baseline.is_some(),
            "compare needs --baseline"
        );
        let focus = self.focus.unwrap_or(1);
        ensure!(
            (1..=current["captures"].as_array().unwrap().len()).contains(&focus),
            "choose an execution within the displayed list"
        );
        let baseline = self.baseline.as_deref().map(profile::data).transpose()?;
        if let Some(other) = &baseline {
            ensure!(
                current["kind"] == other["kind"],
                "compare captures of the same kind"
            );
        }
        save(
            &self.output,
            "RSX Profiler",
            json!({"current":current,"baseline":baseline,"focus":focus - 1, "initialTab":tab}),
            include_str!("profile.js"),
            include_str!("profile.css"),
        )
    }
}

fn save(output: &Path, title: &str, data: Value, script: &str, css: &str) -> Result<()> {
    let dir = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    // JSON in a script data block must never contain a literal closing script tag.
    let encoded = serde_json::to_string(&data)?.replace('<', "\\u003c");
    writeln!(
        file,
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title><style>{}{css}</style></head>
<body><main id="root"></main><noscript>Enable JavaScript to inspect this local snapshot.</noscript>
<script type="application/json" id="snapshot">{encoded}</script>
<script>"use strict";{}
{script}</script></body></html>"#,
        include_str!("style.css"),
        include_str!("shared.js")
    )?;
    file.persist_noclobber(output)
        .with_context(|| format!("write a new HTML file at {}", output.display()))?;
    println!("{}", output.canonicalize()?.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_keeps_labels_as_data_and_preserves_existing_files() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("view.html");
        let data = json!({"label": "</ScRiPt><b>user & text</b>"});
        save(&path, "test", data.clone(), "", "")?;
        let page = std::fs::read_to_string(&path)?;
        assert!(!page.contains("</ScRiPt>"));
        let raw = page
            .split_once(r#"id="snapshot">"#)
            .unwrap()
            .1
            .split_once("</script>")
            .unwrap()
            .0;
        assert_eq!(serde_json::from_str::<Value>(raw)?, data);
        assert!(save(&path, "test", Value::Null, "", "").is_err());
        assert_eq!(std::fs::read_to_string(path)?, page);
        Ok(())
    }

    #[test]
    fn repeated_state_names_require_a_workflow() {
        let data = json!({"workflows":[{"id":"desk","nodes":[{"name":"Book"}]},
            {"id":"vault","nodes":[{"name":"Book"}]}]});
        assert!(select(&data, "Hold").is_err());
        assert!(select(&data, "Book").is_err());
        assert_eq!(select(&data, "vault/Book").unwrap()["workflow"], "vault");
    }
}
