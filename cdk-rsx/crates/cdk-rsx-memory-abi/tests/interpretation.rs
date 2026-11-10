#![feature(type_info)]
use cdk_rsx_collections::{hylix, nyxus};
use cdk_rsx_engine_hylix::{Codec, HylixValue, Result};
use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_memory_abi::{Physical, catalog_digest, physical};

#[repr(transparent)]
struct First(u64);
#[repr(transparent)]
struct Changed(u64);
// These fixtures deliberately differ only in the declared interpretation.
unsafe impl NyxusData for First {
    const __NYXUS_POLICY: [u8; 32] = [1; 32];
}
unsafe impl NyxusData for Changed {
    const __NYXUS_POLICY: [u8; 32] = [2; 32];
}

fn interpretation_changes_without_physical_change(first: &Physical, changed: &Physical) {
    assert_eq!(first.digest(), changed.digest());
    assert_ne!(
        first.interpretation_digest(),
        changed.interpretation_digest()
    );
    assert_ne!(
        catalog_digest(&[first], &[], &[]),
        catalog_digest(&[changed], &[], &[])
    );
}

#[test]
fn same_layout_native_field_policy_is_admitted_separately_from_binding_layout() {
    const FIRST: Physical = physical::<First>();
    const CHANGED: Physical = physical::<Changed>();
    interpretation_changes_without_physical_change(&FIRST, &CHANGED);
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, HylixValue)]
#[repr(transparent)]
struct CodecFirst(u64);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, HylixValue)]
#[repr(transparent)]
struct CodecChanged(u64);
// The native interpretation is identical; only their unused Codec API differs.
unsafe impl NyxusData for CodecFirst {
    const __NYXUS_POLICY: [u8; 32] = [23; 32];
}
unsafe impl NyxusData for CodecChanged {
    const __NYXUS_POLICY: [u8; 32] = [23; 32];
}
macro_rules! codec {
    ($name:ident, $policy:expr) => {
        impl Codec for $name {
            const __CODEC_POLICY: [u8; 32] = [$policy; 32];
            const SIZE: usize = 8;
            fn encode(&self, out: &mut [u8]) {
                self.0.encode(out);
            }
            fn decode(bytes: &[u8]) -> Result<Self> {
                u64::decode(bytes).map(Self)
            }
        }
    };
}
codec!(CodecFirst, 11);
codec!(CodecChanged, 12);

#[test]
fn native_admission_ignores_an_unused_codec_policy() {
    assert!(
        const {
            std::any::TypeId::of::<CodecFirst>()
                .trait_info_of::<dyn cdk_rsx_engine_hylix::Interpretation>()
        }
        .is_some()
    );
    const FIRST: Physical = physical::<CodecFirst>();
    const CHANGED: Physical = physical::<CodecChanged>();
    assert!(
        const {
            std::any::TypeId::of::<CodecChanged>()
                .trait_info_of::<dyn cdk_rsx_engine_hylix::Interpretation>()
        }
        .is_some()
    );
    assert_eq!(FIRST.digest(), CHANGED.digest());
    assert_eq!(
        FIRST.interpretation_digest(),
        CHANGED.interpretation_digest()
    );
    assert_eq!(
        catalog_digest(&[&FIRST], &[], &[]),
        catalog_digest(&[&CHANGED], &[], &[])
    );
}

#[test]
fn erased_hylix_record_keeps_its_logical_data_codec_policy() {
    assert!(
        const {
            std::any::TypeId::of::<cdk_rsx_store::hylix::Record<CodecFirst>>()
                .trait_info_of::<dyn cdk_rsx_engine_hylix::CodecCarrier>()
        }
        .is_some()
    );
    assert!(
        const {
            std::any::TypeId::of::<cdk_rsx_store::hylix::Record<CodecFirst>>()
                .trait_info_of::<dyn cdk_rsx_engine_nyxus::Interpretation>()
        }
        .is_some()
    );
    const FIRST: Physical = physical::<cdk_rsx_store::hylix::Record<CodecFirst>>();
    const CHANGED: Physical = physical::<cdk_rsx_store::hylix::Record<CodecChanged>>();
    interpretation_changes_without_physical_change(&FIRST, &CHANGED);
}

#[test]
fn erased_hylix_map_keeps_both_key_and_value_codec_policies() {
    const BASE: Physical =
        physical::<cdk_rsx_store::hylix::Record<hylix::Map<CodecFirst, CodecFirst>>>();
    const KEY: Physical =
        physical::<cdk_rsx_store::hylix::Record<hylix::Map<CodecChanged, CodecFirst>>>();
    const VALUE: Physical =
        physical::<cdk_rsx_store::hylix::Record<hylix::Map<CodecFirst, CodecChanged>>>();
    interpretation_changes_without_physical_change(&BASE, &KEY);
    interpretation_changes_without_physical_change(&BASE, &VALUE);
}

#[derive(NyxusData)]
#[repr(C)]
struct Recursive {
    value: u64,
    next: Option<nyxus::Rc<Recursive>>,
}

#[test]
fn recursive_rc_compiles_and_collects_one_finite_interpretation_closure() {
    const ABI: Physical = physical::<Recursive>();
    assert!(ABI.node_count() > 1);
    assert_ne!(ABI.interpretation_digest(), [0; 32]);
}
