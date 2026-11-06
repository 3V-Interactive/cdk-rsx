//! Finite complete-SDK witness: real records, collection, Arena and byte owner.
use cdk_rsx_collections::hylix::Vec as StableVec;
use cdk_rsx_engine_hylix::{Arena, Block, Codec, Storage, WorkingSetConfig};
use cdk_rsx_platform::memory::{Memory, MemoryResult, VecMemory};
use cdk_rsx_store::{hylix, *};
use std::{cell::RefCell, rc::Rc};

const CONTRACT: [u8; 32] = [77; 32];
const CONFIG: WorkingSetConfig = WorkingSetConfig { segment_bytes: 512, max_segments: 64, retain_clean: true };
#[derive(Clone, Debug, PartialEq, Eq)]
enum Event { Allocate(Block, u64), Deallocate(Block), Write(Block), Finish, Physical(u64, usize), Discard }
type Events = Rc<RefCell<Vec<Event>>>;
struct Domain { memory: VecMemory, events: Events }
// SAFETY: the wrapper owns the only VecMemory; observers hold event metadata.
unsafe impl Memory for Domain {
    fn len(&self) -> u64 { self.memory.len() }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> { self.memory.grow_to(len) }
    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> { self.memory.read(at, out) }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        self.memory.write(at, bytes)?;
        self.events.borrow_mut().push(Event::Physical(at, bytes.len()));
        Ok(())
    }
}
// Only Storage is forwarded through this fixture cell. There is exactly one
// Arena and physical Domain. The host moves it only at quiescent boundaries.
struct Forward { arena: Rc<RefCell<Option<Arena<Domain>>>>, events: Events }
macro_rules! arena { ($self:ident) => { $self.arena.borrow_mut() }; }
impl Storage for Forward {
    fn frame_begin(&self, writable: bool) -> cdk_rsx_engine_hylix::Result<()> {
        arena!(self).as_mut().unwrap().frame_begin(writable)
    }
    fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> {
        self.events.borrow_mut().push(Event::Finish);
        arena!(self).as_mut().unwrap().frame_finish()
    }
    fn frame_discard(&self) {
        self.events.borrow_mut().push(Event::Discard);
        arena!(self).as_mut().unwrap().frame_discard()
    }
    fn allocate(&mut self, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        let block = arena!(self).as_mut().unwrap().allocate(len)?;
        self.events.borrow_mut().push(Event::Allocate(block, len));
        Ok(block)
    }
    fn deallocate(&mut self, block: Block) -> cdk_rsx_engine_hylix::Result<()> {
        arena!(self).as_mut().unwrap().deallocate(block)?;
        self.events.borrow_mut().push(Event::Deallocate(block));
        Ok(())
    }
    fn resize(&mut self, block: Block, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        arena!(self).as_mut().unwrap().resize(block, len)
    }
    fn len(&self, block: Block) -> cdk_rsx_engine_hylix::Result<u64> { arena!(self).as_mut().unwrap().len(block) }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> cdk_rsx_engine_hylix::Result<()> {
        arena!(self).as_mut().unwrap().read(block, at, out)
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<()> {
        arena!(self).as_mut().unwrap().write(block, at, bytes)?;
        self.events.borrow_mut().push(Event::Write(block));
        Ok(())
    }
}
struct Root1; struct Root2; struct Leaf1; struct Leaf2; struct Keep;
const R1: MemoryKey<Root1> = unsafe { MemoryKey::new() };
const R2: MemoryKey<Root2> = unsafe { MemoryKey::new() };
const L1: MemoryKey<Leaf1> = unsafe { MemoryKey::new() };
const L2: MemoryKey<Leaf2> = unsafe { MemoryKey::new() };
const KEEP: MemoryKey<Keep> = unsafe { MemoryKey::new() };
module_children! { struct Kids1 { leaf: ChildSlot<Leaf1>, keep: ChildSlot<Keep> } }
module_children! { struct Kids2 { leaf: ChildSlot<Leaf2>, keep: ChildSlot<Keep> } }
macro_rules! memory {
    ($marker:ty, $data:ty, $children:ty, $tag:expr) => {
        unsafe impl ModuleMemory for $marker {
            type Data = $data; type Children = $children;
            const CONTRACT: [u8; 32] = [$tag; 32];
            fn physical_contract() -> [u8; 32] { [$tag + 32; 32] }
        }
    };
}
memory!(Root1, (), Kids1, 1); memory!(Root2, (), Kids2, 2);
memory!(Leaf1, hylix::Record<(u64, u64, StableVec<u64>)>, (), 3);
memory!(Leaf2, hylix::Record<(u64, u64, u64, StableVec<u64>)>, (), 4);
memory!(Keep, hylix::Record<[u8; 56]>, (), 5);
unsafe impl hylix::ModuleMemory for Leaf1 { type HylixData = (u64, u64, StableVec<u64>); }
unsafe impl hylix::ModuleMemory for Leaf2 { type HylixData = (u64, u64, u64, StableVec<u64>); }
unsafe impl hylix::ModuleMemory for Keep { type HylixData = [u8; 56]; }
fn reopen(image: &Rc<RefCell<Option<Arena<Domain>>>>) {
    cdk_rsx_store::assert_quiescent();
    let mut slot = image.borrow_mut();
    let memory = slot.take().unwrap().into_memory();
    *slot = Some(Arena::open_with_config(memory, CONTRACT, CONFIG).unwrap());
}
fn rows_block(rows: &StableVec<u64>) -> Block {
    Block::decode(&cdk_rsx_engine_hylix::encode(rows)[..16]).unwrap()
}
fn main() {
    let events = Events::default();
    let arena = Arena::format_with_config(Domain { memory: VecMemory::new(), events: events.clone() }, CONTRACT, CONFIG).unwrap();
    let image = Rc::new(RefCell::new(Some(arena)));
    let store = Store::default().with_hylix(Forward { arena: image.clone(), events: events.clone() }).unwrap();
    let actor = store.install(&R1, |scope| scope.create(&R1, ())).unwrap();
    let (old, nested) = actor.with(|scope, root| {
        let kids = root.children(scope, &R1)?;
        kids.keep.attach(scope, hylix::create(scope, &KEEP, [0xa5; 56])?)?;
        let mut rows = StableVec::with_capacity(8);
        rows.push(11); rows.push(29);
        let nested = rows_block(&rows);
        let leaf = hylix::create(scope, &L1, (17, 101, rows))?;
        let old = leaf.reference();
        kids.leaf.attach(scope, leaf)?;
        Ok((old, nested))
    }).unwrap();
    let allocations: Vec<_> = events.borrow().iter().filter_map(|e| match e { Event::Allocate(b,n) => Some((*b,*n)), _ => None }).collect();
    assert_eq!(allocations.len(), 3);
    let (keep_block, old_block) = (allocations[0].0, allocations[2].0);
    assert_eq!(nested, allocations[1].0);
    reopen(&image);
    let start = events.borrow().len();
    let actor = actor.upgrade(&R1, &R2, |_, ()| Ok(()), |upgrade, old_kids, new_kids| {
        let scope = upgrade.scope();
        new_kids.keep.attach(scope, old_kids.keep.take(scope)?.unwrap())?;
        let source = old_kids.leaf.take(scope)?.unwrap();
        {
            let mut record = hylix::write(source.reference(), scope, &L1)?;
            record.0 = 73;
            record.2.push(55);
        }
        let target = upgrade.convert(source, &L1, &L2, |_, record| {
            let (value, untouched, rows) = record.into_value()?;
            hylix::Record::new((value, value + 1, untouched, rows))
        }, |_, (), ()| Ok(()))?;
        new_kids.leaf.attach(scope, target)?;
        Ok(())
    }).unwrap();
    let cohort = events.borrow()[start..].to_vec();
    let retired = cohort.iter().position(|e| *e == Event::Deallocate(old_block)).unwrap();
    let (new_at, new_block) = cohort.iter().enumerate().find_map(|(i,e)| match e { Event::Allocate(b,64) => Some((i,*b)), _ => None }).unwrap();
    let published = cohort.iter().position(|e| *e == Event::Write(new_block)).unwrap();
    let finish = cohort.iter().position(|e| *e == Event::Finish).unwrap();
    let physical = cohort.iter().position(|e| matches!(e,Event::Physical(..))).unwrap();
    assert!(retired < new_at && new_at < published && published < finish && finish < physical);
    assert_eq!(new_block.offset(), old_block.offset());
    assert_ne!(new_block.generation(), old_block.generation());
    assert!(!cohort.contains(&Event::Write(old_block)));
    assert!(!cohort.contains(&Event::Deallocate(nested)));
    assert!(!cohort.contains(&Event::Write(keep_block)));
    reopen(&image);
    assert!(image.borrow().as_ref().unwrap().len(old_block).is_err());
    actor.read(|scope, root| {
        assert!(matches!(hylix::read(old, scope, &L1), Err(Error::Stale)));
        let kids = root.children(scope, &R2)?;
        assert_eq!(*hylix::read(kids.keep.reference(scope)?.unwrap(), scope, &KEEP)?, [0xa5; 56]);
        let record = hylix::read(kids.leaf.reference(scope)?.unwrap(), scope, &L2)?;
        assert_eq!((record.0, record.1, record.2), (73, 74, 101));
        assert_eq!(rows_block(&record.3), nested);
        assert_eq!(record.3.to_transient(), vec![11,29,55]);
        Ok(())
    }).unwrap();
    // An ordinary returned Err commits its writes at the actual Store boundary.
    let result: Result<()> = actor.with(|scope, root| {
        let leaf = root.children(scope, &R2)?.leaf.reference(scope)?.unwrap();
        hylix::write(leaf, scope, &L2)?.0 = 91;
        Err(Error::WrongOwner)
    });
    assert_eq!(result, Err(Error::WrongOwner));
    reopen(&image);
    actor.read(|scope, root| {
        let leaf = root.children(scope, &R2)?.leaf.reference(scope)?.unwrap();
        assert_eq!(hylix::read(leaf, scope, &L2)?.0, 91);
        Ok(())
    }).unwrap();
    // Direct admitted payload edit followed by discard publishes nothing. This
    // is a no-eviction frame; discard is not a restoration/rollback operation.
    {
        let mut slot = image.borrow_mut();
        let arena = slot.as_mut().unwrap();
        arena.frame_begin(true).unwrap();
        arena.write(keep_block, 3, &[0x19]).unwrap();
        let before = events.borrow().iter().filter(|e| matches!(e,Event::Physical(..))).count();
        arena.frame_discard();
        assert_eq!(before, events.borrow().iter().filter(|e| matches!(e,Event::Physical(..))).count());
    }
    reopen(&image);
    let mut keep_bytes = [0;56];
    image.borrow().as_ref().unwrap().read(keep_block,0,&mut keep_bytes).unwrap();
    assert_eq!(keep_bytes,[0xa5;56]);
    drop(actor); drop(store);
    let freed: Vec<_> = events.borrow().iter().filter_map(|e| match e { Event::Deallocate(b) => Some(*b), _ => None }).collect();
    for block in [old_block,new_block,nested,keep_block] {
        assert_eq!(freed.iter().filter(|b| **b==block).count(),1);
    }
    println!("HYLIX_FLUSH_NATIVE_OK");
}
