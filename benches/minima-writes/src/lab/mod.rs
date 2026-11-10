//! One private authority; temporary owners never outlive their synchronous call.
pub mod memory;
mod pipelines;
use crate::{
    api::{Report, State},
    root::Provider,
};
use cdk_rsx_collections_minima::*;
use cdk_rsx_store::{Access, Error, ModuleRef, Result, Scope};
use memory::current as Mem;
pub(crate) const MEMENTO: MementoConfig = MementoConfig {
    quotient_bits: 12,
    fingerprint_bits: 16,
    max_range_len: 16,
    max_keys: 4096,
    max_shift_slots: 4096,
    seed: 71,
};
pub(crate) const AERIS: AerisConfig = AerisConfig {
    quotient_bits: 12,
    remainder_bits: 8,
    max_range_len: 16,
    max_keys: 4096,
    max_shift_slots: 4096,
    max_fingerprint_bits: 128,
    seed: 99,
};
pub(crate) const AERIS_PROBE: AerisConfig = AerisConfig {
    quotient_bits: 8,
    remainder_bits: 2,
    max_range_len: 16,
    max_keys: 2048,
    max_shift_slots: 256,
    max_fingerprint_bits: 128,
    seed: 99,
};
pub(crate) const BREADCRUMB: BreadcrumbConfig = BreadcrumbConfig {
    primary_buckets: 256,
    seed: 83,
};
pub struct UnitWeight;
impl ImmutableWeight<u64> for UnitWeight {
    const CONTRACT: [u8; 32] =
        cdk_rsx_engine_minima::contract("MinimaWrites/UnitWeight/v1", &[], &[]);
    fn weight(_: &u64) -> f64 {
        1.0
    }
}
pub(crate) const LAB_POLICY: [u8; 32] = if cfg!(feature = "reject-contract") {
    [0xff; 32]
} else {
    cdk_rsx_engine_minima::contract(
        "MinimaWritesLab/v1",
        &[
            include_str!("mod.rs"),
            include_str!("memory/v1.rs"),
            include_str!("pipelines.rs"),
        ],
        &[],
    )
};
#[cdk_rsx::service(memory=Mem,view=View)]
pub(crate) struct Lab {
    provider: Provider,
}
pub(crate) fn descriptor<A: Access>(scope: &A, reference: ModuleRef<Mem::Memory>) -> Result<Root> {
    Ok(reference.read(scope, &Mem::KEY)?.root.clone())
}
fn instructions() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::performance_counter(0)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}
impl<A: Access> View<'_, A> {
    pub(crate) fn status(&self) -> Result<State> {
        let d = self.memory.read()?;
        let s = self.service.provider.borrow();
        let marker = d
            .marker
            .get(&*s, 0, &mut NodeBuffer::new().workspace())
            .expect("marker read")
            .unwrap();
        Ok(State {
            calls: d.calls,
            last_checksum: d.last_checksum,
            marker,
            allocated_blocks: d.root.allocated_blocks(),
        })
    }
}
impl View<'_, Scope<'_>> {
    pub(crate) fn mark(&self, value: u64, trap: bool) -> Result<()> {
        let mut d = self.memory.write()?;
        let mut s = self.service.provider.borrow_mut();
        d.marker
            .set(&mut *s, 0, &value, &mut NodeBuffer::new().workspace())
            .expect("marker write");
        assert!(!trap, "deliberate stable marker rollback");
        Ok(())
    }
    pub(crate) fn exercise(&self, kind: u8, mode: u8, count: u16, start: u64) -> Result<Report> {
        if kind >= 26 || mode > 1 || count == 0 || count > 1024 || start > 1_000_000 {
            return Err(Error::Arena);
        }
        let began = instructions();
        let mut s = self.service.provider.borrow_mut();
        let before = s.root().allocated_blocks();
        let mut report = pipelines::run(&mut *s, kind, mode, usize::from(count), start);
        assert_eq!(
            s.root().allocated_blocks(),
            before,
            "temporary owner leaked blocks"
        );
        let mut d = self.memory.write()?;
        d.calls += 1;
        d.last_checksum = report.checksum;
        report.body_instructions = instructions() - began;
        Ok(report)
    }
}
