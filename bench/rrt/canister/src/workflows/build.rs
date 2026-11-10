//! Compile workflow graphs against their selected frozen memory modules.
pub fn generate() -> Result<(), Box<dyn std::error::Error>> {
    use cdk_rsx_takt_generator::{build_workflows, workflow};
    build_workflows([
        workflow!("src/workflows/local/local.takt.json"),
        workflow!("src/workflows/parallel/parallel.takt.json"),
        workflow!("src/workflows/sequence/sequence.takt.json"),
        workflow!("src/workflows/scheduled/scheduled.takt.json"),
        workflow!("src/workflows/child/child.takt.json"),
        workflow!("src/workflows/fanout/fanout.takt.json"),
        workflow!("src/workflows/relay/relay.takt.json"),
    ])?;
    Ok(())
}
