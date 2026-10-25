#![allow(dead_code)]
mod baseline {
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
trait Memory {}
struct StoreId([u8; 16]);
struct OwnerId(u64);
#[repr(u64)]
enum Storage { Retained = 0, Stable = 1 << 63 }
struct ResourceId {
    pub(crate) store: StoreId,
    pub(crate) slot: u64,
    pub(crate) serial: u64,
}
struct BlockId {
    pub offset: u64,
    pub incarnation: u64,
}
struct ResourceMeta {
    pub kind: u32,
    pub schema: u64,
    pub root: Option<BlockId>,
    pub len: u64,
    pub aux: [u64; 4],
    pub revision: u64,
}
struct ObjectType {
    pub kind: u32,
    pub schema: u64,
    pub size: usize,
}
struct ObjectAccess {
    layout: ObjectType,
    root: Option<BlockId>,
}
struct AllocationGroup {
    pub(super) resource: ResourceId,
    pub(super) block: BlockId,
}
struct Descriptor {
    serial: u64,
    owner: u64,
    state: u64,
    meta: ResourceMeta,
    head: Option<BlockId>,
    edges: Option<BlockId>,
    inbound: u64,
    next_free: u64,
    edge_count: u64,
    owner_next: u64,
    incoming: Option<BlockId>,
    storage: Storage,
    disposal: bool,
    kind_next: u64,
    kind_prev: u64,
    reference_depth: Option<u32>,
    pools: Option<BlockId>,
}
struct Block {
    order: u64,
    incarnation: u64,
    resource: ResourceId,
    len: u64,
    prev: u64,
    next: u64,
    flags: u64,
    group: Option<AllocationGroup>,
}
struct VecMemory {
    bytes: Vec<u8>,
}
impl Memory for VecMemory {}
struct InlineCache<K, V> {
    first: Option<(K, V)>,
    rest: BTreeMap<K, V>,
}
struct Store<M: Memory> {
    memory: M,
    id: StoreId,
    actor_owner: Option<OwnerId>,
    // Derived, bounded caches of immutable metadata locations. No startup scan.
    descriptor_pages: RefCell<InlineCache<u64, u64>>,
    owner_records: RefCell<InlineCache<OwnerId, u64>>,
    // Append-only geometry admitted once at open and updated by arena growth.
    // Allocation liveness is mutable and remains independently checked.
    arena_counts: [u64; 2],
}
struct Read<'a, M: Memory> {
    store: &'a Store<M>,
    owner: OwnerId,
    cache: RefCell<ReadCache>,
    scratch: RefCell<Vec<u8>>,
}
struct ReadCache {
    descriptors: InlineCache<ResourceId, Descriptor>,
    blocks: InlineCache<(ResourceId, BlockId), Block>,
    objects: InlineCache<ResourceId, ObjectAccess>,
}
struct Write<'a, M: Memory> {
    store: &'a mut Store<M>,
    owner: OwnerId,
    descriptors: RefCell<InlineCache<u64, Descriptor>>,
    block_reads: RefCell<InlineCache<(ResourceId, BlockId), (u64, u64)>>,
    object_reads: RefCell<InlineCache<ResourceId, ObjectAccess>>,
    scratch: RefCell<Vec<u8>>,
    pending_disposals: BTreeSet<ResourceId>,
    storage: Storage,
    private_pools: InlineCache<(ResourceId, u64), BlockId>,
}

pub fn print_sizes() {
println!("baseline,Descriptor,{},{}", std::mem::size_of::<Descriptor>(), std::mem::align_of::<Descriptor>());
println!("baseline,Block,{},{}", std::mem::size_of::<Block>(), std::mem::align_of::<Block>());
println!("baseline,ObjectAccess,{},{}", std::mem::size_of::<ObjectAccess>(), std::mem::align_of::<ObjectAccess>());
println!("baseline,InlineCache<u64; u64>,{},{}", std::mem::size_of::<InlineCache<u64, u64>>(), std::mem::align_of::<InlineCache<u64, u64>>());
println!("baseline,InlineCache<ResourceId; Descriptor>,{},{}", std::mem::size_of::<InlineCache<ResourceId, Descriptor>>(), std::mem::align_of::<InlineCache<ResourceId, Descriptor>>());
println!("baseline,InlineCache<(ResourceId; BlockId); Block>,{},{}", std::mem::size_of::<InlineCache<(ResourceId, BlockId), Block>>(), std::mem::align_of::<InlineCache<(ResourceId, BlockId), Block>>());
println!("baseline,InlineCache<(ResourceId; BlockId); (u64;u64)>,{},{}", std::mem::size_of::<InlineCache<(ResourceId, BlockId), (u64,u64)>>(), std::mem::align_of::<InlineCache<(ResourceId, BlockId), (u64,u64)>>());
println!("baseline,InlineCache<ResourceId; ObjectAccess>,{},{}", std::mem::size_of::<InlineCache<ResourceId, ObjectAccess>>(), std::mem::align_of::<InlineCache<ResourceId, ObjectAccess>>());
println!("baseline,ReadCache,{},{}", std::mem::size_of::<ReadCache>(), std::mem::align_of::<ReadCache>());
println!("baseline,Store<VecMemory>,{},{}", std::mem::size_of::<Store<VecMemory>>(), std::mem::align_of::<Store<VecMemory>>());
println!("baseline,Read<'static;VecMemory>,{},{}", std::mem::size_of::<Read<'static,VecMemory>>(), std::mem::align_of::<Read<'static,VecMemory>>());
println!("baseline,Write<'static;VecMemory>,{},{}", std::mem::size_of::<Write<'static,VecMemory>>(), std::mem::align_of::<Write<'static,VecMemory>>());
}
}
mod compact_read {
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
trait Memory {}
struct StoreId([u8; 16]);
struct OwnerId(u64);
#[repr(u64)]
enum Storage { Retained = 0, Stable = 1 << 63 }
struct ResourceId {
    pub(crate) store: StoreId,
    pub(crate) slot: u64,
    pub(crate) serial: u64,
}
struct BlockId {
    pub offset: u64,
    pub incarnation: u64,
}
struct ResourceMeta {
    pub kind: u32,
    pub schema: u64,
    pub root: Option<BlockId>,
    pub len: u64,
    pub aux: [u64; 4],
    pub revision: u64,
}
struct ObjectType {
    pub kind: u32,
    pub schema: u64,
    pub size: usize,
}
struct ObjectAccess {
    layout: ObjectType,
    root: Option<BlockId>,
}
struct AllocationGroup {
    pub(super) resource: ResourceId,
    pub(super) block: BlockId,
}
struct Descriptor {
    serial: u64,
    owner: u64,
    state: u64,
    meta: ResourceMeta,
    head: Option<BlockId>,
    edges: Option<BlockId>,
    inbound: u64,
    next_free: u64,
    edge_count: u64,
    owner_next: u64,
    incoming: Option<BlockId>,
    storage: Storage,
    disposal: bool,
    kind_next: u64,
    kind_prev: u64,
    reference_depth: Option<u32>,
    pools: Option<BlockId>,
}
struct Block {
    order: u64,
    incarnation: u64,
    resource: ResourceId,
    len: u64,
    prev: u64,
    next: u64,
    flags: u64,
    group: Option<AllocationGroup>,
}
struct VecMemory {
    bytes: Vec<u8>,
}
impl Memory for VecMemory {}
struct InlineCache<K, V> {
    first: Option<(K, V)>,
    rest: BTreeMap<K, V>,
}
struct Store<M: Memory> {
    memory: M,
    id: StoreId,
    actor_owner: Option<OwnerId>,
    // Derived, bounded caches of immutable metadata locations. No startup scan.
    descriptor_pages: RefCell<InlineCache<u64, u64>>,
    owner_records: RefCell<InlineCache<OwnerId, u64>>,
    // Append-only geometry admitted once at open and updated by arena growth.
    // Allocation liveness is mutable and remains independently checked.
    arena_counts: [u64; 2],
}
struct Read<'a, M: Memory> {
    store: &'a Store<M>,
    owner: OwnerId,
    cache: RefCell<ReadCache>,
    scratch: RefCell<Vec<u8>>,
}
struct ReadCache {
    descriptors: InlineCache<ResourceId, Descriptor>,
    blocks: InlineCache<(ResourceId, BlockId), (u64, u64)>,
    objects: InlineCache<ResourceId, ObjectAccess>,
}
struct Write<'a, M: Memory> {
    store: &'a mut Store<M>,
    owner: OwnerId,
    descriptors: RefCell<InlineCache<u64, Descriptor>>,
    block_reads: RefCell<InlineCache<(ResourceId, BlockId), (u64, u64)>>,
    object_reads: RefCell<InlineCache<ResourceId, ObjectAccess>>,
    scratch: RefCell<Vec<u8>>,
    pending_disposals: BTreeSet<ResourceId>,
    storage: Storage,
    private_pools: InlineCache<(ResourceId, u64), BlockId>,
}

pub fn print_sizes() {
println!("compact_read,Descriptor,{},{}", std::mem::size_of::<Descriptor>(), std::mem::align_of::<Descriptor>());
println!("compact_read,Block,{},{}", std::mem::size_of::<Block>(), std::mem::align_of::<Block>());
println!("compact_read,ObjectAccess,{},{}", std::mem::size_of::<ObjectAccess>(), std::mem::align_of::<ObjectAccess>());
println!("compact_read,InlineCache<u64; u64>,{},{}", std::mem::size_of::<InlineCache<u64, u64>>(), std::mem::align_of::<InlineCache<u64, u64>>());
println!("compact_read,InlineCache<ResourceId; Descriptor>,{},{}", std::mem::size_of::<InlineCache<ResourceId, Descriptor>>(), std::mem::align_of::<InlineCache<ResourceId, Descriptor>>());
println!("compact_read,InlineCache<(ResourceId; BlockId); Block>,{},{}", std::mem::size_of::<InlineCache<(ResourceId, BlockId), Block>>(), std::mem::align_of::<InlineCache<(ResourceId, BlockId), Block>>());
println!("compact_read,InlineCache<(ResourceId; BlockId); (u64;u64)>,{},{}", std::mem::size_of::<InlineCache<(ResourceId, BlockId), (u64,u64)>>(), std::mem::align_of::<InlineCache<(ResourceId, BlockId), (u64,u64)>>());
println!("compact_read,InlineCache<ResourceId; ObjectAccess>,{},{}", std::mem::size_of::<InlineCache<ResourceId, ObjectAccess>>(), std::mem::align_of::<InlineCache<ResourceId, ObjectAccess>>());
println!("compact_read,ReadCache,{},{}", std::mem::size_of::<ReadCache>(), std::mem::align_of::<ReadCache>());
println!("compact_read,Store<VecMemory>,{},{}", std::mem::size_of::<Store<VecMemory>>(), std::mem::align_of::<Store<VecMemory>>());
println!("compact_read,Read<'static;VecMemory>,{},{}", std::mem::size_of::<Read<'static,VecMemory>>(), std::mem::align_of::<Read<'static,VecMemory>>());
println!("compact_read,Write<'static;VecMemory>,{},{}", std::mem::size_of::<Write<'static,VecMemory>>(), std::mem::align_of::<Write<'static,VecMemory>>());
}
}
mod inline_four {
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
trait Memory {}
struct StoreId([u8; 16]);
struct OwnerId(u64);
#[repr(u64)]
enum Storage { Retained = 0, Stable = 1 << 63 }
struct ResourceId {
    pub(crate) store: StoreId,
    pub(crate) slot: u64,
    pub(crate) serial: u64,
}
struct BlockId {
    pub offset: u64,
    pub incarnation: u64,
}
struct ResourceMeta {
    pub kind: u32,
    pub schema: u64,
    pub root: Option<BlockId>,
    pub len: u64,
    pub aux: [u64; 4],
    pub revision: u64,
}
struct ObjectType {
    pub kind: u32,
    pub schema: u64,
    pub size: usize,
}
struct ObjectAccess {
    layout: ObjectType,
    root: Option<BlockId>,
}
struct AllocationGroup {
    pub(super) resource: ResourceId,
    pub(super) block: BlockId,
}
struct Descriptor {
    serial: u64,
    owner: u64,
    state: u64,
    meta: ResourceMeta,
    head: Option<BlockId>,
    edges: Option<BlockId>,
    inbound: u64,
    next_free: u64,
    edge_count: u64,
    owner_next: u64,
    incoming: Option<BlockId>,
    storage: Storage,
    disposal: bool,
    kind_next: u64,
    kind_prev: u64,
    reference_depth: Option<u32>,
    pools: Option<BlockId>,
}
struct Block {
    order: u64,
    incarnation: u64,
    resource: ResourceId,
    len: u64,
    prev: u64,
    next: u64,
    flags: u64,
    group: Option<AllocationGroup>,
}
struct VecMemory {
    bytes: Vec<u8>,
}
impl Memory for VecMemory {}
const INLINE_CACHE_ENTRIES: usize = 4;
struct InlineCache<K, V> {
    inline: [Option<(K, V)>; INLINE_CACHE_ENTRIES],
    rest: BTreeMap<K, V>,
}
struct Store<M: Memory> {
    memory: M,
    id: StoreId,
    actor_owner: Option<OwnerId>,
    // Derived, bounded caches of immutable metadata locations. No startup scan.
    descriptor_pages: RefCell<InlineCache<u64, u64>>,
    owner_records: RefCell<InlineCache<OwnerId, u64>>,
    // Append-only geometry admitted once at open and updated by arena growth.
    // Allocation liveness is mutable and remains independently checked.
    arena_counts: [u64; 2],
}
struct Read<'a, M: Memory> {
    store: &'a Store<M>,
    owner: OwnerId,
    cache: RefCell<ReadCache>,
    scratch: RefCell<Vec<u8>>,
}
struct ReadCache {
    descriptors: InlineCache<ResourceId, Descriptor>,
    blocks: InlineCache<(ResourceId, BlockId), Block>,
    objects: InlineCache<ResourceId, ObjectAccess>,
}
struct Write<'a, M: Memory> {
    store: &'a mut Store<M>,
    owner: OwnerId,
    descriptors: RefCell<InlineCache<u64, Descriptor>>,
    block_reads: RefCell<InlineCache<(ResourceId, BlockId), (u64, u64)>>,
    object_reads: RefCell<InlineCache<ResourceId, ObjectAccess>>,
    scratch: RefCell<Vec<u8>>,
    pending_disposals: BTreeSet<ResourceId>,
    storage: Storage,
    private_pools: InlineCache<(ResourceId, u64), BlockId>,
}

pub fn print_sizes() {
println!("inline_four,Descriptor,{},{}", std::mem::size_of::<Descriptor>(), std::mem::align_of::<Descriptor>());
println!("inline_four,Block,{},{}", std::mem::size_of::<Block>(), std::mem::align_of::<Block>());
println!("inline_four,ObjectAccess,{},{}", std::mem::size_of::<ObjectAccess>(), std::mem::align_of::<ObjectAccess>());
println!("inline_four,InlineCache<u64; u64>,{},{}", std::mem::size_of::<InlineCache<u64, u64>>(), std::mem::align_of::<InlineCache<u64, u64>>());
println!("inline_four,InlineCache<ResourceId; Descriptor>,{},{}", std::mem::size_of::<InlineCache<ResourceId, Descriptor>>(), std::mem::align_of::<InlineCache<ResourceId, Descriptor>>());
println!("inline_four,InlineCache<(ResourceId; BlockId); Block>,{},{}", std::mem::size_of::<InlineCache<(ResourceId, BlockId), Block>>(), std::mem::align_of::<InlineCache<(ResourceId, BlockId), Block>>());
println!("inline_four,InlineCache<(ResourceId; BlockId); (u64;u64)>,{},{}", std::mem::size_of::<InlineCache<(ResourceId, BlockId), (u64,u64)>>(), std::mem::align_of::<InlineCache<(ResourceId, BlockId), (u64,u64)>>());
println!("inline_four,InlineCache<ResourceId; ObjectAccess>,{},{}", std::mem::size_of::<InlineCache<ResourceId, ObjectAccess>>(), std::mem::align_of::<InlineCache<ResourceId, ObjectAccess>>());
println!("inline_four,ReadCache,{},{}", std::mem::size_of::<ReadCache>(), std::mem::align_of::<ReadCache>());
println!("inline_four,Store<VecMemory>,{},{}", std::mem::size_of::<Store<VecMemory>>(), std::mem::align_of::<Store<VecMemory>>());
println!("inline_four,Read<'static;VecMemory>,{},{}", std::mem::size_of::<Read<'static,VecMemory>>(), std::mem::align_of::<Read<'static,VecMemory>>());
println!("inline_four,Write<'static;VecMemory>,{},{}", std::mem::size_of::<Write<'static,VecMemory>>(), std::mem::align_of::<Write<'static,VecMemory>>());
}
}
mod compact_inline_four {
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
trait Memory {}
struct StoreId([u8; 16]);
struct OwnerId(u64);
#[repr(u64)]
enum Storage { Retained = 0, Stable = 1 << 63 }
struct ResourceId {
    pub(crate) store: StoreId,
    pub(crate) slot: u64,
    pub(crate) serial: u64,
}
struct BlockId {
    pub offset: u64,
    pub incarnation: u64,
}
struct ResourceMeta {
    pub kind: u32,
    pub schema: u64,
    pub root: Option<BlockId>,
    pub len: u64,
    pub aux: [u64; 4],
    pub revision: u64,
}
struct ObjectType {
    pub kind: u32,
    pub schema: u64,
    pub size: usize,
}
struct ObjectAccess {
    layout: ObjectType,
    root: Option<BlockId>,
}
struct AllocationGroup {
    pub(super) resource: ResourceId,
    pub(super) block: BlockId,
}
struct Descriptor {
    serial: u64,
    owner: u64,
    state: u64,
    meta: ResourceMeta,
    head: Option<BlockId>,
    edges: Option<BlockId>,
    inbound: u64,
    next_free: u64,
    edge_count: u64,
    owner_next: u64,
    incoming: Option<BlockId>,
    storage: Storage,
    disposal: bool,
    kind_next: u64,
    kind_prev: u64,
    reference_depth: Option<u32>,
    pools: Option<BlockId>,
}
struct Block {
    order: u64,
    incarnation: u64,
    resource: ResourceId,
    len: u64,
    prev: u64,
    next: u64,
    flags: u64,
    group: Option<AllocationGroup>,
}
struct VecMemory {
    bytes: Vec<u8>,
}
impl Memory for VecMemory {}
const INLINE_CACHE_ENTRIES: usize = 4;
struct InlineCache<K, V> {
    inline: [Option<(K, V)>; INLINE_CACHE_ENTRIES],
    rest: BTreeMap<K, V>,
}
struct Store<M: Memory> {
    memory: M,
    id: StoreId,
    actor_owner: Option<OwnerId>,
    // Derived, bounded caches of immutable metadata locations. No startup scan.
    descriptor_pages: RefCell<InlineCache<u64, u64>>,
    owner_records: RefCell<InlineCache<OwnerId, u64>>,
    // Append-only geometry admitted once at open and updated by arena growth.
    // Allocation liveness is mutable and remains independently checked.
    arena_counts: [u64; 2],
}
struct Read<'a, M: Memory> {
    store: &'a Store<M>,
    owner: OwnerId,
    cache: RefCell<ReadCache>,
    scratch: RefCell<Vec<u8>>,
}
struct ReadCache {
    descriptors: InlineCache<ResourceId, Descriptor>,
    blocks: InlineCache<(ResourceId, BlockId), (u64, u64)>,
    objects: InlineCache<ResourceId, ObjectAccess>,
}
struct Write<'a, M: Memory> {
    store: &'a mut Store<M>,
    owner: OwnerId,
    descriptors: RefCell<InlineCache<u64, Descriptor>>,
    block_reads: RefCell<InlineCache<(ResourceId, BlockId), (u64, u64)>>,
    object_reads: RefCell<InlineCache<ResourceId, ObjectAccess>>,
    scratch: RefCell<Vec<u8>>,
    pending_disposals: BTreeSet<ResourceId>,
    storage: Storage,
    private_pools: InlineCache<(ResourceId, u64), BlockId>,
}

pub fn print_sizes() {
println!("compact_inline_four,Descriptor,{},{}", std::mem::size_of::<Descriptor>(), std::mem::align_of::<Descriptor>());
println!("compact_inline_four,Block,{},{}", std::mem::size_of::<Block>(), std::mem::align_of::<Block>());
println!("compact_inline_four,ObjectAccess,{},{}", std::mem::size_of::<ObjectAccess>(), std::mem::align_of::<ObjectAccess>());
println!("compact_inline_four,InlineCache<u64; u64>,{},{}", std::mem::size_of::<InlineCache<u64, u64>>(), std::mem::align_of::<InlineCache<u64, u64>>());
println!("compact_inline_four,InlineCache<ResourceId; Descriptor>,{},{}", std::mem::size_of::<InlineCache<ResourceId, Descriptor>>(), std::mem::align_of::<InlineCache<ResourceId, Descriptor>>());
println!("compact_inline_four,InlineCache<(ResourceId; BlockId); Block>,{},{}", std::mem::size_of::<InlineCache<(ResourceId, BlockId), Block>>(), std::mem::align_of::<InlineCache<(ResourceId, BlockId), Block>>());
println!("compact_inline_four,InlineCache<(ResourceId; BlockId); (u64;u64)>,{},{}", std::mem::size_of::<InlineCache<(ResourceId, BlockId), (u64,u64)>>(), std::mem::align_of::<InlineCache<(ResourceId, BlockId), (u64,u64)>>());
println!("compact_inline_four,InlineCache<ResourceId; ObjectAccess>,{},{}", std::mem::size_of::<InlineCache<ResourceId, ObjectAccess>>(), std::mem::align_of::<InlineCache<ResourceId, ObjectAccess>>());
println!("compact_inline_four,ReadCache,{},{}", std::mem::size_of::<ReadCache>(), std::mem::align_of::<ReadCache>());
println!("compact_inline_four,Store<VecMemory>,{},{}", std::mem::size_of::<Store<VecMemory>>(), std::mem::align_of::<Store<VecMemory>>());
println!("compact_inline_four,Read<'static;VecMemory>,{},{}", std::mem::size_of::<Read<'static,VecMemory>>(), std::mem::align_of::<Read<'static,VecMemory>>());
println!("compact_inline_four,Write<'static;VecMemory>,{},{}", std::mem::size_of::<Write<'static,VecMemory>>(), std::mem::align_of::<Write<'static,VecMemory>>());
}
}
fn main() { println!("variant,type,size,alignment"); baseline::print_sizes(); compact_read::print_sizes(); inline_four::print_sizes(); compact_inline_four::print_sizes(); }
