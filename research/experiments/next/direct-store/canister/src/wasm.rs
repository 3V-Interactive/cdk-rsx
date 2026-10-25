#![allow(unsafe_op_in_unsafe_fn)]
use super::dense::Dense;
use cdk_rsx_store::{
    collections::{map::Map, sequence::Deque},
    memory::Memory,
    *,
};
#[global_allocator]
static ALLOC: cdk_rsx_platform::RuntimeAllocator = cdk_rsx_platform::RuntimeAllocator;
const BASE: usize = 16 * 1024 * 1024;
#[link(wasm_import_module = "ic0")]
unsafe extern "C" {
    fn performance_counter(k: i32) -> i64;
    fn msg_arg_data_size() -> i64;
    fn msg_arg_data_copy(d: i64, o: i64, n: i64);
    fn msg_reply_data_append(s: i64, n: i64);
    fn msg_reply();
    #[link_name = "trap"]
    fn ic_trap(s: i64, n: i64) -> !;
}
fn trap(e: impl core::fmt::Debug) -> ! {
    let s = format!("{e:?}");
    unsafe { ic_trap(s.as_ptr() as i64, s.len() as i64) }
}
fn ok<T>(r: Result<T>) -> T {
    r.unwrap_or_else(|e| trap(e))
}
struct RawMemory {
    len: u64,
}
impl Memory for RawMemory {
    fn abort(&self, e: Error) -> ! {
        trap(e)
    }
    fn fresh_store_id(&self) -> Result<StoreId> {
        Ok(StoreId::from_bytes(*b"direct.probe.001"))
    }
    fn len(&self) -> u64 {
        self.len
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        if len <= self.len {
            return Ok(());
        }
        let pages = (BASE + len as usize).div_ceil(65536);
        let old = core::arch::wasm64::memory_size::<0>();
        if pages > old {
            if core::arch::wasm64::memory_grow::<0>(pages - old) == usize::MAX {
                return Err(Error::Capacity);
            }
        }
        self.len = len;
        Ok(())
    }
    fn read(&self, o: u64, b: &mut [u8]) -> Result<()> {
        if o.checked_add(b.len() as u64).ok_or(Error::Overflow)? > self.len {
            return Err(Error::Bounds);
        }
        unsafe {
            core::ptr::copy_nonoverlapping(
                (BASE + o as usize) as *const u8,
                b.as_mut_ptr(),
                b.len(),
            )
        }
        Ok(())
    }
    fn write(&mut self, o: u64, b: &[u8]) -> Result<()> {
        if o.checked_add(b.len() as u64).ok_or(Error::Overflow)? > self.len {
            return Err(Error::Bounds);
        }
        unsafe {
            core::ptr::copy_nonoverlapping(b.as_ptr(), (BASE + o as usize) as *mut u8, b.len())
        }
        Ok(())
    }
    fn with_bytes<T>(
        &self,
        o: u64,
        n: usize,
        _: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        if o.checked_add(n as u64).ok_or(Error::Overflow)? > self.len {
            return Err(Error::Bounds);
        }
        unsafe {
            f(core::slice::from_raw_parts(
                (BASE + o as usize) as *const u8,
                n,
            ))
        }
    }
}
enum Engine {
    Current(Store<RawMemory>),
    Dense(Dense<RawMemory>),
}
struct State {
    engine: Engine,
    map: Map<u64, u64>,
    queue: Deque<u64>,
    n: u64,
    added: u64,
}
static mut STATE: Option<State> = None;
fn request<const N: usize>() -> [u64; N] {
    unsafe {
        assert_eq!(msg_arg_data_size(), (N * 8) as i64);
        let mut b = vec![0u8; N * 8];
        msg_arg_data_copy(b.as_mut_ptr() as i64, 0, b.len() as i64);
        std::array::from_fn(|i| u64::from_le_bytes(b[i * 8..i * 8 + 8].try_into().unwrap()))
    }
}
fn reply(v: &[u64]) {
    unsafe {
        let b: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
        msg_reply_data_append(b.as_ptr() as i64, b.len() as i64);
        msg_reply();
    }
}
#[unsafe(export_name = "canister_init")]
pub extern "C" fn init() {
    let [backend] = request();
    let m = RawMemory { len: 0 };
    let (mut engine, map, queue) = if backend == 0 {
        let mut s = ok(Store::format(m));
        let (m, q) = ok(s.write(OwnerId(1), |w| Ok((Map::new(w)?, Deque::new(w)?))));
        (Engine::Current(s), m, q)
    } else {
        let mut s = ok(Dense::new(m));
        let m = ok(Map::new(&mut s));
        let q = ok(Deque::new(&mut s));
        (Engine::Dense(s), m, q)
    };
    let _ = &mut engine;
    unsafe {
        *(&raw mut STATE) = Some(State {
            engine,
            map,
            queue,
            n: 0,
            added: 0,
        })
    }
}
fn build<S: StoreWrite>(
    s: &mut S,
    map: Map<u64, u64>,
    q: Deque<u64>,
    from: u64,
    count: u64,
    total: u64,
    which: u64,
) -> Result<u64> {
    for i in from..from + count {
        let k = (i * 7919) % total;
        if which == 0 {
            map.put(s, k, k * 3)?
        } else {
            q.push_back(s, i)?
        }
    }
    Ok(count)
}
fn read<S: StoreRead>(
    s: &S,
    map: Map<u64, u64>,
    q: Deque<u64>,
    n: u64,
    count: u64,
    which: u64,
) -> Result<u64> {
    let mut sum = 0;
    for i in 0..count {
        let k = (i * 313 + 17) % n;
        let v = if which == 0 {
            map.get(s, &k)?
        } else {
            q.get(s, k)?
        }
        .ok_or(Error::NotFound)?;
        assert_eq!(v, if which == 0 { k * 3 } else { k });
        sum += v;
    }
    Ok(sum)
}
fn mutate<S: StoreWrite>(
    s: &mut S,
    map: Map<u64, u64>,
    q: Deque<u64>,
    n: u64,
    count: u64,
    which: u64,
    added: u64,
) -> Result<u64> {
    let mut sum = 0;
    for i in 0..count {
        let k = (i * 313 + 17) % n;
        match which {
            0 => {
                map.put(s, k, k * 3)?;
                sum += k * 3
            }
            1 => {
                q.push_back(s, n + added + i)?;
                sum += n + added + i
            }
            2 => {
                assert!(map.remove(s, &k)?);
                map.put(s, k, k * 3)?;
                sum += k * 3
            }
            3 => {
                let v = q.pop_back(s)?.ok_or(Error::NotFound)?;
                q.push_back(s, v)?;
                sum += v
            }
            _ => unreachable!(),
        }
    }
    Ok(sum)
}
#[unsafe(export_name = "canister_update build")]
pub extern "C" fn build_call() {
    let [from, count, total, which] = request();
    let st = unsafe { (&mut *(&raw mut STATE)).as_mut().unwrap() };
    let start = unsafe { performance_counter(0) as u64 };
    let result = match &mut st.engine {
        Engine::Current(s) => ok(s.write(OwnerId(1), |w| {
            build(w, st.map, st.queue, from, count, total, which)
        })),
        Engine::Dense(s) => ok(build(s, st.map, st.queue, from, count, total, which)),
    };
    let elapsed = unsafe { performance_counter(0) as u64 } - start;
    st.n = total;
    reply(&[elapsed, result, 1]);
}
#[unsafe(export_name = "canister_update probe")]
pub extern "C" fn probe() {
    let [which, count] = request();
    let st = unsafe { (&mut *(&raw mut STATE)).as_mut().unwrap() };
    let mut out = [0u64; 6];
    for pass in 0..2 {
        let start = unsafe { performance_counter(0) as u64 };
        let result = if which < 2 {
            match &st.engine {
                Engine::Current(s) => ok(s.read(OwnerId(1), |r| {
                    read(r, st.map, st.queue, st.n, count, which)
                })),
                Engine::Dense(s) => ok(read(s, st.map, st.queue, st.n, count, which)),
            }
        } else {
            match &mut st.engine {
                Engine::Current(s) => ok(s.write(OwnerId(1), |w| {
                    mutate(w, st.map, st.queue, st.n, count, which - 2, st.added)
                })),
                Engine::Dense(s) => ok(mutate(
                    s,
                    st.map,
                    st.queue,
                    st.n,
                    count,
                    which - 2,
                    st.added,
                )),
            }
        };
        out[pass * 2] = unsafe { performance_counter(0) as u64 } - start;
        out[pass * 2 + 1] = result;
        if which == 3 {
            st.added += count;
        }
    }
    out[4] = count;
    out[5] = 1;
    reply(&out);
}
#[unsafe(export_name = "canister_query stats")]
pub extern "C" fn stats() {
    let st = unsafe { (&*(&raw const STATE)).as_ref().unwrap() };
    match &st.engine {
        Engine::Current(s) => {
            let stats = ok(s.stats());
            reply(&[
                stats.logical_bytes,
                stats.allocated_bytes,
                stats.allocated_blocks,
                0,
            ])
        }
        Engine::Dense(s) => reply(&[s.bytes(), 0, 0, s.reused]),
    }
}
fn verify<S: StoreRead>(
    s: &S,
    map: Map<u64, u64>,
    q: Deque<u64>,
    n: u64,
    added: u64,
    from: u64,
    count: u64,
    mode: u64,
) -> Result<u64> {
    assert_eq!(map.len(s)?, n);
    assert_eq!(q.len(s)?, n + added);
    let mut sum = 0;
    for i in from..from + count {
        let k = if mode == 0 { i } else { (i * 313 + 17) % n };
        assert_eq!(map.get(s, &k)?, Some(k * 3));
        if mode == 0 {
            assert_eq!(q.get(s, k)?, Some(k));
        }
        sum += k * 3;
    }
    if mode == 1 {
        for i in n + added - count.min(n + added)..n + added {
            assert_eq!(q.get(s, i)?, Some(i));
        }
    }
    Ok(sum)
}
#[unsafe(export_name = "canister_query verify")]
pub extern "C" fn verify_call() {
    let [from, count, mode] = request();
    let st = unsafe { (&*(&raw const STATE)).as_ref().unwrap() };
    let checksum = match &st.engine {
        Engine::Current(s) => ok(s.read(OwnerId(1), |r| {
            verify(r, st.map, st.queue, st.n, st.added, from, count, mode)
        })),
        Engine::Dense(s) => ok(verify(
            s, st.map, st.queue, st.n, st.added, from, count, mode,
        )),
    };
    reply(&[checksum, 1]);
}
