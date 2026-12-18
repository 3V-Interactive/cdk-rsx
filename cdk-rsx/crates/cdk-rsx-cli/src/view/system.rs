//! IC system profiler v1 bundles and scheduler rounds query responses.
//! Exported bundles use absolute monotonic ns and integer counters. Queries
//! already use capture-relative ns and decimal strings.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, de::IgnoredAny};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

const COMPONENTS: usize = 128;
const SPANS_PER_COMPONENT: usize = 128;
const ROUNDS: usize = 512;
const WORKERS_PER_ROUND: usize = 64;
type Notes = BTreeSet<&'static str>;

// Skip the dictionary, metadata, attributes, process identities, raw samples
// and observer batches. A batch's bounds are not a continuous wall interval.
#[derive(Deserialize)]
struct Export {
    schema_version: u32,
    format: Option<String>,
    run: Option<Run>,
    rounds: Option<Value>,
}

#[derive(Deserialize)]
struct Run {
    config: Config,
    status: String,
    start_ns: u64,
    end_ns: Option<u64>,
    last_event_ns: Option<u64>,
    baseline: Sample,
    last: Sample,
    sample_peak_pss: Option<u64>,
    sample_peak_rss: Option<u64>,
    sample_count: Option<u64>,
    event_count: u64,
    dropped_events: u64,
    dropped_samples: Option<u64>,
    transport_dropped: Option<u64>,
    boundary_crossing_scopes: Option<u64>,
    counter_resets: Option<u64>,
    aggregates: BTreeMap<String, Aggregate>,
    events: Vec<Event>,
    rounds: Option<Value>,
}

#[derive(Deserialize)]
struct Config {
    backend: String,
}

#[derive(Deserialize)]
struct Event {
    component_id: String,
    start_ns: u64,
    end_ns: u64,
    kind: String,
}

#[derive(Deserialize)]
struct Aggregate {
    count: u64,
    exclusive_cpu_ns: u64,
    wall_ns: u64,
}

#[derive(Deserialize)]
struct Sample {
    time_ns: u64,
    processes: Vec<IgnoredAny>,
    errors: Vec<String>,
    user_ns: Option<u64>,
    system_ns: Option<u64>,
    cgroup_cpu_ns: Option<u64>,
    read_bytes: Option<u64>,
    write_bytes: Option<u64>,
    cgroup_read_bytes: Option<u64>,
    cgroup_write_bytes: Option<u64>,
}

impl Sample {
    fn has_cpu(&self) -> bool {
        !self.processes.is_empty()
            && !self.errors.iter().any(|e| {
                matches!(
                    e.as_str(),
                    "proc_tree_snapshot_skew" | "configured_root_missing_or_pid_reused"
                )
            })
    }
}

fn delta(first: Option<u64>, last: Option<u64>) -> Option<u64> {
    last?.checked_sub(first?)
}

fn text<T: ToString>(n: Option<T>) -> Option<String> {
    n.map(|n| n.to_string())
}

fn storage(
    cgroup: (Option<u64>, Option<u64>),
    process: (Option<u64>, Option<u64>),
) -> Option<String> {
    let (a, b) = if cgroup.0.is_some() && cgroup.1.is_some() {
        cgroup
    } else {
        process
    };
    text(delta(a, b))
}

fn components(run: &Run, end: u64, notes: &mut Notes) -> Result<Vec<Value>> {
    let mut ranked: Vec<_> = run.aggregates.iter().collect();
    ranked.sort_by_key(|(_, a)| std::cmp::Reverse(a.exclusive_cpu_ns));
    if ranked.len() > COMPONENTS {
        notes.insert("Showing the 128 components with the highest exclusive CPU time.");
        ranked.truncate(COMPONENTS);
    }
    let mut lanes: BTreeMap<_, Vec<_>> = ranked
        .iter()
        .map(|(name, _)| (name.as_str(), vec![]))
        .collect();
    for event in &run.events {
        if event.kind != "scope" {
            continue;
        }
        let Some(lane) = lanes.get_mut(event.component_id.as_str()) else {
            continue;
        };
        ensure!(
            run.start_ns <= event.start_ns && event.start_ns <= event.end_ns && event.end_ns <= end,
            "scope outside the system capture window"
        );
        lane.push([event.start_ns - run.start_ns, event.end_ns - run.start_ns]);
    }
    let mut rows = vec![];
    for (name, a) in ranked {
        ensure!(
            name.starts_with("ic.")
                && name.len() <= 128
                && name.bytes().all(|c| c.is_ascii_lowercase()
                    || c.is_ascii_digit()
                    || matches!(c, b'.' | b'_')),
            "invalid system component name"
        );
        let mut spans = lanes.remove(name.as_str()).unwrap();
        spans.sort_unstable();
        if spans.len() > SPANS_PER_COMPONENT {
            notes.insert("The timeline samples up to 128 retained scopes per component. Component totals cover the full capture.");
            spans = (0..SPANS_PER_COMPONENT)
                .map(|i| spans[i * (spans.len() - 1) / (SPANS_PER_COMPONENT - 1)])
                .collect();
        }
        rows.push(
            json!({"name":name, "count":a.count.to_string(), "cpuNs":a.exclusive_cpu_ns.to_string(),
            "wallNs":a.wall_ns.to_string(), "spans":spans}),
        );
    }
    Ok(rows)
}

fn overview(run: &Run, notes: &mut Notes) -> Result<Value> {
    let (first, last) = (&run.baseline, &run.last);
    let end = run
        .end_ns
        .unwrap_or(last.time_ns.max(run.last_event_ns.unwrap_or(0)));
    let elapsed = end
        .checked_sub(run.start_ns)
        .context("invalid capture window")?;
    ensure!(
        elapsed < 1 << 53,
        "timeline exceeds exact browser time range"
    );
    let (cpu, source) = if let (Some(a), Some(b)) = (first.cgroup_cpu_ns, last.cgroup_cpu_ns) {
        (b.checked_sub(a), Some("cgroup"))
    } else if first.has_cpu() && last.has_cpu() {
        let cpu = delta(first.user_ns, last.user_ns)
            .zip(delta(first.system_ns, last.system_ns))
            .and_then(|(user, system)| user.checked_add(system));
        (cpu, Some("process tree"))
    } else {
        (None, None)
    };
    let rss = run
        .sample_peak_rss
        .filter(|_| !(first.processes.is_empty() && last.processes.is_empty()));
    let backend = match run.config.backend.as_str() {
        b @ ("pocketic" | "replica") => b,
        _ => "unknown",
    };
    let status = match run.status.as_str() {
        s @ ("running" | "stopped" | "incomplete") => s,
        _ => "unknown",
    };
    notes.insert("Host measurements may include shared work. The timeline shows retained completed scopes only. Component CPU is exclusive. Wall durations can overlap.");
    if status != "stopped" {
        notes.insert("This run was incomplete or still recording at export.");
    }
    if run.dropped_events != 0
        || run.transport_dropped != Some(0)
        || run.boundary_crossing_scopes != Some(0)
    {
        notes.insert("Event retention, transport loss or capture boundaries may hide work.");
    }
    if run.counter_resets != Some(0)
        || run.dropped_samples != Some(0)
        || !first.errors.is_empty()
        || !last.errors.is_empty()
    {
        notes.insert(
            "Sample loss, collector errors or counter resets may affect host observations.",
        );
    }
    Ok(json!({
        "backend":backend, "status":status, "elapsedNs":elapsed.to_string(), "cpuNs":text(cpu), "cpuSource":source,
        "peakRssBytes":text(rss), "peakPssBytes":text(run.sample_peak_pss),
        "readBytes":storage((first.cgroup_read_bytes,last.cgroup_read_bytes),(first.read_bytes,last.read_bytes)),
        "writeBytes":storage((first.cgroup_write_bytes,last.cgroup_write_bytes),(first.write_bytes,last.write_bytes)),
        "events":run.event_count.to_string(), "retained":run.events.len(), "dropped":run.dropped_events.to_string(),
        "transportDropped":text(run.transport_dropped), "samples":text(run.sample_count), "droppedSamples":text(run.dropped_samples),
        "components":components(run, end, notes)?
    }))
}

fn unsigned(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str()?.parse().ok())
}

fn signed(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_str()?.parse().ok())
}

fn count(v: &Value) -> Option<String> {
    text(unsigned(v))
}

fn difference(a: &Value, b: &Value) -> Option<u64> {
    u64::try_from(i128::from(signed(a)?) - i128::from(signed(b)?)).ok()
}

fn overhead(row: &Value) -> Option<u64> {
    unsigned(&row["execution_overhead_instructions"])?
        .checked_add(unsigned(&row["canister_overhead_instructions"])?)
}

fn workers(row: &Value, notes: &mut Notes) -> Vec<Value> {
    let mut rows = vec![];
    if row["details_omitted_by_query"] == true
        || row["details_complete"] == false
        || unsigned(&row["omitted_iterations"]) != Some(0)
    {
        notes.insert("Some round details were omitted by the recorder or query.");
    }
    for iteration in row["iterations"].as_array().into_iter().flatten() {
        if unsigned(&iteration["omitted_workers"]) != Some(0) {
            notes.insert("Worker detail may be incomplete.");
        }
        let start = difference(&row["initial_instructions"], &iteration["budget_before"]);
        for w in iteration["workers"].as_array().into_iter().flatten() {
            if rows.len() == WORKERS_PER_ROUND {
                notes.insert("Showing the first 64 worker entries per round. Round totals use all recorded work.");
                return rows;
            }
            rows.push(json!({
                "iteration":unsigned(&iteration["iteration"]).and_then(|n| u32::try_from(n).ok()),
                "worker":unsigned(&w["worker"]).and_then(|n| u32::try_from(n).ok()),
                "start":text(start), "consumed":text(difference(&w["initial_instructions"], &w["remaining_instructions"])),
                "guest":count(&w["guest_instructions"]), "dirty":count(&w["dirty_page_copy_instructions"]),
                "overhead":text(overhead(w))
            }));
        }
    }
    rows
}

fn rounds(store: &Value, origin: Option<u64>, view: &mut Value, notes: &mut Notes) -> Result<()> {
    let coverage = if origin.is_some() {
        store
    } else {
        &store["coverage"]
    };
    let rows = store["rows"]
        .as_array()
        .context("missing scheduler round rows")?;
    let total = unsigned(&store["pagination"]["total"]).unwrap_or(rows.len() as u64);
    view["roundCount"] = json!(total.to_string());
    view["droppedRounds"] = json!(count(&coverage["dropped_rounds"]));
    if total > rows.len() as u64 || rows.len() > ROUNDS {
        notes.insert(
            "Only the supplied page of rounds is available, limited to its first 512 rows.",
        );
    }
    if (origin.is_none() && coverage["status"] != "complete")
        || [
            "dropped_rounds",
            "rejected_rounds",
            "boundary_crossing_rounds",
        ]
        .iter()
        .any(|k| unsigned(&coverage[k]).is_some_and(|n| n > 0))
    {
        notes.insert("Scheduler round coverage is partial or unknown. Round retention is independent of event retention.");
    }
    notes.insert("Round counters are logical instructions. Each iteration charges its busiest worker plus finalization. Guest work sums workers. Heap delta is a logical scheduling measure.");
    let mut subnets = BTreeMap::new();
    let mut projected = vec![];
    for entry in rows.iter().take(ROUNDS) {
        let r = if origin.is_some() {
            &entry["snapshot"]
        } else {
            entry
        };
        let config_id = entry["config_id"]
            .as_str()
            .context("missing round configuration reference")?;
        let config = &store["configurations"][config_id];
        let subnet = r["subnet_id"].as_str().context("missing round subnet")?;
        let next = subnets.len() + 1;
        let alias = *subnets.entry(subnet).or_insert(next);
        let round = count(&r["round"]).context("missing round number")?;
        let initial = &r["initial_instructions"];
        let remaining = &r["remaining_instructions"];
        let charged =
            difference(initial, remaining).context("invalid scheduler instruction counters")?;
        let overhead =
            overhead(r).and_then(|v| v.checked_add(unsigned(&r["finalization_instructions"])?));
        let offset = |time| unsigned(time)?.checked_sub(origin.unwrap_or(0));
        if r["accounting_reconciles"] == false
            || unsigned(&r["global_budget_consumed"]).is_some_and(|v| v != charged)
        {
            notes.insert("Some round counters do not reconcile.");
        }
        projected.push(json!({
            "subnet":alias, "round":round, "startNs":text(offset(&r["start_ns"])), "endNs":text(offset(&r["end_ns"])),
            "charged":charged.to_string(), "nominal":count(&config["max_instructions_per_round"]),
            "initial":text(signed(initial)), "remaining":text(signed(remaining)),
            "guest":count(&r["guest_instructions"]), "overhead":text(overhead), "dirty":count(&r["dirty_page_copy_instructions"]),
            "slices":count(&r["slice_count"]), "completed":count(&r["completed_messages"]),
            "heapBytes":count(&r["heap_delta_bytes"]), "heapLimitBytes":count(&config["max_heap_delta_per_iteration_bytes"]),
            "workers":workers(r, notes)
        }));
    }
    view["rounds"] = Value::Array(projected);
    Ok(())
}

pub(super) fn data(path: &Path) -> Result<Value> {
    let export: Export = super::profile::read(path)?;
    ensure!(
        export.schema_version == 1,
        "expected IC system profiler schema version 1"
    );
    let mut notes = Notes::new();
    let mut view = match (export.format.as_deref(), export.run, export.rounds) {
        (Some("icprofile"), Some(run), None) => {
            let mut view = overview(&run, &mut notes)?;
            if let Some(store) = run.rounds {
                rounds(&store, Some(run.start_ns), &mut view, &mut notes)?;
            } else {
                notes.insert("No scheduler snapshots in this capture. Generic events cannot establish round budgets.");
                view["rounds"] = json!([]);
            }
            view
        }
        (None, None, Some(store)) => {
            let mut view = json!({"backend":"unknown","status":"query","components":[]});
            notes.insert("Only the supplied scheduler query is shown. Host resources and component spans require an exported bundle.");
            rounds(&store, None, &mut view, &mut notes)?;
            view
        }
        _ => anyhow::bail!("expected an .icprofile bundle or a scheduler rounds response"),
    };
    view["kind"] = json!("system");
    view["clock"] = json!("host_monotonic");
    view["notes"] = json!(notes);
    Ok(view)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::GzEncoder};

    fn bundle() -> Value {
        json!({
            "schema_version":1, "format":"icprofile","dictionary":{"private":true},
            "run":{
                "id":"private","config":{"backend":"pocketic","name":"private"},"status":"stopped",
                "start_ns":100, "end_ns":300, "sample_peak_rss":4096,
                "baseline":{"time_ns":100,"processes":[{"pid":"private"}],"errors":[],"user_ns":10,"system_ns":2,"write_bytes":4},
                "last":{"time_ns":300,"processes":[{}],"errors":[],"user_ns":17,"system_ns":5,"write_bytes":3},
                "event_count":4,"dropped_events":2,
                "events":[
                    {"kind":"scope","component_id":"ic.execution","start_ns":155,"end_ns":168,"attributes":{"payload":"private"}},
                    {"kind":"event","component_id":"ic.execution","start_ns":210,"end_ns":210}
                ],
                "aggregates":{"ic.execution":{"count":4,"exclusive_cpu_ns":23,"wall_ns":49}}
            }
        })
    }

    fn query() -> Value {
        json!({"schema_version":1,"run_id":"private","rounds":{
            "pagination":{"total":"2"},"coverage":{"status":"partial","dropped_rounds":"1"},
            "configurations":{"cfg":{"max_instructions_per_round":"100","max_heap_delta_per_iteration_bytes":"8"}},
            "rows":[{
                "round":"9007199254740993","subnet_id":"private","config_id":"cfg","start_ns":"11","end_ns":"16",
                "initial_instructions":"50","remaining_instructions":"-4","guest_instructions":"81",
                "execution_overhead_instructions":"2","canister_overhead_instructions":"3","finalization_instructions":"1",
                "iterations":[{"iteration":"1","budget_before":"42","workers":[{
                    "worker":"0","initial_instructions":"42","remaining_instructions":"-3",
                    "canisters":[{"canister_id":"private"}]
                }]}]
            }]
        }})
    }

    fn view(value: Value) -> Result<Value> {
        let file = tempfile::NamedTempFile::new()?;
        serde_json::to_writer(file.as_file(), &value)?;
        data(file.path())
    }

    #[test]
    fn bundle_uses_endpoint_deltas_and_keeps_scope_totals_separate_from_spans() -> Result<()> {
        let file = tempfile::NamedTempFile::new()?;
        let mut gz = GzEncoder::new(file.as_file(), Compression::fast());
        serde_json::to_writer(&mut gz, &bundle())?;
        gz.finish()?;
        let result = data(file.path())?;
        assert!(!result.to_string().contains("private"));
        assert_eq!(result["cpuNs"], "10");
        assert_eq!(result["elapsedNs"], "200");
        assert_eq!(result["dropped"], "2");
        assert!(result["writeBytes"].is_null());
        assert!(result["peakPssBytes"].is_null());
        assert_eq!(
            result["components"][0],
            json!({
                "name":"ic.execution","count":"4","cpuNs":"23","wallNs":"49","spans":[[55,68]]
            })
        );
        assert_eq!(result["rounds"], json!([]));
        Ok(())
    }

    #[test]
    fn round_query_and_bundle_preserve_logical_costs_and_relative_clocks() -> Result<()> {
        let mut source = query();
        let reply = view(source.clone())?;
        assert!(!reply.to_string().contains("private"));
        assert_eq!(reply["roundCount"], "2");
        assert_eq!(reply["droppedRounds"], "1");
        let row = &reply["rounds"][0];
        assert_eq!(row["round"], "9007199254740993");
        assert_eq!(row["remaining"], "-4");
        assert_eq!(row["charged"], "54");
        assert_eq!(row["guest"], "81");
        assert_eq!(row["overhead"], "6");
        assert_eq!(row["nominal"], "100");
        assert_eq!(row["workers"][0]["start"], "8");
        assert_eq!(row["workers"][0]["consumed"], "45");
        assert!(row["heapBytes"].is_null());
        let mut capture = bundle();
        let mut snapshot = source["rounds"]["rows"][0].take();
        snapshot["start_ns"] = json!(111);
        snapshot["end_ns"] = json!(116);
        capture["run"]["rounds"] = json!({
            "configurations":source["rounds"]["configurations"],
            "rows":[{"config_id":"cfg", "snapshot":snapshot}]
        });
        assert_eq!(view(capture)?["rounds"], reply["rounds"]);
        Ok(())
    }

    #[test]
    fn reject_invalid_windows_and_bound_the_timeline() -> Result<()> {
        let mut source = bundle();
        source["run"]["events"][0]["start_ns"] = json!(99);
        assert!(view(source).is_err());
        let mut source = bundle();
        let events: Vec<_> = (0..=SPANS_PER_COMPONENT).map(|i|
            json!({"kind":"scope","component_id":"ic.execution","start_ns":100+i,"end_ns":101+i})
        ).collect();
        source["run"]["events"] = json!(events);
        let result = view(source)?;
        let spans = result["components"][0]["spans"].as_array().unwrap();
        assert_eq!(spans.len(), SPANS_PER_COMPONENT);
        assert_eq!(spans.last(), Some(&json!([128, 129])));
        Ok(())
    }
}
