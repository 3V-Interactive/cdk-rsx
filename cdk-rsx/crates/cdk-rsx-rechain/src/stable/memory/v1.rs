//! The chain child owns identities, limits, counters, keys and tips. Its
//! Nyxus history queue stays empty. This owner holds all block bytes.
use cdk_rsx_collections::hylix::{Blob, Map};
use cdk_rsx_engine_hylix::{Codec, HylixValue};

#[derive(Codec, HylixValue)]
pub(in crate::stable) struct Stored {
    pub(in crate::stable) header: Blob,
    pub(in crate::stable) payload: Blob,
    pub(in crate::stable) opening: [u8; 32],
}

#[derive(Codec, HylixValue)]
pub struct Data {
    pub(in crate::stable) chains: Map<u8, Map<u64, Stored>>,
}

cdk_rsx_store::module_children! {
    pub struct Children {
        pub(in crate::stable) metadata: cdk_rsx_store::ChildSlot<crate::memory::Memory>,
    }
}

#[cdk_rsx_store::memory(owner = crate::stable, hylix, children = Children,
    sources = [include_str!("../../block.rs"), include_str!("../../settings.rs")],
    dependencies = [cdk_rsx::wire::WIRE_POLICY])]
pub struct Memory;
