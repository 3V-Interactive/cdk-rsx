//! Finite observations of a fresh installation. The app maps its Wire fields
//! to a fixed schedule. It cannot provide a successful test report as input.
pub(super) mod law;
mod owner;

use super::{Options, array, field, inputs};
use crate::{compat, preflight, receipt};
use anyhow::{Context, Result, bail, ensure};
use receipt::FileRecord;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    env, fs,
    os::unix::{fs::symlink, process::CommandExt},
    path::Path,
    process::{Command, ExitCode, Stdio},
    thread,
    time::{Duration, Instant},
};

pub(super) fn binary() -> Result<FileRecord> {
    let path = env::var_os("POCKET_IC_BIN").context("set POCKET_IC_BIN for an installed check")?;
    receipt::record(Path::new(&path))
}

fn validate_test(
    report: &Value,
    manifest: &FileRecord,
    scenario: &FileRecord,
    binary: &FileRecord,
    wasm: &str,
) -> Result<()> {
    let ticks = &report["ticks"];
    let submitted = ticks["submitted"].as_u64().context("missing tick count")?;
    let asynchronous = ticks["asynchronous"]
        .as_u64()
        .context("missing asynchronous tick count")?;
    ensure!(
        report["status"] == "PASS"
            && report["assertionsPassed"] == true
            && report["artifact"] == json!(manifest)
            && report["scenario"] == json!(scenario)
            && report["pocketIc"] == json!(binary)
            && report["installedWasmSha256"] == wasm
            && submitted > 0
            && asynchronous <= submitted
            && ticks["completed"] == asynchronous,
        "fresh test did not confirm the selected image, scenario, PocketIC binary and completed ticks"
    );
    Ok(())
}

/// Use the same CLI and generated clients as a normal fresh-install test.
/// The separate child process group includes the runner and its private PocketIC.
pub(super) fn test(
    build: &inputs::Build,
    scenario: &FileRecord,
    binary: &FileRecord,
    out: &Path,
    timeout: u64,
) -> Result<Value> {
    run_test(build, scenario, binary, out, timeout)?;
    compat::load_document(&out.join("observations.json"))
}

pub(super) fn run_test(
    build: &inputs::Build,
    scenario: &FileRecord,
    binary: &FileRecord,
    out: &Path,
    timeout: u64,
) -> Result<Value> {
    let manifest = &build.completed.manifest_record;
    let report = out.join("installed-test.json");
    let observations = out.join("observations.json");
    ensure!(
        !report.exists() && !observations.exists(),
        "use a fresh installation directory"
    );
    let log = fs::File::create(out.join("installed.log"))?;
    let mut child = Command::new(env::current_exe()?)
        .arg("test")
        .arg("--artifact")
        .arg(&manifest.path)
        .arg("--scenario")
        .arg(&scenario.path)
        .arg("--pocket-ic")
        .arg(&binary.path)
        .arg("--output")
        .arg(&report)
        .env("CDK_RSX_OBSERVATIONS", &observations)
        .env_remove("NODE_OPTIONS")
        .stdin(Stdio::null())
        .stderr(log.try_clone()?)
        .stdout(log)
        .process_group(0)
        .spawn()
        .context("start cdk-rsx test")?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            ensure!(
                status.success(),
                "fresh installation failed, see installed.log and installed-test.json"
            );
            break;
        }
        if start.elapsed() >= Duration::from_secs(timeout) {
            // SAFETY: this live, unreaped child leads a new private process group.
            unsafe { libc::killpg(child.id() as libc::pid_t, libc::SIGKILL) };
            child.wait()?;
            bail!("fresh installation exceeded {timeout} seconds");
        }
        thread::sleep(Duration::from_millis(40));
    }
    let result = compat::load_document(&report)?;
    validate_test(
        &result,
        manifest,
        scenario,
        binary,
        &build.completed.output("wasm")?.sha256,
    )?;
    ensure!(
        receipt::record(&scenario.path)? == *scenario && receipt::record(&binary.path)? == *binary,
        "installed check inputs changed during execution"
    );
    Ok(result)
}

const LEDGER: &[(&str, &str, usize)] = &[
    ("guest", "cancel", 0),
    ("primary", "cancel", 0),
    ("alternate", "cancel", 0),
    ("guest", "issue", 0),
    ("primary", "issue", 0),
    ("alternate", "issue", 1),
    ("guest", "issue", 0),
    ("primary", "issue", 0),
    ("alternate", "issue", 0),
    ("guest", "cancel", 0),
    ("alternate", "cancel", 0),
    ("primary", "cancel", 1),
    ("guest", "issue", 0),
    ("guest", "cancel", 0),
    ("primary", "issue", 0),
    ("primary", "cancel", 0),
    ("alternate", "issue", 0),
    ("alternate", "cancel", 0),
];
const TIMER: &[(&str, &str, usize)] = &[
    ("primary", "compete", 1),
    ("controller", "approve", 0),
    ("controller", "late", 1),
    ("controller", "expiry", 1),
];

struct Profile {
    schedule: &'static [(&'static str, &'static str, usize)],
    claims: &'static [&'static str],
}

fn profile(spec: &Value) -> Result<Profile> {
    let (schedule, claims, keys): (_, &[_], &[_]) = match field(spec, "kind")? {
        "append-once" => {
            let keys = array(spec, "keys")?;
            ensure!(
                keys.len() == 2
                    && keys.iter().all(|v| v
                        .as_str()
                        .is_some_and(|s| s.parse::<u64>().is_ok_and(|n| n.to_string() == s)))
                    && keys[0] != keys[1],
                "supply two distinct keys as decimal u64 strings"
            );
            for (name, required) in [
                ("event", &["$key", "$operation", "$actor"][..]),
                ("row", &["$actor", "$value", "$index", "$cancellation"][..]),
                ("cancellation", &["$actor", "$value", "$index"][..]),
            ] {
                let fields = spec[name]
                    .as_object()
                    .context("missing Wire field mapping")?;
                ensure!(
                    required
                        .iter()
                        .all(|key| fields.values().filter(|v| *v == key).count() == 1),
                    "{name} must include {required:?}"
                );
            }
            ensure!(
                field(&spec["issue"], "tag")? != field(&spec["cancel"], "tag")?,
                "distinct issue and cancel operations required"
            );
            for method in ["submit", "history", "projection", "eventType"] {
                field(spec, method)?;
            }
            (
                LEDGER,
                &[
                    "ReducerDecision",
                    "SingleMatchingEvent",
                    "NoRepeatCancellation",
                    "RefusalUnchanged",
                    "RetainedProjection",
                ],
                &[
                    "kind",
                    "args",
                    "keys",
                    "submit",
                    "projection",
                    "history",
                    "eventType",
                    "event",
                    "row",
                    "cancellation",
                    "issue",
                    "cancel",
                ],
            )
        }
        "deadline" => {
            let slots = array(spec, "slots")?;
            ensure!(
                slots.len() == 2
                    && slots[0] != slots[1]
                    && slots.iter().all(|s| s.as_u64().is_some_and(|n| n <= 255)),
                "supply two distinct slot indices"
            );
            for method in ["reserve", "approve", "ticket", "occupants", "timer"] {
                field(spec, method)?;
            }
            (
                TIMER,
                &[
                    "ExclusiveReservation",
                    "EarlyApproval",
                    "DeadlineGuard",
                    "TimeoutRelease",
                ],
                &[
                    "kind",
                    "args",
                    "slots",
                    "reserve",
                    "approve",
                    "ticket",
                    "occupants",
                    "timer",
                ],
            )
        }
        "owner" => {
            return Ok(Profile {
                schedule: &[],
                claims: &[],
            });
        }
        other => {
            bail!("unsupported installed scenario {other:?}, use owner, append-once or deadline")
        }
    };
    for key in spec.as_object().unwrap().keys() {
        ensure!(
            keys.contains(&key.as_str()),
            "unsupported installed scenario field {key}"
        );
    }
    Ok(Profile { schedule, claims })
}

// Keep the app's package-lock and installed Node dependencies in the check.
// Cargo's source snapshot deliberately excludes node_modules.
pub(super) fn host(dir: &Path) -> Result<Value> {
    let node = Command::new("node")
        .env_remove("NODE_OPTIONS")
        .args(["-p", "process.execPath"])
        .output()
        .context("resolve Node.js")?;
    ensure!(node.status.success(), "cannot resolve Node.js");
    let node = receipt::record(Path::new(std::str::from_utf8(&node.stdout)?.trim()))?;
    let modules = dir
        .join("node_modules")
        .canonicalize()
        .context("run npm ci --ignore-scripts beside the installed scenario")?;
    let mut files = BTreeMap::new();
    for entry in walkdir::WalkDir::new(&modules) {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            files.insert(
                path.strip_prefix(&modules)?.to_owned(),
                receipt::record(path)?.sha256,
            );
        } else if entry.path_is_symlink() {
            ensure!(
                path.canonicalize()? == modules,
                "unsupported dependency directory link {}",
                path.display()
            );
        }
    }
    ensure!(!files.is_empty(), "empty node_modules");
    Ok(
        json!({"node":node,"dependenciesSha256":receipt::hash_bytes(&compat::canonical_bytes(&json!(files)))}),
    )
}

fn driver(profile: &Profile, spec: &Value) -> Result<String> {
    // JSON.parse preserves object keys and prevents any source interpolation.
    Ok(format!(
        "{}\n{}\nconst spec = JSON.parse({});\nconst schedule = {};\n",
        include_str!("installed.mjs"),
        if spec["kind"] == "owner" {
            include_str!("installed/owner.mjs")
        } else {
            ""
        },
        serde_json::to_string(&spec.to_string())?,
        serde_json::to_string(profile.schedule)?
    ))
}

fn actor(role: &str) -> &'static str {
    // Principal.selfAuthenticating([1]), [11], [22] and the anonymous principal.
    match role {
        "controller" => "2syes-usqll-dfpna-aiuxj-milj3-czoql-2wr3g-oy5nk-f6fvk-wvej2-mae",
        "primary" => "xjfxn-sdn7v-35kn3-shpt7-357bn-nqgyl-x7ijr-2a2c5-gre6i-qcox2-4ae",
        "alternate" => "ery6v-ellti-56ne2-l4fik-dvrsi-gc2hl-qjpiq-cfkie-556rf-kbcbe-rae",
        "guest" => "2vxsx-fae",
        _ => unreachable!(),
    }
}

fn evaluate(profile: &Profile, trace: &Value, wasm: &str) -> Result<Vec<Value>> {
    let steps = array(trace, "steps")?;
    ensure!(
        trace["wasmSha256"] == wasm
            && !field(trace, "canister")?.is_empty()
            && steps.len() == profile.schedule.len(),
        "unexpected installed image or incomplete schedule"
    );
    let mut results = Comparisons::default();
    // The model advances on allowed operations regardless of the actual
    // replies. An erroneous refusal cannot silently narrow later coverage.
    let mut issued = [false; 2];
    let mut cancelled = [false; 2];
    for (i, (step, action)) in steps.iter().zip(profile.schedule).enumerate() {
        let n = i + 1;
        ensure!(
            step["action"] == json!(action) && step["actor"] == actor(action.0),
            "unexpected actor or action at checkpoint {n}"
        );
        let mut compare =
            |name, expected: &Value, actual: &Value| results.compare(n, name, expected, actual);
        let checks = &step["checks"];
        let required = if profile.schedule == LEDGER {
            let reply = &step["request"]["reply"];
            ensure!(
                reply.get("ok").is_some() != reply.get("err").is_some(),
                "invalid reply at checkpoint {n}"
            );
            let (role, operation, key) = *action;
            let accepted = reply.get("ok").is_some();
            let issue = operation == "issue";
            let allowed = role != "guest" && !cancelled[key] && issued[key] != issue;
            compare("ReducerDecision", &json!(allowed), &json!(accepted));
            if !issue && cancelled[key] {
                compare("NoRepeatCancellation", &json!(false), &json!(accepted));
            }
            if allowed {
                issued[key] = true;
                cancelled[key] = !issue;
            }
            vec![
                "RetainedProjection",
                if accepted {
                    "SingleMatchingEvent"
                } else {
                    "RefusalUnchanged"
                },
            ]
        } else {
            vec![profile.claims[i]]
        };
        ensure!(
            checks
                .as_object()
                .is_some_and(|m| m.len() == required.len()),
            "unexpected checks at checkpoint {n}"
        );
        for name in required {
            let [expected, actual] = array(checks, name)? else {
                bail!("incomplete {name} comparison at checkpoint {n}")
            };
            ensure!(
                !expected.is_null() && !actual.is_null(),
                "missing value at checkpoint {n}"
            );
            compare(name, expected, actual);
        }
    }
    Ok(results.claims(profile.claims))
}

#[derive(Default)]
struct Comparisons {
    counts: BTreeMap<&'static str, usize>,
    failures: BTreeMap<&'static str, Value>,
}

impl Comparisons {
    fn compare(&mut self, step: usize, name: &'static str, expected: &Value, actual: &Value) {
        *self.counts.entry(name).or_default() += 1;
        if actual != expected {
            self.failures
                .entry(name)
                .or_insert_with(|| json!({"step":step,"expected":expected,"actual":actual}));
        }
    }

    fn claims(&self, names: &[&str]) -> Vec<Value> {
        names
            .iter()
            .map(|name| {
                let count = self.counts.get(name).copied().unwrap_or_default();
                let failure = self.failures.get(name);
                let status = if failure.is_some() {
                    "refuted"
                } else if count > 0 {
                    "conditional"
                } else {
                    "unresolved"
                };
                json!({"id":name,"name":name, "status":status,
                "observationStatus":if status == "conditional" {"bounded"} else {status},
                "scope":"installed", "observations":count, "firstFailure":failure,
                "assumptions":["adapter","installation"]})
            })
            .collect()
    }
}

pub(super) fn run(
    options: &Options,
    scenario: &Path,
    build: &inputs::Build,
    out: &Path,
    previous: Option<Value>,
) -> Result<ExitCode> {
    let source = build.source(scenario)?;
    let dir = source.path.parent().context("missing scenario parent")?;
    let manifest = &build.completed.manifest;
    let canonical = &manifest["canonicalBuild"];
    let wasm = &build.completed.output("wasm")?.sha256;
    let mut inputs = json!({
        "proofTarget":options.target,
        "build":{"manifest":build.completed.manifest_record,"package":manifest["package"],"compiler":manifest["compiler"],
            "target":canonical["target"],"features":canonical["features"],"cliSha256":canonical["wasm_tool_sha256"],
            "sourceClosureSha256":receipt::hash_bytes(&compat::canonical_bytes(&manifest["sources"])),
            "buildContext":canonical["compatibility"]["context"],"sdkPackages":canonical["compatibility"]["sdk_packages"],
            "wasmSha256":wasm},
        "scenario":source,"timeoutSeconds":options.timeout,"sdkProofInputs":inputs::export(out)?,
    });
    let mut observations = Value::Null;
    let mut names = Vec::new();
    let mut attempt = || -> Result<Vec<Value>> {
        let spec = compat::parse_document(&preflight::verified_bytes(source)?)?;
        let profile = profile(&spec)?;
        if spec["kind"] == "owner" {
            let image = preflight::verified_bytes(build.completed.output("wasm")?)?;
            inputs["writers"] = owner::inventory(&image)?;
            names = owner::validate(&spec, &mut inputs["writers"])?;
        } else {
            names.extend(profile.claims.iter().copied());
        }
        if options.owner_law.is_some() {
            ensure!(
                spec["kind"] == "owner",
                "--owner-law requires the owner profile"
            );
            inputs["ownerLaw"] = law::binding(options, build, out)?;
        }
        let binary = binary()?;
        let script = driver(&profile, &spec)?;
        fs::write(out.join("installed.mjs"), &script)?;
        let runner = receipt::record(&out.join("installed.mjs"))?;
        inputs["driverSha256"] = json!(runner.sha256);
        inputs["pocketIc"] = json!(binary);
        inputs["node"] = host(dir)?;
        inputs["packageLock"] = json!(build.source(&dir.join("package-lock.json"))?);
        if let Some(old) = &previous {
            let prior = options
                .check
                .as_deref()
                .and_then(Path::parent)
                .context("missing proof directory")?;
            inputs::verify_export(prior)?;
            if options.owner_law.is_some() {
                ensure!(
                    inputs::hashes(&prior.join("owner-model"))? == old["ownerLaw"]["generated"],
                    "stale installed owner model"
                );
            }
            let old_runner = receipt::record(&prior.join("installed.mjs"))?;
            ensure!(
                old["inputs"] == inputs && old_runner.sha256 == runner.sha256,
                "stale installed proof inputs"
            );
            validate_test(
                &compat::load_document(&prior.join("installed-test.json"))?,
                &build.completed.manifest_record,
                &old_runner,
                &binary,
                wasm,
            )?;
            ensure!(
                compat::load_document(&prior.join("observations.json"))? == old["observations"],
                "stale installed observations"
            );
        }
        // Resolve the generated runner against the same dependencies as the
        // app's own local tests. Leave no generated file in its source tree.
        let modules = out.join("node_modules");
        symlink(dir.join("node_modules"), &modules)?;
        let result = test(build, &runner, &binary, out, options.timeout);
        fs::remove_file(modules)?;
        observations = result?;
        ensure!(
            inputs["node"] == host(dir)?,
            "Node.js or its installed dependencies changed during execution"
        );
        if spec["kind"] == "owner" {
            owner::evaluate(&spec, &names, &observations, wasm)
        } else {
            evaluate(&profile, &observations, wasm)
        }
    };
    let (mut claims, mut unsupported) = match attempt() {
        Ok(claims) => (claims, vec![]),
        Err(error) => {
            let reason = format!("{error:#}");
            eprintln!("unresolved installed scenario  {reason}");
            let unresolved = names
                .iter()
                .map(|name| {
                    json!({"id":name,"name":name,"status":"unresolved",
                "scope":"installed","assumptions":["adapter","installation"]})
                })
                .collect();
            (unresolved, vec![reason])
        }
    };
    let mut law_report = Value::Null;
    if options.owner_law.is_some() && unsupported.is_empty() {
        let spec = compat::parse_document(&preflight::verified_bytes(source)?)?;
        match law::check(
            &spec,
            &observations,
            &inputs["ownerLaw"],
            out,
            options.timeout,
        ) {
            Ok((claim, report)) => {
                claims.push(claim);
                law_report = report;
            }
            Err(error) => {
                eprintln!("unresolved owner law  {error:#}");
                unsupported.push(format!("{error:#}"));
                claims.push(
                    json!({"name":"OwnerLaw","id":"OwnerLaw","status":"unresolved",
                    "scope":"installed","assumptions":["adapter","installation","law"]}),
                );
            }
        }
        names.push("OwnerLaw");
    }
    inputs::verify_export(out)?;
    build.verify()?;
    let checked = !claims.is_empty() && claims.iter().all(|claim| claim["status"] == "conditional");
    let status = if claims.iter().any(|claim| claim["status"] == "refuted") {
        "refuted"
    } else if checked {
        "conditional"
    } else {
        "unresolved"
    };
    let mut assumptions = json!([
        {"id":"adapter","owner":"application","claims":names,"status":"conditional",
         "justification":"The selected Wire methods, roles and field mappings must faithfully expose committed application state."},
        {"id":"installation","owner":"SDK","claims":names,"status":"conditional",
         "justification":"The selected PocketIC, Node dependencies and generated clients must represent these calls accurately."},
        {"id":"coverage","owner":"application","claims":["implementation"],"status":"unresolved",
         "justification":"Other inputs, histories, deployments and schedules are outside this finite installation."}
    ]);
    if inputs.get("writers").is_some() {
        assumptions[0]["justification"] = json!(
            "The application's expected decisions, patches and events are the oracle. The selected queries must faithfully expose committed state."
        );
        assumptions[2]["justification"] = json!(
            "The writer inventory covers exported updates only. Excluded methods, callbacks, timers, upgrades, unobserved state and other inputs or schedules remain unresolved."
        );
    }
    if options.owner_law.is_some() {
        assumptions.as_array_mut().unwrap().push(json!({"id":"law","owner":"application",
            "claims":["OwnerLaw"],"status":"conditional",
            "justification":"The independent Initial and Step predicates must express the intended rule. Only the observed calls and lost-write controls are checked."}));
    }
    let report = json!({"schema":"cdk-rsx-app-proof-v2", "ownerLaw":law_report,"scope":"installed","inputs":inputs,"claims":claims,
        "observations":observations,"assumptions":assumptions,"unsupported":unsupported,
        "status":status,"implementation":"unresolved","unconditional":false});
    let path = out.join("report.json");
    receipt::write_json(&path, &report)?;
    for claim in claims {
        println!(
            "{}  {}  {} installed comparisons",
            field(&claim, "name")?,
            field(&claim, "status")?,
            claim["observations"].as_u64().unwrap_or_default()
        );
        let failure = &claim["firstFailure"];
        if let Some(n) = failure["step"].as_u64() {
            if n == 0 {
                println!("  initial state");
            } else {
                let step = &observations["steps"][n as usize - 1];
                println!("  checkpoint {n}  {}  {}", step["action"], step["actor"]);
            }
            if options.explain {
                println!(
                    "  expected  {}  observed  {}",
                    failure["expected"], failure["actual"]
                );
            }
        }
    }
    if options.explain {
        if let Some(writers) = inputs.get("writers") {
            println!("  exported updates  {}", writers["updates"]);
            println!("  lifecycle  {}", writers["lifecycle"]);
            if let Some(excluded) = writers["excludedUpdates"].as_object() {
                for (method, reason) in excluded {
                    println!("  excluded  {method}  {reason}");
                }
            }
        }
        println!(
            "{}  Wasm {wasm}  canister {}",
            source.path.display(),
            observations["canister"]
        );
        for item in assumptions.as_array().unwrap() {
            println!(
                "{}  {}  {}",
                field(item, "owner")?,
                field(item, "justification")?,
                item["claims"]
            );
        }
    }
    println!(
        "{status}  {}  finite installed observations only",
        path.display()
    );
    if let Some(old) = previous {
        ensure!(
            old == report,
            "installed observations or claims differ from the fresh run"
        );
    }
    Ok(if checked && options.bounded {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_receipt_must_bind_all_inputs_and_finish_every_tick() {
        let file = |name: &str| FileRecord {
            path: name.into(),
            bytes: 42,
            sha256: name.into(),
        };
        let report = json!({"status":"PASS", "assertionsPassed":true, "artifact":file("image"),
            "scenario":file("driver"),"pocketIc":file("pic"),"installedWasmSha256":"wasm",
            "ticks":{"submitted":2,"asynchronous":1,"completed":1}});
        let check =
            |r: &Value| validate_test(r, &file("image"), &file("driver"), &file("pic"), "wasm");
        check(&report).unwrap();
        for name in [
            "status",
            "assertionsPassed",
            "installedWasmSha256",
            "scenario",
            "pocketIc",
            "artifact",
        ] {
            let mut changed = report.clone();
            changed[name] = Value::Null;
            assert!(check(&changed).is_err(), "{name}");
        }
        let mut unfinished = report;
        unfinished["ticks"]["completed"] = json!(0);
        assert!(check(&unfinished).is_err());
    }

    #[test]
    fn no_missing_actors_steps_or_timer_comparisons() {
        let mut spec = json!({"kind":"deadline","slots":[0,1],"approve":"approve","reserve":"hold",
            "ticket":"ticket","occupants":"owners","timer":"timer"});
        let profile = profile(&spec).unwrap();
        let steps:Vec<_>=TIMER.iter().zip(profile.claims).map(|(action,name)| {
            json!({"actor":actor(action.0),"action":action,"checks":{*name:[["ok"],["ok"]]}})
        }).collect();
        let mut trace = json!({"canister":"id","wasmSha256":"image","steps":steps});
        let check = |t: &Value| evaluate(&profile, t, "image");
        assert!(
            check(&trace)
                .unwrap()
                .iter()
                .all(|c| c["observationStatus"] == "bounded")
        );
        trace["steps"][2]["checks"]["DeadlineGuard"][1] = json!(["accepted"]);
        let failed = &check(&trace).unwrap()[2];
        assert_eq!(failed["status"], "refuted");
        assert_eq!(failed["firstFailure"]["step"], 3);
        for name in ["checks", "actor", "action"] {
            let mut changed = trace.clone();
            changed["steps"][0][name] = Value::Null;
            assert!(check(&changed).is_err(), "{name}");
        }
        trace["steps"].as_array_mut().unwrap().pop();
        assert!(check(&trace).is_err());
        spec["slots"] = json!([1, 1]);
        assert!(super::profile(&spec).is_err());
    }

    #[test]
    fn reducer_decisions_are_independent_of_the_measured_replies() {
        let profile = Profile {
            schedule: LEDGER,
            claims: &[
                "ReducerDecision",
                "NoRepeatCancellation",
                "SingleMatchingEvent",
                "RefusalUnchanged",
                "RetainedProjection",
            ],
        };
        let steps: Vec<_> = LEDGER
            .iter()
            .enumerate()
            .map(|(i, action)| {
                let accepted = matches!(i + 1, 5 | 6 | 11 | 12);
                let name = if accepted {
                    "SingleMatchingEvent"
                } else {
                    "RefusalUnchanged"
                };
                let reply = if accepted {
                    json!({"ok":"0"})
                } else {
                    json!({"err":"Denied"})
                };
                json!({"action":action,"actor":actor(action.0),"request":{"reply":reply},
                "checks":{name:[["same"],["same"]],"RetainedProjection":[[],[]]}})
            })
            .collect();
        let mut trace = json!({"canister":"id","wasmSha256":"image","steps":steps});
        let check = |t: &Value| evaluate(&profile, t, "image").unwrap();
        assert!(
            check(&trace)
                .iter()
                .all(|c| c["observationStatus"] == "bounded")
        );
        trace["steps"][0]["checks"]["RefusalUnchanged"][1] = json!(["appended"]);
        trace["steps"][4]["checks"]["SingleMatchingEvent"][1] = json!(["wrong key"]);
        trace["steps"][4]["checks"]["RetainedProjection"][1] = json!(["wrong row"]);
        let duplicate = &mut trace["steps"][15];
        duplicate["request"]["reply"] = json!({"ok":"4"});
        duplicate["checks"]
            .as_object_mut()
            .unwrap()
            .remove("RefusalUnchanged");
        duplicate["checks"]["SingleMatchingEvent"] = json!([["matched"], ["matched"]]);
        let failed = check(&trace);
        assert!(failed.iter().all(|c| c["status"] == "refuted"));
        assert_eq!(failed[1]["firstFailure"]["step"], 16);
    }
}
