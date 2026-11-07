// One owning, reusable node image. The typed three-byte row codec and slot
// allocator are explicit checked lower instances, not the production Arena.
use core::marker::PhantomData;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block(usize);
impl Block {
    pub const NULL: Self = Self(0);
    pub const SIZE: usize = 16;
    pub fn is_null(self) -> bool { self.0 == 0 }
}
#[derive(Debug)] pub enum Error { Corrupt(&'static str) }
pub type Result<T> = core::result::Result<T, Error>;
pub fn must<T>(value: Result<T>) -> T { value.unwrap() }
pub trait HylixValue: Sized {
    const SIZE: usize;
    fn pack(&self) -> [u8; 3];
    fn unpack(bytes: [u8; 3]) -> Self;
    fn retire(self, storage: &mut dyn Storage) -> Result<()>;
}
pub trait Key: HylixValue {}
impl HylixValue for u8 {
    const SIZE: usize = 1;
    fn pack(&self) -> [u8; 3] { [*self, 0, 0] }
    fn unpack(bytes: [u8; 3]) -> Self { bytes[0] }
    fn retire(self, _: &mut dyn Storage) -> Result<()> { Ok(()) }
}
impl Key for u8 {}

#[derive(Clone, Copy)]
pub struct EncodedNode {
    leaf: bool, count: usize,
    keys: [[u8; 3]; 5], values: [[u8; 3]; 5], children: [Block; 4],
    // Decoder-issued observations; these do not appear in production bytes.
    origin: usize, source: bool,
}
pub struct Node<K, V> { entries: std::vec::Vec<(K, V)>, children: std::vec::Vec<Block> }
impl<K, V> Node<K, V> { LEAF_ITEM }
pub trait Storage {
    fn read(&mut self, block: Block) -> Result<EncodedNode>;
    fn allocate(&mut self, node: EncodedNode) -> Result<Block>;
    fn deallocate(&mut self, block: Block) -> Result<()>;
    fn retire_edge(&mut self, id: u8) -> Result<()>;
}
pub struct Image {
    nodes: [Option<EncodedNode>; 6], source: [Option<EncodedNode>; 3],
    protected: [bool; 3], source_reads: [u8; 3], source_releases: [u8; 3],
    consumed: [u8; 3], kinds: [bool; 6], retired: [u8; 10],
    allocated: usize, freed: usize, reused_source: usize, mapper_allocations: usize,
    probe: [u8; 5],
    returned: [usize; 6], returned_len: usize, fresh: usize,
}
impl Image {
    fn empty() -> Self {
        Self { nodes: [None; 6], source: [None; 3], protected: [false; 3],
            source_reads: [0; 3], source_releases: [0; 3], consumed: [0; 3],
            kinds: [false; 6], retired: [0; 10], allocated: 0, freed: 0,
            reused_source: 0, mapper_allocations: 0, probe: kani::any(),
            returned: [0; 6], returned_len: 0, fresh: 0 }
    }
}
fn empty_node() -> EncodedNode {
    EncodedNode { leaf: true, count: 0, keys: [[0; 3]; 5], values: [[0; 3]; 5],
        children: [Block::NULL; 4], origin: 0, source: false }
}
impl Storage for Image {
    fn read(&mut self, block: Block) -> Result<EncodedNode> {
        let index = block.0 - 1;
        let mut node = self.nodes[index].expect("live node read");
        node.origin = block.0; node.source = self.kinds[index];
        if node.source { self.source_reads[index] += 1; }
        Ok(node)
    }
    fn allocate(&mut self, node: EncodedNode) -> Result<Block> {
        let index = if self.returned_len != 0 {
            self.returned_len -= 1; self.returned[self.returned_len]
        } else { let index = self.fresh; self.fresh += 1; index };
        model_room(index < self.nodes.len());
        model_returned_slot_empty(self.nodes[index].is_none());
        model_not_pending(index >= 3 || !self.protected[index]);
        if index < 3 && self.source_releases[index] == 1 { self.reused_source += 1; }
        self.nodes[index] = Some(node); self.kinds[index] = false;
        self.allocated += 1;
        source_frame(self);
        Ok(Block(index + 1))
    }
    fn deallocate(&mut self, block: Block) -> Result<()> {
        let index = block.0 - 1;
        let node = self.nodes[index].take().expect("unique live node release");
        if self.kinds[index] {
            let mut complete = self.consumed[index] == (1u8 << node.count) - 1;
            if !node.leaf {
                model_source_branch(node.count == 1);
                complete &= self.source_releases[node.children[0].0 - 1] == 1
                    && self.source_releases[node.children[1].0 - 1] == 1;
            }
            model_source_exhausted(complete && self.protected[index]
                && self.source_reads[index] == 1 && self.source_releases[index] == 0);
            self.source_releases[index] += 1; self.protected[index] = false;
        }
        self.returned[self.returned_len] = index; self.returned_len += 1;
        self.freed += 1;
        source_frame(self);
        Ok(())
    }
    fn retire_edge(&mut self, id: u8) -> Result<()> {
        self.retired[id as usize] += 1; Ok(())
    }
}

// The root Image is one actual Global Box. Callback references cannot escape;
// every reentry is asserted before constructing a reference from its pointer.
static mut IMAGE: *mut Image = core::ptr::null_mut();
static mut BORROWED: bool = false;
fn inspect<R>(run: impl FnOnce(&mut Image) -> R) -> R {
    unsafe {
        model_exclusive(!BORROWED && !IMAGE.is_null()); BORROWED = true;
        let result = run(&mut *IMAGE); BORROWED = false; result
    }
}
pub fn with_storage<R>(run: impl FnOnce(&mut dyn Storage) -> Result<R>) -> Result<R> { inspect(|image| run(image)) }
fn start_image() {
    unsafe { model_start(IMAGE.is_null() && !BORROWED); IMAGE = Box::into_raw(Box::new(Image::empty())); }
}
fn end_image() {
    inspect(|image| model_empty(image.nodes.iter().all(Option::is_none)));
    unsafe { let pointer = IMAGE; IMAGE = core::ptr::null_mut(); drop(Box::from_raw(pointer)); }
}
struct ImageOwner { pointer: *mut Image }
fn owning_image() -> ImageOwner {
    start_image();
    unsafe { ImageOwner { pointer: IMAGE } }
}
impl Drop for ImageOwner {
    fn drop(&mut self) {
        unsafe {
            model_owner_live(!BORROWED && !IMAGE.is_null() && IMAGE == self.pointer);
            IMAGE = core::ptr::null_mut(); drop(Box::from_raw(self.pointer));
        }
    }
}
fn seal_source() {
    inspect(|image| {
        for index in 0..3 {
            image.source[index] = image.nodes[index]; image.protected[index] = true; image.kinds[index] = true;
        }
    });
}
fn take_row(node: &EncodedNode, row: usize) {
    if node.source {
        inspect(|image| {
            let index = node.origin - 1;
            let bit = 1u8 << row;
            model_source_row(image.protected[index] && image.kinds[index] && image.consumed[index] & bit == 0);
            image.consumed[index] |= bit;
        });
    }
}
fn source_frame(image: &Image) {
    // One arbitrary, fixed-initial-state query observes the complete byte and
    // child frame. The algorithm never branches on these proof observations.
    let index = image.probe[0] as usize % 3;
    let row = image.probe[1] as usize % 5;
    let byte = image.probe[2] as usize % 3;
    let child = image.probe[3] as usize % 4;
    if image.protected[index] {
        let now = image.nodes[index].expect("pending source is allocated");
        let before = image.source[index].unwrap();
        let same = now.leaf == before.leaf && now.count == before.count && image.kinds[index]
            && now.keys[row][byte] == before.keys[row][byte]
            && now.values[row][byte] == before.values[row][byte]
            && now.children[child].0 == before.children[child].0;
        model_source_frame(same);
    }
}

pub mod map {
    use super::*;
    pub struct Map<K: HylixValue, V: HylixValue> { pub(super) root: Block, pub(super) len: u64, pub(super) marker: PhantomData<fn() -> (K, V)> }
    impl<K: HylixValue, V: HylixValue> Map<K, V> {
        GEOMETRY_ITEMS
        pub(super) fn capacity() -> usize { Self::CAPACITY }
        pub fn new() -> Self { Self { root: Block::NULL, len: 0, marker: PhantomData } }
        fn read_encoded(storage: &mut dyn Storage, block: Block) -> Result<EncodedNode> { storage.read(block) }
        fn key_at(node: &EncodedNode, index: usize) -> Result<K> { Ok(K::unpack(node.keys[index])) }
        fn value_at(node: &EncodedNode, index: usize) -> Result<V> { take_row(node, index); Ok(V::unpack(node.values[index])) }
        fn child_at(node: &EncodedNode, index: usize) -> Result<Option<Block>> { Ok(Some(node.children[index])) }
        fn allocate_node(storage: &mut dyn Storage, node: &Node<K, V>) -> Result<Block> {
            model_node_fit(node.entries.len() <= Self::CAPACITY && (node.children.is_empty() || node.children.len() == node.entries.len() + 1));
            let mut encoded = empty_node(); encoded.leaf = node.children.is_empty(); encoded.count = node.entries.len();
            for (i, (key, value)) in node.entries.iter().enumerate() { encoded.keys[i] = key.pack(); encoded.values[i] = value.pack(); }
            for (i, child) in node.children.iter().enumerate() { encoded.children[i] = *child; }
            storage.allocate(encoded)
        }
    }
    pub fn seed(keys: [u8; 5], fields: [u8; 5]) -> Map<u8, Old> {
        let mut left = Node::leaf(); let mut right = Node::leaf();
        for i in 0..2 { left.entries.push((keys[i], Old { scalar: fields[i], moved: i as u8, retired: i as u8 + 5 })); }
        for i in 3..5 { right.entries.push((keys[i], Old { scalar: fields[i], moved: i as u8, retired: i as u8 + 5 })); }
        let a = must(with_storage(|s| Map::allocate_node(s, &left)));
        let b = must(with_storage(|s| Map::allocate_node(s, &right)));
        let mut root = Node::leaf(); root.entries.push((keys[2], Old { scalar: fields[2], moved: 2, retired: 7 })); root.children.push(a); root.children.push(b);
        Map { root: must(with_storage(|s| Map::allocate_node(s, &root))), len: 5, marker: PhantomData }
    }
    pub fn rows<V: HylixValue>(map: &Map<u8, V>) -> std::vec::Vec<(u8, V)> {
        let mut out = std::vec::Vec::new(); let node = must(with_storage(|s| s.read(map.root)));
        if node.leaf {
            for i in 0..5 { if i < node.count { out.push((node.keys[i][0], V::unpack(node.values[i]))); } }
        } else {
            for i in 0..4 { if i <= node.count {
                let child = must(with_storage(|s| s.read(node.children[i])));
                for j in 0..5 { if j < child.count { out.push((child.keys[j][0], V::unpack(child.values[j]))); } }
                if i < node.count { out.push((node.keys[i][0], V::unpack(node.values[i]))); }
            } }
        }
        out
    }
    pub fn retire<V: HylixValue>(map: Map<u8, V>) {
        let node = must(with_storage(|s| s.read(map.root)));
        if !node.leaf { for i in 0..4 { if i <= node.count {
            let child = must(with_storage(|s| s.read(node.children[i])));
            for j in 0..5 { if j < child.count { must(with_storage(|s| V::unpack(child.values[j]).retire(s))); } }
            must(with_storage(|s| s.deallocate(node.children[i])));
        } } }
        for j in 0..5 { if j < node.count { must(with_storage(|s| V::unpack(node.values[j]).retire(s))); } }
        must(with_storage(|s| s.deallocate(map.root)));
    }
    pub(super) mod build;
}
pub use map::Map;

struct Old { scalar: u8, moved: u8, retired: u8 }
struct New<const WIDTH: usize> { scalar: u8, moved: u8, added: u8 }
impl HylixValue for Old {
    const SIZE: usize = 1000;
    fn pack(&self) -> [u8; 3] { [self.scalar, self.moved, self.retired] }
    fn unpack(b: [u8; 3]) -> Self { Self { scalar: b[0], moved: b[1], retired: b[2] } }
    fn retire(self, s: &mut dyn Storage) -> Result<()> { s.retire_edge(self.moved)?; s.retire_edge(self.retired) }
}
impl<const WIDTH: usize> HylixValue for New<WIDTH> {
    const SIZE: usize = WIDTH;
    fn pack(&self) -> [u8; 3] { [self.scalar, self.moved, self.added] }
    fn unpack(b: [u8; 3]) -> Self { Self { scalar: b[0], moved: b[1], added: b[2] } }
    fn retire(self, s: &mut dyn Storage) -> Result<()> { s.retire_edge(self.moved) }
}

fn model_start(ok: bool) { assert!(ok, "REUSE_ONE_FRESH_IMAGE_OWNER"); }
fn model_empty(ok: bool) { assert!(ok, "REUSE_FINAL_IMAGE_EMPTY"); }
fn model_owner_live(ok: bool) { assert!(ok, "REUSE_ONE_OWNER_RECLAIMS_ITS_IMAGE"); }
fn model_exclusive(ok: bool) { assert!(ok, "REUSE_EXCLUSIVE_STORAGE_ENTRY"); }
fn model_room(ok: bool) { assert!(ok, "REUSE_FINITE_STORAGE_HAS_ROOM"); }
fn model_returned_slot_empty(ok: bool) { assert!(ok, "REUSE_FREELIST_ISSUES_ONLY_EMPTY_SLOT"); }
fn model_not_pending(ok: bool) { assert!(ok, "REUSE_NEVER_OVERWRITES_PENDING_SOURCE"); }
fn model_source_row(ok: bool) { assert!(ok, "REUSE_SOURCE_ROW_TAKEN_ONCE"); }
fn model_source_exhausted(ok: bool) { assert!(ok, "REUSE_SOURCE_RETURNS_ONLY_AFTER_ROWS_AND_CHILDREN"); }
fn model_source_branch(ok: bool) { assert!(ok, "REUSE_SOURCE_BRANCH_HAS_ITS_TWO_CONSTRUCTED_CHILDREN"); }
fn model_source_frame(ok: bool) { assert!(ok, "REUSE_ALL_UNREAD_SOURCE_BYTES_FRAMED"); }
fn model_node_fit(ok: bool) { assert!(ok, "REUSE_GEOMETRY_AND_CHILD_CARDINALITY"); }
fn model_vector_room(ok: bool) { assert!(ok, "REUSE_VECTOR_ROOM"); }
fn model_vector_index(index: usize, len: usize) { assert!(index < len, "REUSE_VECTOR_LIVE_INDEX"); }
