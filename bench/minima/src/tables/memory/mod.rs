pub mod v1;
use cdk_rsx_collections_minima::{BitmapSet, FixedVec, MinimaHll, SlotArena};
use cdk_rsx_engine_minima::Storage;
use cdk_rsx_store::{Detached, Result, Scope};
pub use v1 as current;
pub(crate) fn new<'s>(
    scope: &Scope<'s>,
    arena: &mut dyn Storage,
) -> Result<Detached<'s, current::Memory>> {
    let data = current::Data {
        arena: arena.root(),
        values: super::checked(FixedVec::new(arena))?,
        slots: super::checked(SlotArena::new(arena))?,
        bitmap: super::checked(BitmapSet::new(arena, super::POPULATION * 2))?,
        hll12: super::checked(MinimaHll::new(arena, 0))?,
        hll14: super::checked(MinimaHll::new(arena, 0))?,
        hll16: super::checked(MinimaHll::new(arena, 0))?,
        hash: None,
        set: None,
        sorted: None,
        prefix: None,
        bloom: None,
        native: cdk_rsx_collections::nyxus::Map::new(),
    };
    let child = scope.create(&current::KEY, data)?;
    child
        .reference()
        .children(scope, &current::KEY)?
        .baseline
        .attach(scope, super::baseline::memory::new(scope)?)?;
    Ok(child)
}
