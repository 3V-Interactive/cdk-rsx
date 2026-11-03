//! Owning group shape must not impose a module-tree depth limit.
use cdk_rsx_memory_abi::{CatalogGroup, CatalogSpec, Physical, RootedCatalog, rooted};
use cdk_rsx_store::{ChildSlot, ModuleChildren, ModuleMemory};
use sha2::{Digest, Sha256};

mod leaf {
    #[cdk_rsx_store::memory(owner = crate::leaf, data = u64, dependencies = [[0; 32]])]
    pub struct Memory<const N: usize>;
}

struct Group<M: ModuleMemory, T: ModuleChildren> {
    head: ChildSlot<M>,
    tail: T,
}
impl<M: ModuleMemory, T: ModuleChildren> Default for Group<M, T> {
    fn default() -> Self {
        Self {
            head: Default::default(),
            tail: Default::default(),
        }
    }
}
// SAFETY: both fields are closed owning containers; neither is exposed and
// binding delegates to every field exactly once without moving the group.
unsafe impl<M: ModuleMemory, T: ModuleChildren> ModuleChildren for Group<M, T> {
    unsafe fn bind_owner(&self, owner: cdk_rsx_store::Identity) -> cdk_rsx_store::Result<()> {
        unsafe {
            self.head.bind_owner(owner)?;
            self.tail.bind_owner(owner)
        }
    }
}
// SAFETY: this group contains only the certified slot and another closed group.
unsafe impl<M: ModuleMemory, T: ModuleChildren> CatalogGroup for Group<M, T> {}

mod root {
    #[cdk_rsx_store::memory(owner = crate::root, data = (), children = T, dependencies = [[0; 32]])]
    pub struct Memory<T: cdk_rsx_store::ModuleChildren>;
}

struct Certificate {
    physical: &'static Physical,
    semantic: [u8; 32],
    hylix_size: Option<u64>,
}
fn certificate<M: CatalogSpec>() -> Certificate {
    Certificate {
        physical: M::PHYSICAL,
        semantic: M::SEMANTIC,
        hylix_size: M::HYLIX_SIZE,
    }
}

// Independently spell the public digest format against an explicit graph.
// This checks traversal order, edge names, repeated occurrences and deduplication
// using current certificates; a compiler source-class change is still visible.
fn expected_digest(nodes: &[Certificate], edges: &[&[(&str, usize)]]) -> [u8; 32] {
    assert_eq!(nodes.len(), edges.len());
    let mut hash = Sha256::new();
    hash.update(b"cdk-rsx-rooted-catalog-v1\0");
    hash.update(cdk_rsx_memory_abi::COMPILER_SOURCE_CLASS);
    hash.update(0_u64.to_le_bytes()); // no kernel records
    hash.update((nodes.len() as u64).to_le_bytes());
    for (node, edges) in nodes.iter().zip(edges) {
        hash.update(node.physical.digest());
        hash.update(node.physical.interpretation_digest());
        hash.update(node.semantic);
        match node.hylix_size {
            None => hash.update([0]),
            Some(size) => {
                hash.update([1]);
                hash.update(size.to_le_bytes());
            }
        }
        hash.update((edges.len() as u64).to_le_bytes());
        for (name, target) in *edges {
            hash.update((name.len() as u64).to_le_bytes());
            hash.update(name.as_bytes());
            hash.update((*target as u64).to_le_bytes());
        }
    }
    hash.update(0_u64.to_le_bytes()); // no additional policies
    hash.finalize().into()
}

macro_rules! groups {
    () => { () };
    ($head:literal $(, $tail:literal)*) => {
        Group<leaf::Memory<$head>, groups!($($tail),*)>
    };
}
macro_rules! check_hundred {
    ($($index:literal),+) => {{
        type Children = groups!($($index),+);
        const ROOT: RootedCatalog = rooted::<root::Memory<Children>>();
        const STORE_ROOT: cdk_rsx_store::Catalog =
            cdk_rsx_store::catalog::<root::Memory<Children>>();
        let nodes = [certificate::<root::Memory<Children>>(),
            $(certificate::<leaf::Memory<$index>>()),+];
        let root_edges: Vec<_> = (1..nodes.len()).map(|target| ("head", target)).collect();
        let mut edges: Vec<&[(&str, usize)]> = vec![&root_edges];
        edges.resize(nodes.len(), &[]);
        assert_eq!(ROOT.module_count(), 101);
        assert_eq!(STORE_ROOT.module_count(), 101);
        assert_eq!(ROOT.digest(&[], &[]), expected_digest(&nodes, &edges));
    }};
}

#[test]
fn hundred_cons_groups_compile_one_complete_root_catalog() {
    check_hundred!(
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
        48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70,
        71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93,
        94, 95, 96, 97, 98, 99
    );
}

mod recursive {
    cdk_rsx_store::module_children! { pub struct Children {
        nodes: cdk_rsx_store::ChildMap<u64, Memory>,
    } }
    #[cdk_rsx_store::memory(owner = crate::recursive, data = (), children = Children)]
    pub struct Memory;
}

cdk_rsx_store::module_children! { struct Pair {
    alpha: ChildSlot<leaf::Memory<0>>,
    beta: cdk_rsx_store::ChildMap<u64, leaf::Memory<1>>,
} }
cdk_rsx_store::module_children! { struct Repeated {
    first: Pair,
    second: Pair,
    cycle: ChildSlot<recursive::Memory>,
} }

#[test]
fn repeated_groups_preserve_every_named_edge_and_module_cycles_terminate() {
    const ROOT: RootedCatalog = rooted::<root::Memory<Repeated>>();
    let nodes = [
        certificate::<root::Memory<Repeated>>(),
        certificate::<leaf::Memory<0>>(),
        certificate::<leaf::Memory<1>>(),
        certificate::<recursive::Memory>(),
    ];
    assert_eq!(ROOT.module_count(), 4);
    assert_eq!(
        ROOT.digest(&[], &[]),
        expected_digest(
            &nodes,
            &[
                &[
                    ("alpha", 1),
                    ("beta", 2),
                    ("alpha", 1),
                    ("beta", 2),
                    ("cycle", 3)
                ],
                &[],
                &[],
                &[("nodes", 3)],
            ],
        ),
    );
}
