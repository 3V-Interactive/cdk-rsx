//! The physical roots are the actual promoted carriers, including private
//! allocator headers reached by arithmetic rather than stored Rust pointers.
use cdk_rsx_collections::nyxus::{Map, Rc, SharedSlice, Vec};
use cdk_rsx_engine_nyxus::{NyxusData, allocator_layout_types};
use cdk_rsx_memory_abi::{
    Physical, PhysicalDiagnostics, catalog_digest, physical, physical_diagnostics_type,
    physical_type, semantic_source,
};
use cdk_rsx_store::{MemoryKey, ModuleMemory, PhysicalDirectory, PhysicalModule, Store};

#[repr(C)]
#[derive(NyxusData)]
struct Data {
    rows: Map<u64, SharedSlice<u8>>,
    values: Vec<u64>,
    alias: Rc<u64>,
}
struct Memory;
// SAFETY: Data is recursively retained and the declared carrier has no children.
// The certificate below reflects that actual PhysicalModule allocation type.
unsafe impl ModuleMemory for Memory {
    type Data = Data;
    type Children = ();
    const CONTRACT: [u8; 32] =
        semantic_source("core-test::memory::v1", &["Data rows/values/alias"]);
    fn physical_contract() -> [u8; 32] {
        MODULE.digest()
    }
}
const KEY: MemoryKey<Memory> = unsafe { MemoryKey::new() };
const MODULE: Physical = physical::<PhysicalModule<Memory>>();
const DIRECTORY: Physical = physical::<PhysicalDirectory>();
const HEAP: [Physical; 3] = [
    physical_type(allocator_layout_types()[0]),
    physical_type(allocator_layout_types()[1]),
    physical_type(allocator_layout_types()[2]),
];

#[test]
fn retained_allocator_certificate_visits_the_actual_three_by_two_head_tables() {
    const DIAGNOSTICS: [PhysicalDiagnostics; 3] = [
        physical_diagnostics_type(allocator_layout_types()[0]),
        physical_diagnostics_type(allocator_layout_types()[1]),
        physical_diagnostics_type(allocator_layout_types()[2]),
    ];
    let mut nodes = std::vec::Vec::new();
    DIAGNOSTICS[0].visit(|name, bytes, align| nodes.push((name.to_owned(), bytes, align)));
    let pointer = core::mem::size_of::<usize>();
    assert!(nodes.iter().any(|(name, size, _)| {
        name.contains("AllocatorHeap") && *size == (3 * 77 + 2 * 8) * pointer
    }));
    // These are the two nested outer arrays, not only the outer Heap's size.
    assert!(nodes.iter().any(|(_, size, _)| *size == 3 * 77 * pointer));
    assert!(nodes.iter().any(|(_, size, _)| *size == 2 * 8 * pointer));
    let mut slab = std::vec::Vec::new();
    let mut page = std::vec::Vec::new();
    DIAGNOSTICS[1].visit(|name, bytes, align| slab.push((name.to_owned(), bytes, align)));
    DIAGNOSTICS[2].visit(|name, bytes, align| page.push((name.to_owned(), bytes, align)));
    assert!(
        slab.iter()
            .any(|(name, bytes, _)| name.ends_with("::Slab") && *bytes == 32)
    );
    assert!(
        page.iter()
            .any(|(name, _, _)| name.ends_with("::PageHeader"))
    );
    // Complete field labels/offsets, including domain/band bytes that can fit
    // padding, are hashed by Physical::digest; their meaning is source-policy.
    assert_ne!(HEAP[0].digest(), HEAP[1].digest());
    assert_ne!(HEAP[1].digest(), HEAP[2].digest());
}

#[test]
fn actual_private_allocator_and_native_module_roots_form_one_closed_catalog() {
    let policies = [
        cdk_rsx_engine_nyxus::ALLOCATOR_POLICY,
        cdk_rsx_store::MODULE_POLICY,
    ];
    assert!(policies.iter().all(|policy| *policy != [0; 32]));
    let roots = [&HEAP[0], &HEAP[1], &HEAP[2], &DIRECTORY, &MODULE];
    assert!(roots.iter().all(|root| root.node_count() > 0));
    let digest = catalog_digest(&roots, &[Memory::CONTRACT], &policies);
    let mut changed = policies;
    changed[1][0] ^= 1;
    assert_ne!(
        digest,
        catalog_digest(&roots, &[Memory::CONTRACT], &changed)
    );
    let actor = Store::default()
        .install(&KEY, |scope| {
            let mut rows = Map::new();
            rows.insert(7, SharedSlice::copy_from_slice(b"frozen"));
            scope.create(
                &KEY,
                Data {
                    rows,
                    values: Vec::from([1, 2]),
                    alias: Rc::new(9),
                },
            )
        })
        .unwrap();
    actor
        .with(|scope, root| {
            root.write(scope, &KEY)?.values.push(3);
            Ok(())
        })
        .unwrap();
    actor
        .read(|scope, root| {
            let data = root.read(scope, &KEY)?;
            assert_eq!(&data.values[..], &[1, 2, 3]);
            assert_eq!(&data.rows[&7][..], b"frozen");
            assert_eq!(*data.alias, 9);
            Ok(())
        })
        .unwrap();
}
