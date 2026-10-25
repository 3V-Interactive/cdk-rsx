pub mod api;
pub mod ledger;
pub mod root;

#[cdk_rsx::update]
fn noop() {}

#[cdk_rsx::update]
fn seed(start: u64, count: u64) {
    root::with(|app| app.ledger().seed(start, count));
}

/// All reads are in one ordinary writable actor frame, as in application work.
#[cdk_rsx::update]
fn lookup(start: u64, stride: u64, count: u64, mixed_maps: bool) -> u64 {
    root::with(|app| app.ledger().lookup(start, stride, count, mixed_maps))
}

#[cdk_rsx::update]
fn transfer(start: u64, stride: u64, count: u64) -> u64 {
    root::with(|app| app.ledger().transfer(start, stride, count))
}

#[cdk_rsx::update]
fn append(start: u64, count: u64) {
    root::with(|app| app.ledger().append(start, count));
}

#[cdk_rsx::update]
fn insert(key: u64) -> bool {
    root::with(|app| app.ledger().insert(key))
}

#[cdk_rsx::update]
fn scan(start: u64, count: u64) -> u64 {
    root::with(|app| app.ledger().scan(start, count))
}

#[cdk_rsx::update]
fn remove(keys: Vec<u64>) -> api::Mutation {
    root::with(|app| app.ledger().remove(keys))
}

#[cdk_rsx::update]
fn pop_first(count: u64) -> api::Mutation {
    root::with(|app| app.ledger().pop_first(count))
}

/// Full model inspection happens after tracing stops, never between samples.
#[cdk_rsx::query]
fn entries(plane: u8, start: u64, count: u64) -> Vec<(u64, u64)> {
    root::read(|app| app.ledger().entries(plane, start, count))
}

#[cdk_rsx::query]
fn lengths() -> [u64; 3] {
    root::read(|app| app.ledger().lengths())
}
