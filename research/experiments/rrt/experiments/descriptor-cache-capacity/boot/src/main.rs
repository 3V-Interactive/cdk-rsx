//! The benchmark's actual native generated root constructor, without endpoints.
use cdk_rsx_store::{HybridMemory, Result, Store, VecMemory, storage::descriptor_root_probe};
use std::collections::BTreeSet;

fn main() -> Result<()> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    descriptor_root_probe::take();
    let actor = app_scenarios_rsx_canister::root::create(&mut store, ())?;
    std::hint::black_box(&actor);
    let events = descriptor_root_probe::take();
    let keys: BTreeSet<_> = events.iter().filter(|(kind, _)| *kind == "get" || *kind == "insert")
        .map(|(_, key)| *key).collect();
    let inserted: BTreeSet<_> = events.iter().filter(|(kind, _)| *kind == "insert")
        .map(|(_, key)| *key).collect();
    let scopes = events.iter().filter(|(kind, _)| *kind == "begin").count();
    assert_eq!(scopes, events.iter().filter(|(kind, _)| *kind == "end").count());
    let backend = if cfg!(feature = "heap") { "heap" }
        else if cfg!(feature = "retained") { "retained" } else { "stable" };
    print!("{{\"backend\":\"{backend}\",\"write_scopes\":{scopes},\"unique_keys\":{},\"unique_inserted\":{},\"live_resources\":{},\"events\":[",
        keys.len(), inserted.len(), store.stats()?.live_resources);
    for (index, (kind, key)) in events.iter().enumerate() {
        if index != 0 { print!(","); }
        print!("[\"{kind}\",{key}]");
    }
    println!("]}}");
    Ok(())
}
