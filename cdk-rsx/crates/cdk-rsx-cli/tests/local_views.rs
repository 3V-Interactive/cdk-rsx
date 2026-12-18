//! Exercise the same offline commands available before a Rust app exists.
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn view(dir: &Path, args: &[&str], success: bool) -> anyhow::Result<()> {
    let output = Command::new(env!("CARGO_BIN_EXE_cdk-rsx"))
        .current_dir(dir)
        .env("CARGO_NET_OFFLINE", "true")
        .args(args)
        .output()?;
    assert_eq!(output.status.success(), success, "{args:?} {output:?}");
    Ok(())
}

fn snapshot(path: &Path) -> anyhow::Result<Value> {
    let html = fs::read_to_string(path)?;
    assert!(!html.contains("private-reply"));
    assert!(!html.contains("<script src="));
    let (_, payload) = html.split_once(r#"id="snapshot">"#).unwrap();
    Ok(serde_json::from_str(
        payload.split_once("</script>").unwrap().0,
    )?)
}

#[test]
fn design_and_recording_agree_on_branch_outcomes() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let source = json!({
        "FormatVersion":1, "Workflow":{"Id":"payment","Version":1}, "StartAt":"Fork",
        "States":{
            "Fork":{"Type":"Parallel","Branches":[{"StartAt":"Charge"},{"StartAt":"Denied"},
                {"StartAt":"Confirm"}],"Next":"Settle"},
            "Charge":{"Type":"Remote","Next":"Paid"}, "Paid":{"Type":"Succeed"},
            "Denied":{"Type":"Fail"}, "Confirm":{"Type":"AwaitEvent","End":true},
            "Settle":{"Type":"Succeed"}
        }
    });
    // The Inspector uses the same structural Join for failures and successes.
    // Both timer waits and event waits are reported as Wait.
    let capture = json!({
        "graph":{"workflowId":"payment","version":1,"start":0,
            "states":[
                {"id":0,"stableId":"Fork","label":"Fork","kind":{"Parallel":{"next":{"Next":5}}}},
                {"id":1,"stableId":"Charge","label":"Charge","execution":"Remote","kind":{"Task":{
                    "next":{"Next":2},"timeoutMillis":100,"safety":"Reconcile","onExhausted":"Pause","retry":[]}}},
                {"id":2,"stableId":"Paid","label":"Paid","kind":"Succeed"},
                {"id":3,"stableId":"Denied","label":"Denied","kind":{"Fail":null}},
                {"id":4,"stableId":"Confirm","label":"Confirm","kind":{"Wait":{"next":{"End":null}}}},
                {"id":5,"stableId":"Settle","label":"Settle","kind":"Succeed"}
            ],
            "edges":[
                {"from":0,"to":1,"kind":"Branch","label":"Charge","order":0},
                {"from":0,"to":3,"kind":"Branch","label":"Denied","order":1},
                {"from":0,"to":4,"kind":"Branch","label":"Confirm","order":2},
                {"from":0,"to":5,"kind":"Success","label":"Next","order":0},
                {"from":1,"to":2,"kind":"Success","label":"Next","order":0},
                {"from":1,"to":0,"kind":"Join","label":"Join","order":0},
                {"from":2,"to":0,"kind":"Join","label":"Join","order":0},
                {"from":3,"to":0,"kind":"Join","label":"Join","order":0},
                {"from":4,"to":0,"kind":"Join","label":"Join","order":0}
            ]},
        "execution":{"id":7,"workflowId":"payment","version":1,"status":"Failed",
            "createdAt":0,"updatedAt":1,"finishedAt":1,"activeVisitIds":[],"visits":[]}
    });
    fs::write(root.join("design"), source.to_string())?;
    fs::write(root.join("capture"), capture.to_string())?;
    view(
        root,
        &["takt", "view", "design", "--output", "source.html"],
        true,
    )?;
    view(
        root,
        &[
            "takt",
            "view",
            "--recording",
            "capture",
            "--output",
            "run.html",
        ],
        true,
    )?;
    for (file, recorded) in [("source.html", false), ("run.html", true)] {
        let data = snapshot(&root.join(file))?;
        let nodes = data["workflows"][0]["nodes"].as_array().unwrap();
        let node = |name| nodes.iter().find(|n| n["name"] == name).unwrap();
        for (name, outcome) in [
            ("Charge", "possibleFailure"),
            ("Paid", "success"),
            ("Denied", "failure"),
            ("Confirm", "success"),
        ] {
            let edge = node(name)["edges"].as_array().unwrap().last().unwrap();
            assert_eq!(edge["target"], "Fork");
            assert_eq!(edge["returnKind"], outcome);
        }
        let wait = node("Confirm")["explanation"]["what"].as_str().unwrap();
        assert!(wait.contains("matching event"));
        assert_eq!(wait.contains("deadline"), recorded);
    }
    Ok(())
}

#[test]
fn starters_explain_every_operation_and_focus_on_a_user_decision() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    for (app, workflow, step, title) in [
        ("takt", "permit", "Review", "Check the event requirements"),
        ("settlement", "payout", "Credit", "Pay the seller"),
    ] {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("templates")
            .join(app);
        let out = dir.path().join(format!("{app}.html"));
        view(
            &root,
            &[
                "takt",
                "view",
                &format!("src/workflows/{workflow}/{workflow}.takt.json"),
                "--guide",
                "workflow-guide.json",
                "--focus",
                step,
                "--output",
                out.to_str().unwrap(),
            ],
            true,
        )?;
        let data = snapshot(&out)?;
        assert_eq!(data["focus"]["name"], step);
        let nodes = data["workflows"][0]["nodes"].as_array().unwrap();
        let selected = nodes.iter().find(|node| node["name"] == step).unwrap();
        assert_eq!(selected["explanation"]["title"], title);
        for node in nodes {
            assert_eq!(node["explanation"]["author"], "agent");
            assert!(!node["explanation"]["what"].as_str().unwrap().is_empty());
        }
    }
    Ok(())
}

#[test]
fn connect_real_documents_and_reject_unresolved_links() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    for (id, name) in [("desk", "Book"), ("vault", "Credit")] {
        let doc = json!({"FormatVersion":1,"Workflow":{"Id":id,"Version":1},
            "StartAt":name,"States":{(name):{"Type":"Succeed","Input":"Receipt"}}});
        fs::write(root.join(id), doc.to_string())?;
    }
    let display = |link| {
        view(
            root,
            &[
                "takt",
                "view",
                "desk",
                "vault",
                "--connect",
                link,
                "--focus",
                "vault/Credit",
                "--output",
                "steps.html",
            ],
            link == "desk/Book=vault",
        )
    };
    display("desk/Book=unknown")?;
    display("desk/Unknown=vault")?;
    display("desk/Book=vault")?;
    let graph = snapshot(&root.join("steps.html"))?;
    assert_eq!(graph["focus"], json!({"workflow":"vault","name":"Credit"}));
    assert_eq!(
        graph["links"],
        json!([{"workflow":"desk","name":"Book","to":"vault"}])
    );
    Ok(())
}

#[test]
fn select_an_execution_and_compare_retained_counts_without_a_viewer() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let mut trace = json!({"format_version":2, "truncated":false, "dropped_instructions":"0",
        "dropped_executions":0,"executions":[
          {"function":"start","instructions":"2","outcome":"reply"},
          {"function":"finish","instructions":"3","outcome":"reply","message":"private-reply"}]});
    fs::write(root.join("after"), trace.to_string())?;
    trace["truncated"] = json!(true);
    fs::write(root.join("before"), trace.to_string())?;
    for (pos, ok) in [("0", false), ("3", false), ("2", true)] {
        view(
            root,
            &[
                "profile",
                "view",
                "after",
                "--focus",
                pos,
                "--baseline",
                "before",
                "--output",
                "profile.html",
            ],
            ok,
        )?;
    }
    let shown = snapshot(&root.join("profile.html"))?;
    assert_eq!(shown["focus"], 1);
    assert_eq!(shown["current"]["instructions"], "5");
    assert_ne!(shown["baseline"]["warnings"], json!([]));
    assert_eq!(shown["current"]["warnings"], json!([]));
    Ok(())
}
