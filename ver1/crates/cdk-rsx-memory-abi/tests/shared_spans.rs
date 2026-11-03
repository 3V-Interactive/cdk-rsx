//! Retained spans use ordinary owner-private Data and the complete root catalog.
use cdk_rsx_collections::nyxus::{NyxusData, Queue, SharedBytes, SharedBytesBuilder, SharedText};
use cdk_rsx_memory_abi::{Physical, physical, physical_diagnostics};
use cdk_rsx_store::{Catalog, ModuleMemory, PhysicalModule, Store, catalog};

mod packet {
    use super::*;
    use cdk_rsx_store::{Access, Detached, ModuleRef, Result, Scope};

    #[repr(C)]
    #[derive(NyxusData)]
    pub struct Data {
        route: SharedText,
        queue: Queue<SharedBytes>,
    }

    #[cdk_rsx_store::memory(owner = crate::packet)]
    pub struct Memory;

    pub fn create<'s>(scope: &Scope<'s>) -> Result<Detached<'s, Memory>> {
        let mut builder = SharedBytesBuilder::new(32);
        let route = SharedText::from_utf8(builder.append_copy(b"route").unwrap()).unwrap();
        let payload = builder.append_copy(b"prefix|body|suffix").unwrap();
        let mut queue = Queue::new();
        queue.push_back(payload.slice(7..11).unwrap());
        scope.create(&KEY, Data { route, queue })
    }

    pub fn verify(access: &impl Access, module: ModuleRef<Memory>) -> Result<()> {
        let data = module.read(access, &KEY)?;
        assert_eq!(data.route.as_str(), "route");
        assert_eq!(data.queue[0].as_slice(), b"body");
        assert_eq!(data.queue[0].as_ptr(), data.route.as_ptr().wrapping_add(12));
        assert_eq!(SharedBytes::strong_count(&data.queue[0]), 2);
        Ok(())
    }
}

mod root {
    use super::*;
    use cdk_rsx_store::{Actor, Result};

    cdk_rsx_store::module_children! {
        pub struct Children {
            packet: cdk_rsx_store::ChildSlot<super::packet::Memory>,
        }
    }
    #[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
    pub struct Memory;

    pub fn install(store: &Store) -> Result<Actor<Memory>> {
        store.install(&KEY, |scope| {
            let root = scope.create(&KEY, ())?;
            let packet = super::packet::create(scope)?;
            root.reference()
                .children(scope, &KEY)?
                .packet
                .attach(scope, packet)?;
            Ok(root)
        })
    }

    pub fn verify(actor: &Actor<Memory>) -> Result<()> {
        actor.read(|access, root| {
            let child = root
                .children(access, &KEY)?
                .packet
                .reference(access)?
                .expect("packet child");
            super::packet::verify(access, child)
        })
    }
}

const SPAN: Physical = physical::<SharedBytes>();
const TEXT: Physical = physical::<SharedText>();
const MODULE: Physical = physical::<PhysicalModule<packet::Memory>>();
const ROOT: Catalog = catalog::<root::Memory>();

#[test]
fn exact_span_physical_graph_reaches_the_actual_shared_allocation_header() {
    let mut nodes = std::vec::Vec::new();
    const DIAGNOSTICS: cdk_rsx_memory_abi::PhysicalDiagnostics =
        physical_diagnostics::<SharedBytes>();
    DIAGNOSTICS.visit(|name, bytes, align| nodes.push((name.to_owned(), bytes, align)));
    assert!(nodes.iter().any(|(name, bytes, _)| {
        name.ends_with("::SharedBytes") && *bytes == size_of::<usize>() + 8
    }));
    assert!(nodes.iter().any(|(name, bytes, _)| {
        name.ends_with("::Header<u8>") && *bytes == 2 * size_of::<usize>()
    }));
    assert!(
        nodes
            .iter()
            .any(|(name, bytes, _)| name == "u32" && *bytes == 4)
    );
    assert!(nodes.iter().any(|(name, _, _)| name == "[u8; 0]"));
    assert_ne!(SPAN.interpretation_digest(), [0; 32]);
    assert_ne!(SPAN.digest(), TEXT.digest());
    assert_ne!(SPAN.interpretation_digest(), TEXT.interpretation_digest());
    assert_ne!(SharedBytes::__NYXUS_POLICY, [0; 32]);
    assert_ne!(SharedText::__NYXUS_POLICY, [0; 32]);
}

#[test]
fn private_module_data_and_its_parent_catalog_compile_and_preserve_shared_ranges() {
    assert_eq!(ROOT.module_count(), 2);
    assert_eq!(MODULE.digest(), packet::Memory::physical_contract());
    assert_ne!(ROOT.digest(&[]), [0; 32]);
    assert_ne!(ROOT.digest(&[]), ROOT.digest(&[[1; 32]]));
    let actor = root::install(&Store::default()).unwrap();
    root::verify(&actor).unwrap();
}
