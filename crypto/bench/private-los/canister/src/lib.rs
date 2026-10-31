//! Isolated function benchmark. All synthetic inputs and secrets are transient.
pub mod api;
mod driver;
pub mod fixture;
mod oracle;
pub mod root;

const SMALL: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 32768,
    allocation: 1048576,
    nodes: 32768,
    depth: 16,
};
const PROBE: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 1048576,
    allocation: 8388608,
    nodes: 1048576,
    depth: 16,
};

#[cdk_rsx::query(request_limits=SMALL,response_limits=SMALL)]
fn catalog() -> Vec<api::ProgramInfo> {
    fixture::catalog()
}
#[cdk_rsx::update(request_limits=SMALL,response_limits=SMALL)]
fn setup(program: u8, stage: u8, batch: u16, seed: u64) -> api::Setup {
    root::with(|app| app.bench().setup(program, stage, batch, seed))
}
#[cdk_rsx::update(request_limits=SMALL,response_limits=SMALL)]
fn run(fixture_id: u64, control: bool) -> api::Report {
    let entered = fixture::instructions();
    root::with(|app| app.bench().run(fixture_id, control, entered))
}
#[cdk_rsx::update(request_limits=SMALL,response_limits=SMALL)]
fn clear() {
    root::with(|app| app.bench().clear());
}
#[cdk_rsx::query(request_limits=SMALL,response_limits=SMALL)]
fn footprint() -> api::Footprint {
    root::read(|app| app.bench().footprint())
}
#[cdk_rsx::update(request_limits=SMALL,response_limits=PROBE)]
fn probe(cases: Vec<api::ProbeCase>, seed: u64) -> api::Probe {
    fixture::probe(&cases, seed)
}
#[cdk_rsx::update(request_limits=SMALL,response_limits=SMALL)]
fn noop() {}
