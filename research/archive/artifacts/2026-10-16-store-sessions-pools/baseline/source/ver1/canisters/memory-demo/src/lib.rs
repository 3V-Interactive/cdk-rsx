//! A synchronous memory qualification canister with a deliberately small raw-byte
//! test interface. No replacement IC async machinery is installed.
#![cfg(target_arch = "wasm64")]
#![cfg_attr(target_arch = "wasm64", feature(simd_wasm64))]
mod actor_upgrade_probe;
mod counter;
mod dynamic_upgrade_probe;
mod hybrid_probe;
mod revision_probe;
mod scale_probe;
mod scores;
mod stable_high_probe;
mod typed_projection_probe;
mod upgrade_probe;

use cdk_rsx_platform::{RetainedMemory, RuntimeAllocator, StableMemory};
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::module::Module;
use cdk_rsx_store::{Codec, HybridMemory, ResourceId, Storage, Store, StoreWrite};
use counter::memory::current as CounterMem;
use scores::memory::current as ScoresMem;
type Backing = HybridMemory<RetainedMemory, StableMemory>;

#[global_allocator]
static ALLOCATOR: RuntimeAllocator = RuntimeAllocator;

#[cfg(not(feature = "v2"))]
static mut INITIALIZED_STATIC: u64 = 111;
#[cfg(feature = "v2")]
static mut INITIALIZED_STATIC: u64 = 222;
static mut BSS_STATIC: u64 = 0;
// V2 deliberately changes the initialized-data footprint and shifts subsequent
// runtime objects. Volatile reads prevent the optimizer from replacing this
// startup-layout qualification with constants.
#[cfg(feature = "v2")]
static mut NEW_STATIC: [u8; 8192] = [0x7b; 8192];
// Kept between messages: proves runtime allocations are not message-local.
struct RuntimeSlot(core::cell::UnsafeCell<Option<Vec<u8>>>);
// This qualified profile is single-threaded, and every access below finishes
// synchronously before another entrypoint can run. No reference escapes.
unsafe impl Sync for RuntimeSlot {}
static LIVE_ALLOCATION: RuntimeSlot = RuntimeSlot(core::cell::UnsafeCell::new(None));

#[link(wasm_import_module = "ic0")]
unsafe extern "C" {
    fn msg_arg_data_size() -> i64;
    fn msg_arg_data_copy(dst: i64, offset: i64, size: i64);
    fn msg_reply_data_append(src: i64, size: i64);
    fn msg_reply();
    fn trap(src: i64, size: i64);
    fn performance_counter(counter_type: i32) -> i64;
}
fn fail(message: &str) -> ! {
    unsafe { trap(message.as_ptr() as i64, message.len() as i64) };
    core::arch::wasm64::unreachable()
}
fn checked<T>(value: cdk_rsx_store::Result<T>) -> T {
    value.unwrap_or_else(|_| fail("memory contract rejected"))
}
fn memory() -> Backing {
    // One exclusive pair per entrypoint. Both placements share this store's
    // catalog, resource identities and write scopes.
    HybridMemory::new(checked(unsafe { RetainedMemory::reopen() }), unsafe {
        StableMemory::acquire()
    })
}

fn store() -> Store<Backing> {
    checked(Store::open(memory()))
}
fn counter(k: &Store<Backing>) -> Module<CounterMem::Memory> {
    checked(Module::open(k))
}

fn scores_storage() -> Storage {
    if cfg!(feature = "stable-placement") {
        Storage::Stable
    } else {
        Storage::Retained
    }
}
fn scores(k: &Store<Backing>) -> Module<ScoresMem::Memory> {
    checked(Module::open_named(k, "scores"))
}
fn reply(bytes: &[u8]) {
    unsafe {
        msg_reply_data_append(bytes.as_ptr() as i64, bytes.len() as i64);
        msg_reply();
    }
}

#[unsafe(export_name = "canister_init")]
pub extern "C" fn init() {
    let backing = HybridMemory::new(checked(unsafe { RetainedMemory::initialize() }), unsafe {
        StableMemory::acquire()
    });
    let mut k = checked(Store::format(backing));
    if actor_upgrade_probe::mode().starts_with(b"actor") {
        actor_upgrade_probe::initialize(&mut k);
        return;
    }
    checked(Module::create(&mut k, |commit| CounterMem::new(commit)));
    checked(Module::create_named(&mut k, "scores", |commit| {
        commit.with_storage(scores_storage(), ScoresMem::new)
    }));
}
#[unsafe(export_name = "canister_post_upgrade")]
pub extern "C" fn post_upgrade() {
    #[cfg(feature = "v2")]
    unsafe {
        let p = core::ptr::addr_of!(NEW_STATIC).cast::<u8>();
        if p.read_volatile() != 0x7b || p.add(8191).read_volatile() != 0x7b {
            fail("new binary static initialization failed");
        }
    }
    let mode = actor_upgrade_probe::mode();
    if mode.starts_with(b"actor") {
        actor_upgrade_probe::install(&mut store(), &mode);
        return;
    }
    let k = store();
    checked(counter(&k).read(&k, |read, root| root.value.get(read)));
    let _ = scores(&k);
}

#[unsafe(export_name = "canister_update put")]
pub extern "C" fn put() {
    if unsafe { msg_arg_data_size() } != 8 {
        fail("expected eight raw little-endian bytes");
    }
    let mut bytes = [0; 8];
    unsafe {
        msg_arg_data_copy(bytes.as_mut_ptr() as i64, 0, 8);
    }
    let mut k = store();
    let counter = counter(&k);
    checked(counter.update(&mut k, |commit, root| {
        root.value.set(commit, u64::from_le_bytes(bytes))
    }));
    reply(&[]);
}
#[unsafe(export_name = "canister_query state")]
pub extern "C" fn state() {
    let mut out = [0; 32];
    let k = store();
    let value = checked(counter(&k).read(&k, |read, root| root.value.get(read)));
    out[..8].copy_from_slice(&value.to_le_bytes());
    unsafe {
        out[8..16].copy_from_slice(&INITIALIZED_STATIC.to_le_bytes());
        out[16..24].copy_from_slice(&BSS_STATIC.to_le_bytes());
        let len = (&*LIVE_ALLOCATION.0.get()).as_ref().map_or(0, |v| v.len()) as u64;
        out[24..32].copy_from_slice(&len.to_le_bytes());
    }
    reply(&out);
}
#[unsafe(export_name = "canister_update dirty_runtime")]
pub extern "C" fn dirty_runtime() {
    unsafe {
        INITIALIZED_STATIC = 999;
        BSS_STATIC = 888;
        *LIVE_ALLOCATION.0.get() = Some(vec![0x5a; 65536]);
    }
    reply(&[]);
}
#[unsafe(export_name = "canister_update allocator_churn")]
pub extern "C" fn allocator_churn() {
    // More cumulative allocation than the entire transient zone, with mixed
    // alignments and retained neighbors; free-list reuse/coalescing is required.
    use core::alloc::{GlobalAlloc, Layout};
    // Call this allocator directly: Rust permits eliminating a std::alloc call
    // whose result is immediately freed, making a null-result probe meaningless.
    // The opaque layout/pointer keep the capacity check observable in final Wasm.
    // Failure must leave the free list usable and never enter the durable arena.
    unsafe {
        let too_large = std::hint::black_box(Layout::from_size_align(15 * 1024 * 1024, 8).unwrap());
        let p = std::hint::black_box(ALLOCATOR.alloc(too_large));
        if !p.is_null() {
            ALLOCATOR.dealloc(p, too_large);
            fail("transient capacity crossed");
        }
        let mut blocks = [core::ptr::null_mut(); 64];
        for (i, p) in blocks.iter_mut().enumerate() {
            let align = 1usize << (i % 13);
            let layout = std::hint::black_box(Layout::from_size_align(17 + i * 47, align).unwrap());
            *p = std::hint::black_box(ALLOCATOR.alloc(layout));
            if p.is_null() || !(*p as usize).is_multiple_of(align) {
                fail("alignment allocation failed");
            }
            core::ptr::write_bytes(*p, i as u8, layout.size());
        }
        for parity in [0, 1] {
            for i in (parity..64).step_by(2) {
                let layout = std::hint::black_box(
                    Layout::from_size_align(17 + i * 47, 1usize << (i % 13)).unwrap(),
                );
                if core::slice::from_raw_parts(blocks[i], layout.size())
                    .iter()
                    .any(|b| *b != i as u8)
                {
                    fail("transient allocation overlap");
                }
                ALLOCATOR.dealloc(blocks[i], layout);
            }
        }
    }
    for round in 0..512 {
        let mut a = vec![round as u8; 32768];
        let b = vec![0xab_u64; 8192];
        a[0] = b[0] as u8;
        std::hint::black_box((&a, &b));
    }
    unsafe {
        if (&*LIVE_ALLOCATION.0.get())
            .as_ref()
            .is_some_and(|v| v.iter().any(|b| *b != 0x5a))
        {
            fail("live transient allocation corrupted");
        }
    }
    reply(&[]);
}
#[unsafe(export_name = "canister_update trap_after_write")]
pub extern "C" fn trap_after_write() {
    let mut k = store();
    let counter = counter(&k);
    checked(counter.update(&mut k, |commit, root| root.value.set(commit, 9999)));
    fail("intentional rollback probe");
}
#[unsafe(export_name = "canister_update corrupt_anchor")]
pub extern "C" fn corrupt_anchor() {
    unsafe {
        *(cdk_rsx_platform::ARENA_BASE as *mut u8) = 0;
    }
    reply(&[]);
}

#[unsafe(export_name = "canister_update map_put")]
pub extern "C" fn map_put() {
    if unsafe { msg_arg_data_size() } != 16 {
        fail("expected key/value as two u64 words");
    }
    let mut bytes = [0; 16];
    unsafe {
        msg_arg_data_copy(bytes.as_mut_ptr() as i64, 0, 16);
    }
    let key = u64::from_le_bytes(bytes[..8].try_into().unwrap());
    let value = u64::from_le_bytes(bytes[8..].try_into().unwrap());
    let mut k = store();
    let scores = scores(&k);
    checked(scores.update(&mut k, |commit, root| root.values.put(commit, key, value)));
    reply(&[]);
}
#[unsafe(export_name = "canister_query map_get")]
pub extern "C" fn map_get() {
    if unsafe { msg_arg_data_size() } != 8 {
        fail("expected key as u64 word");
    }
    let mut bytes = [0; 8];
    unsafe {
        msg_arg_data_copy(bytes.as_mut_ptr() as i64, 0, 8);
    }
    let k = store();
    let value = checked(scores(&k).read(&k, |read, root| {
        root.values.get(read, &u64::from_le_bytes(bytes))
    }));
    let mut out = [0; 9];
    if let Some(value) = value {
        out[0] = 1;
        out[1..].copy_from_slice(&value.to_le_bytes());
    }
    reply(&out);
}
#[unsafe(export_name = "canister_update map_fill")]
pub extern "C" fn map_fill() {
    let start = unsafe { performance_counter(0) };
    let mut k = store();
    let scores = scores(&k);
    for key in 0..256 {
        checked(scores.update(&mut k, |commit, root| root.values.put(commit, key, key * 3)));
    }
    let instructions = unsafe { performance_counter(0) } - start;
    reply(&instructions.to_le_bytes());
}

fn read_benchmark(hot: bool) {
    let start = unsafe { performance_counter(0) };
    let k = store();
    let scores = scores(&k);
    let checksum = checked(scores.read(&k, |read, root| {
        let mut sum = 0u64;
        for i in 0..1000 {
            let key = if hot { 199 } else { (i * 73) % 256 };
            sum += root
                .values
                .get(read, &key)?
                .ok_or(cdk_rsx_store::Error::NotFound)?;
        }
        Ok(sum)
    }));
    std::hint::black_box(checksum);
    let instructions = unsafe { performance_counter(0) } - start;
    reply(&instructions.to_le_bytes());
}
fn update_benchmark(hot: bool) {
    let start = unsafe { performance_counter(0) };
    let mut k = store();
    let scores = scores(&k);
    for i in 0..1000 {
        let key = if hot { 199 } else { (i * 73) % 256 };
        checked(scores.update(&mut k, |commit, root| root.values.put(commit, key, key * 3)));
    }
    let instructions = unsafe { performance_counter(0) } - start;
    reply(&instructions.to_le_bytes());
}
#[unsafe(export_name = "canister_update bench_read_hot")]
pub extern "C" fn bench_read_hot() {
    read_benchmark(true);
}
#[unsafe(export_name = "canister_update bench_read_varied")]
pub extern "C" fn bench_read_varied() {
    read_benchmark(false);
}
#[unsafe(export_name = "canister_update bench_update_hot")]
pub extern "C" fn bench_update_hot() {
    update_benchmark(true);
}
#[unsafe(export_name = "canister_update bench_update_varied")]
pub extern "C" fn bench_update_varied() {
    update_benchmark(false);
}

// Test-only handle exchange. Public encodings carry the store namespace; they
// are not authorization tokens or globally unique cross-canister identities.
#[unsafe(export_name = "canister_query map_handle")]
pub extern "C" fn map_handle() {
    let k = store();
    let handle = checked(scores(&k).read(&k, |_, root| Ok(root.values.id())));
    reply(&checked(cdk_rsx_store::codec::to_bytes(&handle)));
}

#[unsafe(export_name = "canister_query probe_map_handle")]
pub extern "C" fn probe_map_handle() {
    if unsafe { msg_arg_data_size() } != ResourceId::ENCODED_SIZE as i64 {
        fail("expected encoded resource handle");
    }
    let mut bytes = [0; ResourceId::ENCODED_SIZE];
    unsafe {
        msg_arg_data_copy(bytes.as_mut_ptr() as i64, 0, bytes.len() as i64);
    }
    let map = Map::<u64, u64>::from_id(checked(ResourceId::decode(&bytes)));
    let k = store();
    match scores(&k).read(&k, |read, _| map.get(read, &199)) {
        Ok(Some(value)) => {
            let mut out = [0; 9];
            out[1..].copy_from_slice(&value.to_le_bytes());
            reply(&out);
        }
        Err(cdk_rsx_store::Error::WrongStore) => reply(&[1]),
        _ => fail("handle probe returned unexpected result"),
    }
}

// Kept separate from the ordinary collection/benchmark endpoints. Qualification
// uses another canister instance so sparse high-address growth does not alter
// benchmark placement or silently reserve space in the store's allocator.
const HIGH_ADDRESS: u64 = (1u64 << 32)
    + cdk_rsx_platform::ARENA_BASE as u64
    + cdk_rsx_platform::ANCHOR_SIZE as u64
    + 65_536
    + 123;
const HIGH_MARKER: &[u8; 16] = b"ICRM64-HIGH-PAGE";
fn high_offset() -> u64 {
    HIGH_ADDRESS - cdk_rsx_platform::ARENA_BASE as u64 - cdk_rsx_platform::ANCHOR_SIZE as u64
}
fn high_memory() -> RetainedMemory {
    checked(unsafe { RetainedMemory::reopen() })
}

#[unsafe(export_name = "canister_query memory_profile")]
pub extern "C" fn memory_profile() {
    let mut out = [0; 24];
    out[..8].copy_from_slice(&(usize::BITS as u64).to_le_bytes());
    let physical =
        core::arch::wasm64::memory_size::<0>() as u64 * cdk_rsx_platform::WASM_PAGE as u64;
    out[8..16].copy_from_slice(&physical.to_le_bytes());
    out[16..].copy_from_slice(&(cdk_rsx_platform::ARENA_LIMIT as u64).to_le_bytes());
    reply(&out);
}

#[unsafe(export_name = "canister_update high_address_write")]
pub extern "C" fn high_address_write() {
    use cdk_rsx_store::Memory;
    let mut memory = high_memory();
    let offset = high_offset();
    if memory.len() > offset {
        fail("high-address probe already initialized");
    }
    checked(memory.grow_to(offset + HIGH_MARKER.len() as u64));
    // A handful of reads proves 64-bit addressing and zero-fill without touching
    // the intervening four gigabytes. Both sides of the 4-GiB boundary are read.
    let base = (cdk_rsx_platform::ARENA_BASE + cdk_rsx_platform::ANCHOR_SIZE) as u64;
    for absolute in [(1u64 << 32) - 16, 1u64 << 32, HIGH_ADDRESS] {
        let mut zero = [0; 16];
        checked(memory.read(absolute - base, &mut zero));
        if zero != [0; 16] {
            fail("fresh retained pages were not zero");
        }
    }
    checked(memory.write(offset, HIGH_MARKER));
    // Distinct writes straddle both the absolute pointer and backend-relative
    // 4-GiB boundaries, catching accidental narrowing at either layer.
    checked(memory.write((1u64 << 32) - base - 8, HIGH_MARKER));
    checked(memory.write((1u64 << 32) - 8, HIGH_MARKER));
    let mut out = [0; 16];
    out[..8].copy_from_slice(&HIGH_ADDRESS.to_le_bytes());
    out[8..].copy_from_slice(&memory.len().to_le_bytes());
    reply(&out);
}

#[unsafe(export_name = "canister_query high_address_read")]
pub extern "C" fn high_address_read() {
    use cdk_rsx_store::Memory;
    let memory = high_memory();
    let mut out = [0; 24];
    checked(memory.read(high_offset(), &mut out[..16]));
    let base = (cdk_rsx_platform::ARENA_BASE + cdk_rsx_platform::ANCHOR_SIZE) as u64;
    for offset in [(1u64 << 32) - base - 8, (1u64 << 32) - 8] {
        let mut marker = [0; 16];
        checked(memory.read(offset, &mut marker));
        if marker != *HIGH_MARKER {
            fail("4-GiB boundary marker corrupted");
        }
    }
    out[16..].copy_from_slice(&memory.len().to_le_bytes());
    reply(&out);
}

#[unsafe(export_name = "canister_update high_address_trap")]
pub extern "C" fn high_address_trap() {
    use cdk_rsx_store::Memory;
    let mut memory = high_memory();
    checked(memory.write(high_offset(), b"this must revert"));
    fail("intentional high-address rollback probe");
}

#[unsafe(export_name = "canister_update high_address_extend")]
pub extern "C" fn high_address_extend() {
    use cdk_rsx_store::Memory;
    let mut memory = high_memory();
    if memory.len() <= high_offset() {
        fail("initialize high-address probe first");
    }
    let base = (cdk_rsx_platform::ARENA_BASE + cdk_rsx_platform::ANCHOR_SIZE) as u64;
    let old_len = memory.len();
    let old_end = base + old_len;
    let physical_end =
        core::arch::wasm64::memory_size::<0>() as u64 * cdk_rsx_platform::WASM_PAGE as u64;
    if old_end >= physical_end {
        fail("qualification requires a partial final page");
    }
    // Deliberate test-only raw writes outside logical bounds emulate stale
    // unexposed capacity. The adapter must clear these bytes before exposure.
    unsafe {
        (old_end as *mut u8).write_volatile(0xab);
        ((physical_end - 1) as *mut u8).write_volatile(0xcd);
    }
    let new_len = physical_end - base + cdk_rsx_platform::WASM_PAGE as u64 + 7;
    checked(memory.grow_to(new_len));
    for offset in [
        old_len,
        physical_end - base - 1,
        physical_end - base,
        new_len - 1,
    ] {
        let mut zero = [0; 1];
        checked(memory.read(offset, &mut zero));
        if zero != [0] {
            fail("retained growth exposed stale capacity");
        }
    }
    // Rejected growth must leave the committed logical extent unchanged.
    if memory.grow_to(cdk_rsx_platform::ARENA_LIMIT as u64).is_ok() || memory.len() != new_len {
        fail("retained capacity rejection changed length");
    }
    reply(&new_len.to_le_bytes());
}
