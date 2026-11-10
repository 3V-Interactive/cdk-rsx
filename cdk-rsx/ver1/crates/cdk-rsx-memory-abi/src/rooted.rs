//! A closed module catalog compiled from declared owning child types.
use crate::{COMPILER_SOURCE_CLASS, Physical};
use core::{
    any::TypeId,
    marker::PhantomData,
    mem::type_info::{Generic, TypeKind},
    ptr::DynMetadata,
};
use sha2::{Digest, Sha256};

const MAX_MODULES: usize = 1024;
const MAX_ATTACHMENTS: usize = 1024;

/// Zero-size declaration witness emitted by `cdk_rsx_store::memory`.
/// It describes types, never an instance or a retained pointer.
#[doc(hidden)]
pub struct Declaration<D, C, P = ()>(PhantomData<(D, C, P)>);
trait Witness {}
impl<D, C, P> Witness for Declaration<D, C, P> {}

/// Compiled module certificate. Implement through the Store memory attribute.
///
/// # Safety
/// Self must be an opaque one-field marker containing exactly
/// `Declaration<NativeData, Children, Parameters>`. The physical certificate must describe
/// its actual Store cell. These raw receiver methods must not dereference Self.
/// Semantic dependencies must cover custom interpretation code/configuration.
#[doc(hidden)]
pub unsafe trait CatalogModule: 'static {
    fn physical(self: *const Self) -> &'static Physical;
    fn semantic(self: *const Self) -> [u8; 32];
    fn hylix_size(self: *const Self) -> Option<u64>;
}
/// Associated constants allow generated owner declarations to stay on ordinary
/// Rust syntax; the raw-receiver reflection bridge lives only in this crate.
/// # Safety
/// The declaration witness, actual cell layout and semantic obligations of
/// CatalogModule must all hold.
#[doc(hidden)]
pub unsafe trait CatalogSpec: 'static {
    const PHYSICAL: &'static Physical;
    const SEMANTIC: [u8; 32];
    const HYLIX_SIZE: Option<u64>;
}
unsafe impl<T: CatalogSpec> CatalogModule for T {
    fn physical(self: *const Self) -> &'static Physical {
        T::PHYSICAL
    }
    fn semantic(self: *const Self) -> [u8; 32] {
        T::SEMANTIC
    }
    fn hylix_size(self: *const Self) -> Option<u64> {
        T::HYLIX_SIZE
    }
}
/// # Safety
/// A group has only owning child containers/groups; every field is visited.
#[doc(hidden)]
pub unsafe trait CatalogGroup: 'static {}
/// # Safety
/// The first type argument is the exact owned module marker.
#[doc(hidden)]
pub unsafe trait CatalogSlot: 'static {}
/// # Safety
/// The second type argument is the exact owned module marker.
#[doc(hidden)]
pub unsafe trait CatalogMap: 'static {}

#[derive(Clone, Copy)]
struct Node {
    metadata: DynMetadata<dyn CatalogModule>,
    first: usize,
    count: usize,
}
#[derive(Clone, Copy)]
struct Attachment {
    name: &'static str,
    target: usize,
}
const EMPTY_EDGE: Attachment = Attachment {
    name: "",
    target: 0,
};

/// Immutable freshly compiled metadata for one root's complete module closure.
/// Construction runs in const evaluation. No registry or retained-memory scan
/// is involved; dynamic ChildMap entries all have the declared child type.
pub struct RootedCatalog {
    nodes: &'static [Node],
    attachments: &'static [Attachment],
}

impl RootedCatalog {
    pub fn module_count(&self) -> usize {
        self.nodes.len()
    }
    /// Hash actual physical/semantic contracts and the compiled owning edges.
    /// This performs no allocation and reads no retained pointer.
    pub fn digest(&self, kernel: &[&Physical], policies: &[[u8; 32]]) -> [u8; 32] {
        let mut hash = Sha256::new();
        hash.update(b"cdk-rsx-rooted-catalog-v1\0");
        hash.update(COMPILER_SOURCE_CLASS);
        hash.update((kernel.len() as u64).to_le_bytes());
        for layout in kernel {
            hash.update(layout.digest());
            hash.update(layout.interpretation_digest());
        }
        hash.update((self.nodes.len() as u64).to_le_bytes());
        for node in self.nodes {
            let certificate = core::ptr::from_raw_parts::<dyn CatalogModule>(
                core::ptr::null::<()>(),
                node.metadata,
            );
            hash.update(certificate.physical().digest());
            hash.update(certificate.physical().interpretation_digest());
            hash.update(certificate.semantic());
            match certificate.hylix_size() {
                None => hash.update([0]),
                Some(size) => {
                    hash.update([1]);
                    hash.update(size.to_le_bytes());
                }
            }
            hash.update((node.count as u64).to_le_bytes());
            for edge in &self.attachments[node.first..node.first + node.count] {
                hash.update((edge.name.len() as u64).to_le_bytes());
                hash.update(edge.name.as_bytes());
                hash.update((edge.target as u64).to_le_bytes());
            }
        }
        hash.update((policies.len() as u64).to_le_bytes());
        for policy in policies {
            hash.update(policy);
        }
        hash.finalize().into()
    }
}

const fn intern(types: &mut [TypeId; MAX_MODULES], count: &mut usize, id: TypeId) -> usize {
    let mut i = 0;
    while i < *count {
        if core::intrinsics::reflection::type_id_eq(types[i], id) {
            return i;
        }
        i += 1;
    }
    assert!(
        *count < MAX_MODULES,
        "rooted catalog module capacity exceeded"
    );
    types[*count] = id;
    *count += 1;
    *count - 1
}

#[rustc_comptime]
fn type_argument(id: TypeId, index: usize) -> TypeId {
    let arguments = id.generics();
    assert!(
        index < arguments.len(),
        "rooted catalog declaration argument missing"
    );
    let Generic::Type(argument) = &arguments[index] else {
        panic!("rooted catalog declaration argument missing");
    };
    argument.ty
}

#[rustc_comptime]
fn children(
    id: TypeId,
    name: &'static str,
    types: &mut [TypeId; MAX_MODULES],
    count: &mut usize,
    edges: &mut [Attachment; MAX_ATTACHMENTS],
    edge_count: &mut usize,
) {
    if core::intrinsics::reflection::type_id_eq(id, TypeId::of::<()>()) {
        return;
    }
    let target = if id.trait_info_of::<dyn CatalogSlot>().is_some() {
        Some(type_argument(id, 0))
    } else if id.trait_info_of::<dyn CatalogMap>().is_some() {
        Some(type_argument(id, 1))
    } else {
        None
    };
    if let Some(target) = target {
        assert!(
            target.trait_info_of::<dyn CatalogModule>().is_some(),
            "owned child is missing a memory declaration certificate"
        );
        assert!(
            *edge_count < MAX_ATTACHMENTS,
            "rooted catalog attachment capacity exceeded"
        );
        edges[*edge_count] = Attachment {
            name,
            target: intern(types, count, target),
        };
        *edge_count += 1;
    } else {
        assert!(
            id.trait_info_of::<dyn CatalogGroup>().is_some(),
            "Children requires a certified module_children group or child container"
        );
        assert!(
            matches!(id.info().kind, TypeKind::Struct),
            "child group must be a struct"
        );
        // Certified groups contain by-value child fields. Rust rejects an
        // infinitely sized group; owning slots/maps stop this walk before
        // following module references. Module cycles are handled by intern.
        // Visit every occurrence in field order, including repeated group types.
        let mut field = 0;
        while field < id.fields(0) {
            let child = id.field(0, field);
            children(
                child.type_id(),
                child.name(),
                types,
                count,
                edges,
                edge_count,
            );
            field += 1;
        }
    }
}

/// Compile a root's complete catalog, rejecting any uncertified reachable child.
/// Repeated and recursive module types occur once, in declaration traversal order.
#[rustc_comptime]
pub fn rooted<M: CatalogModule>() -> RootedCatalog {
    let root = TypeId::of::<M>();
    let metadata = root
        .trait_info_of::<dyn CatalogModule>()
        .unwrap()
        .get_vtable();
    let mut types = [TypeId::of::<()>(); MAX_MODULES];
    types[0] = root;
    let mut count = 1;
    let mut nodes = [Node {
        metadata,
        first: 0,
        count: 0,
    }; MAX_MODULES];
    let mut edges = [EMPTY_EDGE; MAX_ATTACHMENTS];
    let mut edge_count = 0;
    let mut index = 0;
    while index < count {
        let id = types[index];
        let Some(certificate) = id.trait_info_of::<dyn CatalogModule>() else {
            panic!("owned child is missing a memory declaration certificate");
        };
        assert!(
            id.fields(0) == 1,
            "memory declaration marker must contain one witness"
        );
        let witness = id.field(0, 0).type_id();
        assert!(
            witness.trait_info_of::<dyn Witness>().is_some(),
            "memory declaration marker witness missing"
        );
        let first = edge_count;
        children(
            type_argument(witness, 1),
            "",
            &mut types,
            &mut count,
            &mut edges,
            &mut edge_count,
        );
        nodes[index] = Node {
            metadata: certificate.get_vtable(),
            first,
            count: edge_count - first,
        };
        index += 1;
    }
    RootedCatalog {
        nodes: crate::freeze(&nodes, count),
        attachments: crate::freeze(&edges, edge_count),
    }
}
