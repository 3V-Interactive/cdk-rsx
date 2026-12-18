use cdk_rsx_takt_generator::{build_workflows, workflow};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rustc-check-cfg=cfg(settlement_graph)");
    println!("cargo::rerun-if-env-changed=CDK_RSX_GRAPH_HELPER");
    if std::env::var_os("CDK_RSX_GRAPH_HELPER").is_some() {
        println!("cargo::rustc-cfg=settlement_graph");
    }
    build_workflows([workflow!("src/workflows/payout/payout.takt.json")])?;
    Ok(())
}
