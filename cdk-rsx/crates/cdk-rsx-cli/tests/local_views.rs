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
