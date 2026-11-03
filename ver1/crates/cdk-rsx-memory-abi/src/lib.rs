//! Target-specific native-layout certificates, computed before retained access.
//!
//! Reflection runs in const evaluation, including private standard-library fields.
//! Layout facts, including target alignments, are frozen in const evaluation.
//! Full type names are retained only by explicitly requested diagnostics.
//! Metadata/vtables/TypeIds are never written into the retained image. This is a
//! deliberately closed, source-qualified contract, not a general Rust ABI.
#![feature(
    type_info,
    ptr_metadata,
    arbitrary_self_types_pointers,
    core_intrinsics,
    const_heap,
    rustc_attrs,
    allocator_ext,
    temporary_niche_types
)]
#![allow(internal_features)]
#![deny(unsafe_op_in_unsafe_fn)]

use core::{
    any::TypeId,
    mem::type_info::{Generic, TypeKind},
    ptr::{DynMetadata, NonNull},
};
use sha2::{Digest, Sha256};

mod catalog;
pub use catalog::*;
mod rooted;
pub use rooted::*;
mod tagged;
pub use tagged::*;
extern crate self as cdk_rsx_memory_abi;

// Const scratch only: a complete Takt workflow exceeds 192 private types. Freeze
// emits only visited records, never these unused capacities into Wasm statics.
const MAX_TYPES: usize = 512;
const MAX_EDGES: usize = 4096;
const MAX_DEPTH: usize = 32;
// Every frozen graph index/range fits in u16. A range may end at MAX_EDGES;
// targets are strictly below MAX_TYPES. These are transient catalog records,
// independent of the persisted layouts and their u64 digest framing.
const _: () = {
    assert!(MAX_TYPES <= u16::MAX as usize + 1);
    assert!(MAX_EDGES <= u16::MAX as usize);
};

#[rustc_comptime]
fn catalog_index(value: usize) -> u16 {
    assert!(
        value <= u16::MAX as usize,
        "ABI catalog index exceeds representation"
    );
    value as u16
}

/// Source-qualified recipe revision. Bump when traversal, initialization or
/// allocation policy changes, even when individual field layouts stay equal.
pub const RECIPE_VERSION: u64 = 1;

/// Freeze a version's declarations and its interpretation dependencies.
///
/// Pass `include_str!` inputs from the frozen memory version plus custom key
/// Ord/Eq/Hash, Drop and collection interpretation sources. Ordinary service
/// business code is outside this set. This explicit authoring policy is separate
/// from physical ABI reflection; reflection cannot establish semantic equality.
/// Include any active configuration that changes those declarations or semantics;
/// hashing an unchanged `cfg` expression does not freeze the selected branch.
pub const fn semantic_source(version: &str, inputs: &[&str]) -> [u8; 32] {
    let mut hash = cdk_rsx_const_sha256::Sha256::new().update(b"cdk-rsx-semantic-source\0");
    hash = hash
        .update(&(version.len() as u64).to_le_bytes())
        .update(version.as_bytes());
    hash = hash.update(&(inputs.len() as u64).to_le_bytes());
    let mut i = 0;
    while i < inputs.len() {
        hash = hash
            .update(&(inputs[i].len() as u64).to_le_bytes())
            .update(inputs[i].as_bytes());
        i += 1;
    }
    hash.finalize()
}

/// Combine a frozen declaration with exact selected generic/child contracts.
/// Dependencies are ordered and framed; business implementations are separate.
pub const fn semantic_contract(
    version: &str,
    inputs: &[&str],
    dependencies: &[[u8; 32]],
) -> [u8; 32] {
    let mut hash = cdk_rsx_const_sha256::Sha256::new()
        .update(b"cdk-rsx-semantic-dependencies\0")
        .update(&semantic_source(version, inputs))
        .update(&(dependencies.len() as u64).to_le_bytes());
    let mut i = 0;
    while i < dependencies.len() {
        hash = hash.update(&dependencies[i]);
        i += 1;
    }
    hash.finalize()
}

// Alignment needs only a compiled vtable during const evaluation. Keeping this
// trait empty prevents an ordinary catalog from retaining diagnostic names.
trait Layout {}
impl<T> Layout for T {}

trait DiagnosticMeta {
    fn name(self: *const Self) -> &'static str;
}
impl<T> DiagnosticMeta for T {
    fn name(self: *const Self) -> &'static str {
        core::any::type_name::<T>()
    }
}
trait NullNiche {}
impl<T: ?Sized> NullNiche for NonNull<T> {}
trait Uninit {}
impl<T> Uninit for core::mem::MaybeUninit<T> {}
trait Phantom {}
impl<T: ?Sized> Phantom for core::marker::PhantomData<T> {}
trait ErasedElements {}
impl<T, A: core::alloc::Allocator> ErasedElements for std::vec::Vec<T, A> {}
impl<T, A: core::alloc::Allocator> ErasedElements for std::collections::VecDeque<T, A> {}
trait ArrayFacts {
    fn len(self: *const Self) -> usize;
}
impl<T, const N: usize> ArrayFacts for [T; N] {
    fn len(self: *const Self) -> usize {
        N
    }
}
trait Reference {}
impl<T: ?Sized> Reference for &T {}
impl<T: ?Sized> Reference for &mut T {}
trait Tuple {}
impl Tuple for () {}
macro_rules! tuples { ($($p:ident),+) => { impl<$($p),+> Tuple for ($($p,)+) {} }; }
tuples!(A);
tuples!(A, B);
tuples!(A, B, C);
tuples!(A, B, C, D);
tuples!(A, B, C, D, E);
tuples!(A, B, C, D, E, F);
tuples!(A, B, C, D, E, F, G);
tuples!(A, B, C, D, E, F, G, H);

#[rustc_comptime]
fn type_kind(id: TypeId) -> TypeKind {
    // The reflection MVP's Type::info writer ICEs even on the unit tuple.
    // Its separate fields/size intrinsics work, and tuple identity is exact.
    if id.trait_info_of::<dyn Tuple>().is_some() {
        TypeKind::Tuple
    } else {
        id.info().kind
    }
}

#[derive(Clone, Copy)]
struct Node {
    align: usize,
    kind: u8,
    size: usize,
    array_len: usize,
    array: Option<DynMetadata<dyn ArrayFacts>>,
    tagged: Option<DynMetadata<dyn Tagged>>,
    first_edge: u16,
    edge_count: u16,
}
const UNIT_DIAGNOSTIC: DynMetadata<dyn DiagnosticMeta> = const {
    TypeId::of::<()>()
        .trait_info_of::<dyn DiagnosticMeta>()
        .unwrap()
        .get_vtable()
};
const EMPTY_NODE: Node = Node {
    align: 1,
    kind: 0,
    size: 0,
    array_len: 0,
    array: None,
    tagged: None,
    first_edge: 0,
    edge_count: 0,
};

#[derive(Clone, Copy)]
struct Edge {
    name: &'static str,
    role: u8,
    variant: u16,
    offset: usize,
    target: u16,
}
const EMPTY_EDGE: Edge = Edge {
    name: "",
    role: 0,
    variant: 0,
    offset: 0,
    target: 0,
};

/// Contains only newly compiled metadata. Keep this outside persistent memory.
/// Construction is mandatory const evaluation; unsupported contracts fail builds.
pub struct Physical {
    nodes: &'static [Node],
    edges: &'static [Edge],
    interpretation: &'static [Interpretation],
}
#[derive(Clone, Copy)]
struct Interpretation {
    nyxus: Option<DynMetadata<dyn cdk_rsx_engine_nyxus::Interpretation>>,
    codec: Option<DynMetadata<dyn cdk_rsx_engine_hylix::Interpretation>>,
}
struct Builder {
    nodes: [Node; MAX_TYPES],
    edges: [Edge; MAX_EDGES],
    edge_count: usize,
}
impl Physical {
    /// Admission-only interpretation inputs compiled from the actual typed
    /// fields and logical generic payloads. Ordinary physical binding does not
    /// read this slice or perform this hashing.
    pub fn interpretation_digest(&self) -> [u8; 32] {
        let mut hash = Sha256::new();
        hash.update(b"cdk-rsx-typed-interpretation-v1\0");
        hash.update((self.interpretation.len() as u64).to_le_bytes());
        for entry in self.interpretation {
            if let Some(metadata) = entry.nyxus {
                let proof = core::ptr::from_raw_parts::<dyn cdk_rsx_engine_nyxus::Interpretation>(
                    core::ptr::null::<()>(),
                    metadata,
                );
                hash.update([1]);
                hash.update(proof.policy());
            }
            if let Some(metadata) = entry.codec {
                let proof = core::ptr::from_raw_parts::<dyn cdk_rsx_engine_hylix::Interpretation>(
                    core::ptr::null::<()>(),
                    metadata,
                );
                hash.update([2]);
                hash.update(proof.policy());
                hash.update((proof.size() as u64).to_le_bytes());
            }
            hash.update([0]);
        }
        hash.finalize().into()
    }
    /// Hash only physical facts and structural labels, never addresses/TypeIds.
    ///
    /// Call after passive-segment replay, before opening any retained allocator
    /// or module. This method allocates nothing and reads no retained pointer.
    pub fn digest(&self) -> [u8; 32] {
        let mut hash = Sha256::new();
        hash.update(b"cdk-rsx-physical-layout\0");
        hash.update(RECIPE_VERSION.to_le_bytes());
        hash.update((self.nodes.len() as u64).to_le_bytes());
        for node in self.nodes {
            hash.update([node.kind]);
            hash.update((node.size as u64).to_le_bytes());
            hash.update((node.align as u64).to_le_bytes());
            let array_len = if let Some(metadata) = node.array {
                let pointer =
                    core::ptr::from_raw_parts::<dyn ArrayFacts>(core::ptr::null::<()>(), metadata);
                pointer.len()
            } else {
                node.array_len
            };
            hash.update((array_len as u64).to_le_bytes());
            if let Some(metadata) = node.tagged {
                let pointer =
                    core::ptr::from_raw_parts::<dyn Tagged>(core::ptr::null::<()>(), metadata);
                let recipe = pointer.__cdk_rsx_tag_recipe();
                hash.update([recipe.representation as u8, 8, 0]); // width, unsigned
                hash.update((recipe.variants.len() as u64).to_le_bytes());
                assert!(
                    !recipe.variants.is_empty() && recipe.variants.len() <= 256,
                    "tag recipe case count"
                );
                let mut variants = 0;
                let mut used = [false; 256];
                for edge in &self.edges
                    [node.first_edge as usize..node.first_edge as usize + node.edge_count as usize]
                {
                    if edge.role == 4 {
                        let case = &recipe.variants[variants];
                        assert!(
                            edge.variant as usize == variants && edge.name == case.name,
                            "tag recipe case mismatch"
                        );
                        assert!(!used[case.value as usize], "tag recipe duplicate value");
                        used[case.value as usize] = true;
                        hash.update([case.value]);
                        hash.update((case.name.len() as u64).to_le_bytes());
                        hash.update(case.name.as_bytes());
                        variants += 1;
                    } else {
                        assert!(
                            !matches!(recipe.representation, TagRepresentation::U8),
                            "nullary tag recipe has data fields"
                        );
                        assert!(edge.offset >= 1, "tagged payload overlaps byte tag");
                    }
                }
                assert!(
                    variants == recipe.variants.len(),
                    "tag recipe variant count mismatch"
                );
                if matches!(recipe.representation, TagRepresentation::U8) {
                    assert!(
                        node.size == 1 && node.align == 1,
                        "nullary byte tag layout mismatch"
                    );
                }
            }
            hash.update((node.edge_count as u64).to_le_bytes());
            for edge in &self.edges
                [node.first_edge as usize..node.first_edge as usize + node.edge_count as usize]
            {
                hash.update([edge.role]);
                hash.update((edge.variant as u64).to_le_bytes());
                hash.update((edge.offset as u64).to_le_bytes());
                hash.update((edge.target as u64).to_le_bytes());
                hash.update((edge.name.len() as u64).to_le_bytes());
                hash.update(edge.name.as_bytes());
            }
        }
        hash.finalize().into()
    }
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

/// Explicit diagnostic catalog. Ordinary [`Physical`] catalogs retain no full
/// type names or name-method vtables. Neither names nor metadata are identity.
pub struct PhysicalDiagnostics {
    physical: Physical,
    names: &'static [DynMetadata<dyn DiagnosticMeta>],
}
impl PhysicalDiagnostics {
    /// The identical physical and interpretation certificates, without a second
    /// graph walk or a diagnostic contribution to either digest.
    pub fn physical(&self) -> &Physical {
        &self.physical
    }
    /// Visit full compiler type names with their exact target size/alignment.
    pub fn visit(&self, mut f: impl FnMut(&str, usize, usize)) {
        for (node, &metadata) in self.physical.nodes.iter().zip(self.names) {
            let pointer =
                core::ptr::from_raw_parts::<dyn DiagnosticMeta>(core::ptr::null::<()>(), metadata);
            // The sole implementation never dereferences its raw receiver.
            f(pointer.name(), node.size, node.align);
        }
    }
}

const fn same(a: TypeId, b: TypeId) -> bool {
    core::intrinsics::reflection::type_id_eq(a, b)
}
const fn text_eq(a: &str, b: &str) -> bool {
    let a = a.as_bytes();
    let b = b.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}
#[rustc_comptime]
fn unrestricted_zst(id: TypeId, depth: usize) -> bool {
    assert!(depth < MAX_DEPTH, "ABI ZST recursion limit");
    if !matches!(id.size(), Some(0)) {
        return false;
    }
    if id.trait_info_of::<dyn Phantom>().is_some() {
        return true;
    }
    if !matches!(type_kind(id), TypeKind::Struct | TypeKind::Tuple) {
        return false;
    }
    let mut field = 0;
    while field < id.fields(0) {
        if !unrestricted_zst(id.field(0, field).type_id(), depth + 1) {
            return false;
        }
        field += 1;
    }
    true
}

#[rustc_comptime]
fn has_null_niche(id: TypeId, depth: usize) -> bool {
    assert!(depth < MAX_DEPTH, "ABI niche recursion limit");
    if id.trait_info_of::<dyn NullNiche>().is_some() {
        // Wide pointers have metadata and are outside the initial contract.
        return matches!(id.size(), Some(size) if size == core::mem::size_of::<NonNull<()>>());
    }
    if !matches!(type_kind(id), TypeKind::Struct | TypeKind::Tuple) {
        return false;
    }
    let Some(size) = id.size() else {
        return false;
    };
    let mut occupied = 0;
    let mut niches = 0;
    let mut field = 0;
    while field < id.fields(0) {
        let child = id.field(0, field).type_id();
        let Some(child_size) = child.size() else {
            return false;
        };
        occupied += child_size;
        if child_size != 0 {
            if has_null_niche(child, depth + 1) {
                niches += 1;
            } else if !matches!(type_kind(child), TypeKind::Int | TypeKind::Float) {
                return false;
            }
        } else if !unrestricted_zst(child, depth + 1) {
            return false;
        }
        field += 1;
    }
    // Rust structs have disjoint nonzero fields. Equal occupied size proves
    // there is no padding available for an additional discriminator.
    occupied == size && niches == 1
}
#[rustc_comptime]
fn null_option(id: TypeId) -> bool {
    if id.variants() != 2 || id.fields(0) != 0 || id.fields(1) != 1 {
        return false;
    }
    if !text_eq(id.variant(0).name(), "None") || !text_eq(id.variant(1).name(), "Some") {
        return false;
    }
    let value = id.field(1, 0);
    value.offset() == 0 && size_equal(id, value.type_id()) && has_null_niche(value.type_id(), 0)
}
#[rustc_comptime]
fn size_equal(a: TypeId, b: TypeId) -> bool {
    match (a.size(), b.size()) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}
const fn intern(types: &mut [TypeId; MAX_TYPES], count: &mut usize, id: TypeId) -> usize {
    let mut i = 0;
    while i < *count {
        if same(types[i], id) {
            return i;
        }
        i += 1;
    }
    assert!(*count < MAX_TYPES, "ABI type graph exceeds capacity");
    let index = *count;
    types[index] = id;
    *count += 1;
    index
}
#[rustc_comptime]
fn edge(
    graph: &mut Builder,
    types: &mut [TypeId; MAX_TYPES],
    count: &mut usize,
    id: TypeId,
    name: &'static str,
    role: u8,
    variant: usize,
    offset: usize,
) {
    assert!(
        graph.edge_count < MAX_EDGES,
        "ABI field graph exceeds capacity"
    );
    let target = intern(types, count, id);
    graph.edges[graph.edge_count] = Edge {
        name,
        role,
        variant: catalog_index(variant),
        offset,
        target: catalog_index(target),
    };
    graph.edge_count += 1;
}

/// Compile the complete field/pointee/generic-element graph of a concrete root.
///
/// Use `const ABI: Physical = physical::<ConcreteRoot>();`. The initial recipe
/// supports sized data, Vec/Rc/BTreeMap internals and their sole-null Option
/// layouts, plus explicit enums carrying the `Tagged` derive. Other enums,
/// references, code, trait objects and unsized allocations fail const evaluation.
///
/// ```compile_fail
/// const BAD: cdk_rsx_memory_abi::Physical = cdk_rsx_memory_abi::physical::<Option<u64>>();
/// ```
/// ```compile_fail
/// const BAD: cdk_rsx_memory_abi::Physical = cdk_rsx_memory_abi::physical::<&'static str>();
/// ```
/// ```compile_fail
/// #[repr(C,u8)] enum Uncertified { No=0, Yes(u64)=1 }
/// const BAD: cdk_rsx_memory_abi::Physical = cdk_rsx_memory_abi::physical::<Uncertified>();
/// ```
#[rustc_comptime]
pub fn physical<T: 'static>() -> Physical {
    physical_type(TypeId::of::<T>())
}

/// Reflect an explicitly supplied private layout root, such as allocator
/// PageHeader metadata reached by arithmetic rather than by a saved pointer.
#[rustc_comptime]
pub fn physical_type(root: TypeId) -> Physical {
    build(root, false).physical
}

/// Compile full type names only when diagnostics are explicitly needed.
#[rustc_comptime]
pub fn physical_diagnostics<T: 'static>() -> PhysicalDiagnostics {
    physical_diagnostics_type(TypeId::of::<T>())
}

/// Diagnostic counterpart to [`physical_type`] for private layout roots.
#[rustc_comptime]
pub fn physical_diagnostics_type(root: TypeId) -> PhysicalDiagnostics {
    build(root, true)
}

#[rustc_comptime]
fn build(root: TypeId, diagnostics: bool) -> PhysicalDiagnostics {
    let mut types = [TypeId::of::<()>(); MAX_TYPES];
    let mut count = 1;
    let mut names = [UNIT_DIAGNOSTIC; MAX_TYPES];
    types[0] = root;
    let mut result = Builder {
        nodes: [EMPTY_NODE; MAX_TYPES],
        edges: [EMPTY_EDGE; MAX_EDGES],
        edge_count: 0,
    };
    let mut index = 0;
    while index < count {
        let id = types[index];
        assert!(
            id.trait_info_of::<dyn Reference>().is_none(),
            "borrowed/static references are not native data"
        );
        let Some(size) = id.size() else {
            panic!("unsized native ABI is not admitted");
        };
        let Some(layout) = id.trait_info_of::<dyn Layout>() else {
            panic!("native ABI alignment is unavailable");
        };
        let pointer =
            core::ptr::from_raw_parts::<dyn Layout>(core::ptr::null::<()>(), layout.get_vtable());
        // SAFETY: metadata is the compiler's actual vtable for this sized type.
        // align_of_val_raw reads only that metadata, never the null data pointer.
        let align = unsafe { core::mem::align_of_val_raw(pointer) };
        if diagnostics {
            names[index] = id
                .trait_info_of::<dyn DiagnosticMeta>()
                .unwrap()
                .get_vtable();
        }
        let nonnull = id.trait_info_of::<dyn NullNiche>().is_some();
        let tagged = if let Some(recipe) = id.trait_info_of::<dyn Tagged>() {
            assert!(
                matches!(type_kind(id), TypeKind::Enum),
                "Tagged recipe requires an enum"
            );
            Some(recipe.get_vtable())
        } else {
            None
        };
        let capacity = same(id, TypeId::of::<core::num::niche_types::UsizeNoHighBit>());
        let kind = if nonnull {
            12
        } else if capacity {
            11
        } else {
            match type_kind(id) {
                TypeKind::Tuple => 1,
                TypeKind::Array => 2,
                TypeKind::Struct => 3,
                TypeKind::Enum => {
                    if tagged.is_some() {
                        13
                    } else {
                        assert!(
                            null_option(id),
                            "native enum requires an explicit tagged representation"
                        );
                        4
                    }
                }
                TypeKind::Union => {
                    assert!(
                        id.trait_info_of::<dyn Uninit>().is_some(),
                        "native unions are not admitted"
                    );
                    5
                }
                TypeKind::Bool => 6,
                TypeKind::Char => 7,
                TypeKind::Int => 8,
                TypeKind::Float => 9,
                TypeKind::Pointer => 10,
                _ => panic!("references, code and unsupported native types are not admitted"),
            }
        };
        let first = result.edge_count;
        let phantom = id.trait_info_of::<dyn Phantom>().is_some();
        let mut array_len = 0;
        let mut array = None;
        if nonnull {
            assert!(
                size == core::mem::size_of::<NonNull<()>>(),
                "wide NonNull is not admitted"
            );
            assert!(
                id.fields(0) == 1 && id.field(0, 0).offset() == 0,
                "NonNull recipe mismatch"
            );
            assert!(
                size_equal(id, id.field(0, 0).type_id()),
                "NonNull field width mismatch"
            );
            let arguments = id.generics();
            assert!(arguments.len() == 1, "NonNull generic recipe mismatch");
            let Generic::Type(t) = &arguments[0] else {
                panic!("NonNull pointee type missing");
            };
            edge(
                &mut result,
                &mut types,
                &mut count,
                t.ty,
                "pointee",
                3,
                0,
                0,
            );
        } else if capacity {
            assert!(
                size == core::mem::size_of::<usize>(),
                "RawVec capacity width mismatch"
            );
            assert!(
                id.fields(0) == 1 && id.field(0, 0).offset() == 0,
                "RawVec capacity recipe mismatch"
            );
            assert!(
                size_equal(id, id.field(0, 0).type_id()),
                "RawVec capacity field width mismatch"
            );
            // Source-qualified validity range: 0..=isize::MAX. The private
            // pattern type is not yet exposed by the reflection MVP.
            array_len = isize::MAX as usize;
        } else if !phantom {
            match type_kind(id) {
                TypeKind::Tuple | TypeKind::Struct | TypeKind::Enum | TypeKind::Union => {
                    let mut variant = 0;
                    while variant < id.variants() {
                        if tagged.is_some() {
                            edge(
                                &mut result,
                                &mut types,
                                &mut count,
                                id,
                                id.variant(variant).name(),
                                4,
                                variant,
                                0,
                            );
                        }
                        let mut field = 0;
                        while field < id.fields(variant) {
                            let f = id.field(variant, field);
                            edge(
                                &mut result,
                                &mut types,
                                &mut count,
                                f.type_id(),
                                f.name(),
                                0,
                                variant,
                                f.offset(),
                            );
                            field += 1;
                        }
                        variant += 1;
                    }
                    // Vec's backing pointer is erased to u8; generic arguments
                    // are required to include its actual allocation element ABI.
                    if id.trait_info_of::<dyn ErasedElements>().is_some() {
                        let arguments = id.generics();
                        let mut argument = 0;
                        while argument < arguments.len() {
                            if let Generic::Type(t) = &arguments[argument] {
                                edge(
                                    &mut result,
                                    &mut types,
                                    &mut count,
                                    t.ty,
                                    "generic",
                                    1,
                                    argument,
                                    0,
                                );
                            }
                            argument += 1;
                        }
                    }
                }
                TypeKind::Array => {
                    let element = id.element_ty().unwrap();
                    let Some(element_size) = element.size() else {
                        panic!("array element layout unavailable");
                    };
                    if element_size != 0 {
                        // Rust arrays contain N contiguous elements, including
                        // each element's padding. Freeze N without a vtable.
                        assert!(size % element_size == 0, "array layout size mismatch");
                        array_len = size / element_size;
                    } else {
                        // Zero-sized elements carry no count in their size.
                        // Keep the sealed fallback; the reflection MVP's
                        // array_len intrinsic ICEs on private associated consts.
                        let Some(facts) = id.trait_info_of::<dyn ArrayFacts>() else {
                            panic!("array length unavailable");
                        };
                        array = Some(facts.get_vtable());
                    }
                    edge(
                        &mut result,
                        &mut types,
                        &mut count,
                        element,
                        "element",
                        2,
                        0,
                        0,
                    );
                }
                TypeKind::Pointer => {
                    assert!(
                        size == core::mem::size_of::<usize>(),
                        "wide native pointers are not admitted"
                    );
                    edge(
                        &mut result,
                        &mut types,
                        &mut count,
                        id.points_to().unwrap(),
                        "pointee",
                        3,
                        0,
                        0,
                    );
                }
                _ => {}
            }
        }
        result.nodes[index] = Node {
            align,
            kind,
            size,
            array_len,
            array,
            tagged,
            first_edge: catalog_index(first),
            edge_count: catalog_index(result.edge_count - first),
        };
        index += 1;
    }
    PhysicalDiagnostics {
        physical: Physical {
            nodes: freeze(&result.nodes, count),
            edges: freeze(&result.edges, result.edge_count),
            interpretation: interpretations(&types, count),
        },
        names: freeze(&names, if diagnostics { count } else { 0 }),
    }
}

// This scratch graph exists only in const evaluation. Its emitted result is a
// flat list of fresh policy metadata, separate from physical nodes/edges. In
// particular, a CodecCarrier seeds its encoded payload and its logical type
// parameters without claiming that decoded values are retained allocations.
const MAX_INTERPRETATION_TYPES: usize = 2048;
#[rustc_comptime]
fn interpretation_type(
    types: &mut [TypeId; MAX_INTERPRETATION_TYPES],
    count: &mut usize,
    id: TypeId,
) {
    let mut i = 0;
    while i < *count {
        if same(types[i], id) {
            return;
        }
        i += 1;
    }
    assert!(
        *count < MAX_INTERPRETATION_TYPES,
        "interpretation type graph exceeds capacity"
    );
    types[*count] = id;
    *count += 1;
}
#[rustc_comptime]
fn interpretations(
    physical: &[TypeId; MAX_TYPES],
    physical_count: usize,
) -> &'static [Interpretation] {
    // Native and encoded values have distinct interpretation contexts. A native
    // u64's incidental Codec implementation must not qualify a native-only root.
    let mut codec_types = [TypeId::of::<()>(); MAX_INTERPRETATION_TYPES];
    let mut codec_count = 0;
    let mut entries = [Interpretation {
        nyxus: None,
        codec: None,
    }; MAX_TYPES + MAX_INTERPRETATION_TYPES];
    let mut used = 0;
    let mut index = 0;
    while index < physical_count {
        let id = physical[index];
        if let Some(info) = id.trait_info_of::<dyn cdk_rsx_engine_nyxus::Interpretation>() {
            entries[used] = Interpretation {
                nyxus: Some(info.get_vtable()),
                codec: None,
            };
            used += 1;
        }
        if id
            .trait_info_of::<dyn cdk_rsx_engine_hylix::CodecCarrier>()
            .is_some()
        {
            let arguments = id.generics();
            assert!(
                arguments.len() == 1,
                "encoded carrier requires one logical Codec argument"
            );
            let Generic::Type(payload) = &arguments[0] else {
                panic!("encoded carrier logical argument must be a type");
            };
            assert!(
                payload
                    .ty
                    .trait_info_of::<dyn cdk_rsx_engine_hylix::Interpretation>()
                    .is_some(),
                "encoded carrier payload lacks a compiled Codec interpretation proof"
            );
            interpretation_type(&mut codec_types, &mut codec_count, payload.ty);
        }
        index += 1;
    }
    index = 0;
    while index < codec_count {
        let id = codec_types[index];
        if let Some(info) = id.trait_info_of::<dyn cdk_rsx_engine_hylix::Interpretation>() {
            assert!(
                used < entries.len(),
                "interpretation proof graph exceeds capacity"
            );
            entries[used] = Interpretation {
                nyxus: None,
                codec: Some(info.get_vtable()),
            };
            used += 1;
        }
        // The pinned reflection MVP cannot inspect this private pattern type's
        // generics or fields. Its value/layout is already qualified physically.
        if same(id, TypeId::of::<core::num::niche_types::UsizeNoHighBit>()) {
            index += 1;
            continue;
        }
        // This logical graph describes encoded values, without adding them to
        // the retained physical nodes/edges or collecting incidental native APIs.
        let arguments = id.generics();
        let mut argument = 0;
        while argument < arguments.len() {
            if let Generic::Type(value) = &arguments[argument] {
                interpretation_type(&mut codec_types, &mut codec_count, value.ty);
            }
            argument += 1;
        }
        if id.trait_info_of::<dyn NullNiche>().is_none() {
            match type_kind(id) {
                TypeKind::Struct | TypeKind::Tuple | TypeKind::Enum | TypeKind::Union => {
                    let mut variant = 0;
                    while variant < id.variants() {
                        let mut field = 0;
                        while field < id.fields(variant) {
                            interpretation_type(
                                &mut codec_types,
                                &mut codec_count,
                                id.field(variant, field).type_id(),
                            );
                            field += 1;
                        }
                        variant += 1;
                    }
                }
                TypeKind::Array => {
                    interpretation_type(
                        &mut codec_types,
                        &mut codec_count,
                        id.element_ty().unwrap(),
                    );
                }
                _ => {}
            }
        }
        index += 1;
    }
    freeze(&entries, used)
}

#[rustc_comptime]
fn freeze<T: Copy>(values: &[T], used: usize) -> &'static [T] {
    assert!(used <= values.len(), "ABI emitted record count");
    if used == 0 {
        return &[];
    }
    let bytes = core::mem::size_of::<T>() * used;
    assert!(bytes != 0, "ABI emitted records must have nonzero size");
    // SAFETY: this allocation exists only in const evaluation. Copy each live
    // initialized record once, then permanently freeze the allocation. There is
    // no mutable alias after const_make_global; nested references point only to
    // immutable compiler statics/vtables. No runtime allocator is invoked.
    unsafe {
        let pointer =
            core::intrinsics::const_allocate(bytes, core::mem::align_of::<T>()).cast::<T>();
        let mut i = 0;
        while i < used {
            pointer.add(i).write(values[i]);
            i += 1;
        }
        let frozen = core::intrinsics::const_make_global(pointer.cast::<u8>()).cast::<T>();
        core::slice::from_raw_parts(frozen, used)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        collections::{BTreeMap, BTreeSet},
        rc::Rc,
    };
    #[allow(dead_code)]
    struct Root {
        vector: Vec<u64>,
        map: BTreeMap<u64, u64>,
        shared: Rc<u64>,
    }
    const ROOT: PhysicalDiagnostics = physical_diagnostics::<Root>();
    #[test]
    fn reaches_private_allocation_layouts_and_alignments() {
        let mut saw = [false; 4];
        ROOT.visit(|name, size, align| {
            assert!(align.is_power_of_two());
            assert!(size.is_multiple_of(align));
            saw[0] |= name.contains("RawVecInner");
            saw[1] |= name.contains("RcInner<u64>");
            saw[2] |= name.contains("LeafNode<u64, u64>");
            saw[3] |= name.contains("InternalNode<u64, u64>");
        });
        assert_eq!(saw, [true; 4]);
        assert_eq!(ROOT.physical().digest(), ROOT.physical().digest());
    }
    #[test]
    fn diagnostics_preserve_exact_catalog_and_compiler_alignment() {
        const PLAIN: Physical = physical::<Root>();
        assert_eq!(PLAIN.digest(), ROOT.physical().digest());
        assert_eq!(
            PLAIN.interpretation_digest(),
            ROOT.physical().interpretation_digest()
        );
        assert_eq!(PLAIN.node_count(), ROOT.names.len());
        for (node, metadata) in PLAIN.nodes.iter().zip(ROOT.names) {
            // This is the former digest's alignment source, independent from
            // the scalar now frozen by align_of_val_raw in const evaluation.
            assert_eq!(node.align, metadata.align_of());
            assert_eq!(node.size, metadata.size_of());
        }
        const WITHOUT_NAMES: PhysicalDiagnostics = build(TypeId::of::<Root>(), false);
        assert!(WITHOUT_NAMES.names.is_empty());
        assert_eq!(PLAIN.digest(), WITHOUT_NAMES.physical().digest());
    }
    #[test]
    #[cfg(target_pointer_width = "64")]
    fn bounded_catalog_records_are_compact_and_keep_the_legacy_digest() {
        #[repr(C)]
        struct Record {
            value: u64,
        }
        const ABI: Physical = physical::<Vec<Record>>();
        assert_eq!(core::mem::size_of::<Node>(), 48);
        assert_eq!(core::mem::size_of::<Edge>(), 32);
        // Exact native64 digest captured by the pinned compiler from the
        // pre-narrowing catalog. Nominal type names do not enter this recipe.
        assert_eq!(
            ABI.digest(),
            [
                0xc3, 0x45, 0x42, 0xea, 0x96, 0xde, 0x78, 0x94, 0x62, 0xb8, 0xc4, 0x07, 0x4d, 0xcd,
                0x02, 0x4d, 0x14, 0xb3, 0xfc, 0xef, 0xe9, 0xa2, 0x20, 0x20, 0x29, 0x99, 0x16, 0x00,
                0x70, 0xa5, 0x0d, 0x68,
            ]
        );
    }
    #[test]
    fn field_order_and_element_shape_change_digest() {
        #[allow(dead_code)]
        #[repr(C)]
        struct A {
            first: u64,
            second: u32,
        }
        #[allow(dead_code)]
        #[repr(C)]
        struct B {
            second: u32,
            first: u64,
        }
        const A: Physical = physical::<A>();
        const B: Physical = physical::<B>();
        const X: Physical = physical::<Vec<u64>>();
        const Y: Physical = physical::<Vec<u32>>();
        assert_ne!(A.digest(), B.digest());
        assert_ne!(X.digest(), Y.digest());
    }
    #[test]
    fn actual_private_alignment_is_included() {
        #[allow(dead_code)]
        #[repr(align(32))]
        struct Aligned(u64);
        const A: PhysicalDiagnostics = physical_diagnostics::<Vec<Aligned>>();
        let mut saw = false;
        A.visit(|name, _, align| {
            if name.ends_with("::Aligned") {
                assert_eq!(align, 32);
                saw = true;
            }
        });
        assert!(saw);
    }
    #[test]
    fn zero_sized_set_values_and_array_lengths_are_certified() {
        const SET: Physical = physical::<BTreeSet<u64>>();
        const A: Physical = physical::<[(); 11]>();
        const B: Physical = physical::<[(); 12]>();
        assert_ne!(A.digest(), B.digest());
        assert!(SET.nodes.iter().any(|node| {
            node.size == 0
                && node.array.is_some_and(|metadata| {
                    core::ptr::from_raw_parts::<dyn ArrayFacts>(core::ptr::null::<()>(), metadata)
                        .len()
                        == 11
                })
        }));
    }
    #[test]
    fn nonzero_sized_array_counts_are_frozen_including_empty_and_padded_elements() {
        #[allow(dead_code)]
        #[repr(C, align(64))]
        struct Padded {
            value: u8,
        }
        const PADDED: Physical = physical::<[Padded; 3]>();
        const EMPTY: Physical = physical::<[Padded; 0]>();
        assert_eq!(PADDED.nodes[0].size, 3 * size_of::<Padded>());
        assert_eq!(PADDED.nodes[0].align, 64);
        assert_eq!(PADDED.nodes[0].array_len, 3);
        assert!(PADDED.nodes[0].array.is_none());
        assert_eq!(EMPTY.nodes[0].size, 0);
        assert_eq!(EMPTY.nodes[0].array_len, 0);
        assert!(EMPTY.nodes[0].array.is_none());

        // Actual private BTree arrays use associated-constant lengths. Recover
        // their count without the reflection MVP's array_len intrinsic.
        const TREE: Physical = physical::<BTreeMap<u64, u64>>();
        assert!(TREE.nodes.iter().all(|node| node.array.is_none()));
        assert!(
            TREE.nodes
                .iter()
                .any(|node| node.kind == 2 && node.array_len == 11)
        );
    }
    #[test]
    fn aligned_and_nested_zero_sized_elements_keep_the_exact_count_fallback() {
        #[repr(align(64))]
        struct Zero;
        const A: Physical = physical::<[Zero; 7]>();
        const B: Physical = physical::<[Zero; 8]>();
        const NESTED: Physical = physical::<[[u64; 0]; 7]>();
        assert_eq!(A.nodes[0].size, 0);
        assert_eq!(A.nodes[0].align, 64);
        assert!(A.nodes[0].array.is_some());
        assert!(NESTED.nodes[0].array.is_some());
        assert_ne!(A.digest(), B.digest());
        assert_eq!(NESTED.nodes[1].array_len, 0);
        assert!(NESTED.nodes[1].array.is_none());
    }
    #[test]
    fn refcell_infrastructure_is_part_of_the_measured_graph() {
        const CELL: PhysicalDiagnostics =
            physical_diagnostics::<core::cell::RefCell<(u64, Vec<u64>)>>();
        let mut cell = false;
        let mut inner = false;
        CELL.visit(|name, _, _| {
            cell |= name.starts_with("core::cell::RefCell<");
            inner |= name.starts_with("core::cell::UnsafeCell<");
        });
        assert!(cell && inner);
    }
    #[test]
    fn semantic_dependencies_change_independently_of_layout() {
        const FIRST: [u8; 32] = semantic_source(
            "owner::memory::v1",
            &["struct Key(u64);", "self.0.cmp(&other.0)"],
        );
        const REVERSED: [u8; 32] = semantic_source(
            "owner::memory::v1",
            &["struct Key(u64);", "other.0.cmp(&self.0)"],
        );
        assert_ne!(FIRST, REVERSED);
        const PARENT: [u8; 32] = semantic_contract("tree::v1", &["tree"], &[FIRST]);
        const CHANGED: [u8; 32] = semantic_contract("tree::v1", &["tree"], &[REVERSED]);
        const DOUBLED: [u8; 32] = semantic_contract("tree::v1", &["tree"], &[FIRST, FIRST]);
        assert_ne!(PARENT, CHANGED);
        assert_ne!(PARENT, DOUBLED);
    }
    #[test]
    fn uninhabited_zst_wrappers_do_not_prove_a_sole_null_niche() {
        #[allow(dead_code)]
        enum Never {}
        #[allow(dead_code)]
        struct Wrapped(Never);
        const SAFE: bool = unrestricted_zst(TypeId::of::<core::marker::PhantomData<Never>>(), 0);
        const BAD: bool = unrestricted_zst(TypeId::of::<Wrapped>(), 0);
        assert!(SAFE);
        assert!(!BAD);
    }
    #[test]
    fn explicit_tags_and_generic_payload_layouts_are_checked() {
        #[allow(dead_code)]
        #[repr(C, u8)]
        #[derive(Tagged)]
        enum Packet<T> {
            None = 0,
            Some(T) = 1,
        }
        #[allow(dead_code)]
        #[repr(C, u8)]
        #[derive(Tagged)]
        enum Changed<T> {
            None = 0,
            Some(T) = 7,
        }
        const WIDE: Physical = physical::<Packet<u64>>();
        const NARROW: Physical = physical::<Packet<u32>>();
        const CHANGED: Physical = physical::<Changed<u64>>();
        assert_ne!(WIDE.digest(), NARROW.digest());
        assert_ne!(WIDE.digest(), CHANGED.digest());
        let payload = Packet::Some(91u64);
        // Only the initialized source-controlled tag byte is read, no padding.
        assert_eq!(unsafe { (&raw const payload).cast::<u8>().read() }, 1);
        assert!(
            WIDE.edges
                .iter()
                .any(|e| e.role == 0 && e.variant == 1 && e.offset >= 1)
        );
    }
    #[test]
    fn nullary_byte_tags_have_no_unmeasured_discriminator() {
        #[allow(dead_code)]
        #[repr(u8)]
        #[derive(Tagged)]
        enum First {
            Running = 3,
            Done = 19,
        }
        #[allow(dead_code)]
        #[repr(u8)]
        #[derive(Tagged)]
        enum Second {
            Running = 3,
            Done = 20,
        }
        const FIRST: Physical = physical::<First>();
        const SECOND: Physical = physical::<Second>();
        assert_eq!(core::mem::size_of::<First>(), 1);
        assert_eq!(First::Done as u8, 19);
        assert_ne!(FIRST.digest(), SECOND.digest());
    }
}
