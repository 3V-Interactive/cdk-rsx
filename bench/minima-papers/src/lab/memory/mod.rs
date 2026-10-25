pub mod v1;
use cdk_rsx_collections_minima::{
    DDSketch, DDSketchConfig, ExternalGraphSketch, MementoFilter, QSketch, SetSketch, Storage,
};
use cdk_rsx_collections_minima::{
    aeris::AerisFilter, breadcrumb::BreadcrumbFilter, exaloglog::ExaLogLog, omni_sketch::OmniSketch,
};
use cdk_rsx_store::{Detached, Result, Scope};
pub use v1 as current;
pub(crate) fn new<'s>(
    scope: &Scope<'s>,
    storage: &mut dyn Storage,
) -> Result<Detached<'s, current::Memory>> {
    let data = current::Data {
        root: storage.root(),
        ribbon: None,
        phobic: None,
        zor: None,
        memento: MementoFilter::new(storage, current::MEMENTO).expect("Memento owner"),
        breadcrumb: BreadcrumbFilter::new(storage, current::BREADCRUMB).expect("Breadcrumb owner"),
        set: SetSketch::new(storage, 97).expect("SetSketch owner"),
        set_other: SetSketch::new(storage, 97).expect("SetSketch peer owner"),
        qsketch: QSketch::new(storage, 101).expect("QSketch owner"),
        dd: DDSketch::new(
            storage,
            DDSketchConfig {
                relative_accuracy: 0.01,
                minimum: 1.0,
                maximum: 10000.0,
            },
        )
        .expect("DDSketch owner"),
        omni: OmniSketch::new(storage, 113).expect("OmniSketch owner"),
        aeris: AerisFilter::new(storage, current::AERIS).expect("Aeris owner"),
        aeris_probe: AerisFilter::new(storage, current::AERIS_PROBE).expect("Aeris probe owner"),
        probe_keys: [0; 2],
        probe_query: 0,
        probe_ready: false,
        probe_refined: false,
        exa: ExaLogLog::new(storage, 103).expect("ExaLogLog owner"),
        graph: ExternalGraphSketch::new(storage, 64, 107).expect("graph owner"),
        source: None,
        target: None,
        decoder: None,
        saved_source: current::SavedSymbol::default(),
        source_ready: false,
        seeded: 0,
        frozen: false,
        extra_live: false,
        static_epoch: 0,
    };
    scope.create(&current::KEY, data)
}
