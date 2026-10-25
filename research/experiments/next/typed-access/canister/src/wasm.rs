#![allow(unsafe_op_in_unsafe_fn)]
use super::typed::{Heap, CellHandle, SequenceHandle, BYTES};
use cdk_rsx_store::{*, memory::Memory, collections::{cell::Cell, sequence::Deque}};
#[global_allocator]
static ALLOC: cdk_rsx_platform::RuntimeAllocator = cdk_rsx_platform::RuntimeAllocator;
const BASE: usize = 16 * 1024 * 1024;
#[link(wasm_import_module="ic0")]
unsafe extern "C" {
    fn performance_counter(k: i32) -> i64;
    fn msg_arg_data_size() -> i64;
    fn msg_arg_data_copy(d: i64, o: i64, n: i64);
    fn msg_reply_data_append(s: i64, n: i64);
    fn msg_reply();
    #[link_name="trap"] fn ic_trap(s: i64, n: i64) -> !;
}
fn trap(e: impl core::fmt::Debug) -> ! { let s = format!("{e:?}"); unsafe { ic_trap(s.as_ptr() as i64, s.len() as i64) } }
fn ok<T, E: core::fmt::Debug>(r: core::result::Result<T, E>) -> T { r.unwrap_or_else(|e| trap(e)) }
fn ensure(len: usize) { let pages = (BASE + len).div_ceil(65536); let old = core::arch::wasm64::memory_size::<0>(); if pages > old { assert_ne!(core::arch::wasm64::memory_grow::<0>(pages-old), usize::MAX); } }
struct RawMemory { len: u64 }
impl Memory for RawMemory {
    fn abort(&self, e: Error) -> ! { trap(e) }
    fn fresh_store_id(&self) -> Result<StoreId> { Ok(StoreId::from_bytes(*b"typed.probe.0001")) }
    fn len(&self) -> u64 { self.len }
    fn grow_to(&mut self, len: u64) -> Result<()> { if len > self.len { ensure(len as usize); self.len = len; } Ok(()) }
    fn read(&self, o: u64, b: &mut [u8]) -> Result<()> { if o.checked_add(b.len() as u64).ok_or(Error::Overflow)? > self.len { return Err(Error::Bounds); } unsafe { core::ptr::copy_nonoverlapping((BASE+o as usize) as *const u8, b.as_mut_ptr(), b.len()) }; Ok(()) }
    fn write(&mut self, o: u64, b: &[u8]) -> Result<()> { if o.checked_add(b.len() as u64).ok_or(Error::Overflow)? > self.len { return Err(Error::Bounds); } unsafe { core::ptr::copy_nonoverlapping(b.as_ptr(), (BASE+o as usize) as *mut u8, b.len()) }; Ok(()) }
    fn with_bytes<T>(&self, o: u64, n: usize, _: &mut Vec<u8>, f: impl FnOnce(&[u8]) -> Result<T>) -> Result<T> { if o.checked_add(n as u64).ok_or(Error::Overflow)? > self.len { return Err(Error::Bounds); } unsafe { f(core::slice::from_raw_parts((BASE+o as usize) as *const u8,n)) } }
}
enum Engine {
    Current { store: Store<RawMemory>, cell: Cell<u64>, queue: Deque<u64> },
    Typed { heap: Heap, cell: CellHandle, queue: SequenceHandle },
}
struct State { engine: Engine, len: u64 }
static mut STATE: Option<State> = None;
fn request<const N: usize>() -> [u64; N] { unsafe { assert_eq!(msg_arg_data_size(), (N*8) as i64); let mut b = vec![0; N*8]; msg_arg_data_copy(b.as_mut_ptr() as i64,0,b.len() as i64); std::array::from_fn(|i| u64::from_le_bytes(b[i*8..i*8+8].try_into().unwrap())) } }
fn reply(v: &[u64]) { unsafe { let b: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect(); msg_reply_data_append(b.as_ptr() as i64, b.len() as i64); msg_reply(); } }
#[unsafe(export_name="canister_init")]
pub extern "C" fn init() {
    let [backend] = request();
    let engine = if backend == 0 {
        let mut store = ok(Store::format(RawMemory { len: 0 }));
        let (cell, queue) = ok(store.write(OwnerId(1), |w| Ok((Cell::new(w,7)?, Deque::new(w)?))));
        Engine::Current { store, cell, queue }
    } else {
        assert_eq!(backend,1); ensure(BYTES); let mut heap = unsafe { Heap::from_range(BASE as *mut u8, BYTES) }; unsafe { heap.initialize(); }
        let cell = ok(heap.cell(7)); let queue = ok(heap.sequence()); Engine::Typed { heap, cell, queue }
    };
    unsafe { *(&raw mut STATE) = Some(State { engine, len: 0 }); }
}
#[unsafe(export_name="canister_update build")]
pub extern "C" fn build() {
    let [from,count] = request(); let s = unsafe { (&mut *(&raw mut STATE)).as_mut().unwrap() }; assert_eq!(from,s.len);
    let before = unsafe { performance_counter(0) as u64 };
    match &mut s.engine {
        Engine::Current { store,queue,.. } => ok(store.write(OwnerId(1), |w| { for i in from..from+count { queue.push_back(w,i)?; } Ok(()) })),
        Engine::Typed { heap,queue,.. } => { let mut view = ok(heap.edit_sequence(*queue)); for i in from..from+count { ok(view.push(i)); } }
    }
    let elapsed = unsafe { performance_counter(0) as u64 } - before; s.len += count; reply(&[elapsed,count,1]);
}
fn current_read(r: &impl StoreRead, cell: Cell<u64>, queue: Deque<u64>, which: u64, count: u64) -> Result<u64> {
    let mut sum = 0;
    for _ in 0..count { sum += if which == 0 { cell.get(r)? } else { queue.back(r)?.ok_or(Error::NotFound)? }; }
    Ok(sum)
}
fn current_write(w: &mut impl StoreWrite, cell: Cell<u64>, queue: Deque<u64>, which: u64, count: u64, len: u64) -> Result<u64> {
    let mut sum = 0;
    match which {
        1 => for _ in 0..count { cell.set(w, 7)?; sum += 7; },
        3 => for i in 0..count { queue.push_back(w,len+i)?; sum += len+i; },
        4 => { for i in 0..count { let v = queue.pop_back(w)?.ok_or(Error::NotFound)?; assert_eq!(v,len-i-1); sum += v; } for i in len-count..len { queue.push_back(w,i)?; } },
        _ => unreachable!()
    }
    Ok(sum)
}
fn typed(heap: &mut Heap, cell: CellHandle, queue: SequenceHandle, which: u64, count: u64, len: u64, admission: u64) -> u64 {
    let mut sum = 0;
    match which {
        0 => if admission == 0 { let view = ok(heap.read_cell(cell)); for _ in 0..count { sum += view.get(); } } else { for _ in 0..count { sum += ok(heap.read_cell(cell)).get(); } },
        1 => if admission == 0 { let mut view = ok(heap.edit_cell(cell)); for _ in 0..count { view.set(7); sum += 7; } } else { for _ in 0..count { ok(heap.edit_cell(cell)).set(7); sum += 7; } },
        2 => { let view = ok(heap.edit_sequence(queue)); for _ in 0..count { sum += view.back().unwrap(); } },
        3 => { let mut view = ok(heap.edit_sequence(queue)); for i in 0..count { ok(view.push(len+i)); sum += len+i; } },
        4 => { let mut view = ok(heap.edit_sequence(queue)); for i in 0..count { let v = view.pop().unwrap(); assert_eq!(v,len-i-1); sum += v; } for i in len-count..len { ok(view.push(i)); } },
        _ => unreachable!()
    }
    sum
}
#[unsafe(export_name="canister_update probe")]
pub extern "C" fn probe() {
    let [which,count,admission] = request(); assert!(which < 5 && matches!(count,1|32|1024) && admission <= 1);
    let s = unsafe { (&mut *(&raw mut STATE)).as_mut().unwrap() }; assert!(s.len >= count);
    let mut out = [0u64;6];
    for pass in 0..2 {
        let start = unsafe { performance_counter(0) as u64 };
        let sum = match &mut s.engine {
            Engine::Current { store,cell,queue } => if which == 0 || which == 2 { ok(store.read(OwnerId(1), |r| current_read(r,*cell,*queue,which,count))) } else { ok(store.write(OwnerId(1), |w| current_write(w,*cell,*queue,which,count,s.len))) },
            Engine::Typed { heap,cell,queue } => typed(heap,*cell,*queue,which,count,s.len,admission)
        };
        out[pass*2] = unsafe { performance_counter(0) as u64 } - start; out[pass*2+1] = sum;
        if which == 3 { s.len += count; }
    }
    out[4] = count; out[5] = 1; reply(&out);
}
#[unsafe(export_name="canister_query verify")]
pub extern "C" fn verify() {
    let s = unsafe { (&mut *(&raw mut STATE)).as_mut().unwrap() };
    match &mut s.engine {
        Engine::Current { store,cell,queue } => ok(store.read(OwnerId(1), |r| { assert_eq!(cell.get(r)?,7); assert_eq!(queue.len(r)?,s.len); for i in 0..s.len { assert_eq!(queue.get(r,i)?,Some(i)); } Ok(()) })),
        Engine::Typed { heap,cell,queue } => { assert_eq!(ok(heap.read_cell(*cell)).get(),7); let view = ok(heap.edit_sequence(*queue)); assert_eq!(view.len(),s.len); assert!(view.verify()); }
    }
    reply(&[s.len,1]);
}
#[unsafe(export_name="canister_query stats")]
pub extern "C" fn stats() {
    let s = unsafe { (&*(&raw const STATE)).as_ref().unwrap() };
    match &s.engine {
        Engine::Current { store,.. } => { let st = ok(store.stats()); reply(&[st.logical_bytes,st.allocated_bytes,st.allocated_blocks,0]); },
        Engine::Typed { heap,.. } => { let st = heap.stats(); reply(&[BYTES as u64,64+st[0]*64+st[1]*272,st[1],st[2]]); }
    }
}
