#![no_std]
#![feature(simd_wasm64)]
#![allow(unsafe_op_in_unsafe_fn)]

// Standalone access-strategy experiment, deliberately not an alternate Store.
const BASE: usize = 16 * 1024 * 1024;
const SCRATCH: usize = 8 * 1024 * 1024;
const PAGE: usize = 65536;
const NODES: usize = 1 + 32 + 1024;
const HEADER: usize = 96;
const PAYLOAD: usize = 528;
const EXTENT: usize = HEADER + PAYLOAD;
const SLOT: usize = 640;
const CACHE: usize = 128;
const PAGE_CACHE: usize = 9 * 1024 * 1024;
const MAGIC: u64 = 0x52535850524f4245;
const DENSE_OFFSET: usize = NODES * PAGE;
const SPACE: usize = DENSE_OFFSET + NODES * SLOT;

#[link(wasm_import_module = "ic0")]
unsafe extern "C" {
    fn performance_counter(kind: i32) -> i64;
    fn msg_arg_data_size() -> i64;
    fn msg_arg_data_copy(dst: i64, offset: i64, size: i64);
    fn msg_reply_data_append(src: i64, size: i64);
    fn msg_reply();
    fn stable64_size() -> i64;
    fn stable64_grow(pages: i64) -> i64;
    fn stable64_read(dst: i64, offset: i64, size: i64);
    fn stable64_write(offset: i64, src: i64, size: i64);
    #[link_name = "trap"]
    fn ic_trap(src: i64, size: i64) -> !;
}
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { ic_trap(b"stable fetch probe assertion".as_ptr() as i64, 28) }
}
unsafe fn word(ptr: *const u8, offset: usize) -> u64 {
    assert!(offset + 8 <= EXTENT);
    ptr.add(offset).cast::<u64>().read_volatile()
}
fn put(bytes: &mut [u8], offset: usize, value: u64) {
    bytes[offset..offset+8].copy_from_slice(&value.to_le_bytes());
}
unsafe fn validate(ptr: *const u8, id: usize) {
    assert_eq!(word(ptr, 0), MAGIC);
    assert_eq!(word(ptr, 8), id as u64);
    assert_eq!(word(ptr, 16), 1); // fixed committed incarnation
    assert_eq!(word(ptr, 24), PAYLOAD as u64);
}
fn offset(id: usize, layout: usize) -> usize {
    assert!(id < NODES && layout <= 1);
    if layout == 0 { id * PAGE } else { DENSE_OFFSET + id * SLOT }
}
struct Reader { backend: usize, access: usize, layout: usize, ids: [usize; CACHE], used: usize }
impl Reader {
    unsafe fn page(&mut self, page: usize) -> *const u8 {
        if let Some(slot) = self.ids[..self.used].iter().position(|&stored| stored == page) {
            return (PAGE_CACHE + slot * 4096) as *const u8;
        }
        assert!(self.used < CACHE && page < SPACE.div_ceil(4096));
        let ptr = (PAGE_CACHE + self.used * 4096) as *mut u8;
        stable64_read(ptr as i64, (page * 4096) as i64, 4096);
        self.ids[self.used] = page; self.used += 1; ptr
    }
    unsafe fn node(&mut self, id: usize) -> *const u8 {
        let source = offset(id, self.layout);
        if self.backend == 0 {
            let ptr = (BASE + source) as *const u8;
            validate(ptr, id);
            return ptr.add(HEADER);
        }
        let ptr = if self.access == 3 {
            let page = source / 4096;
            let within = source % 4096;
            let available = core::cmp::min(EXTENT, 4096 - within);
            let first = self.page(page);
            let dst = SCRATCH as *mut u8;
            core::ptr::copy_nonoverlapping(first.add(within), dst, available);
            if available < EXTENT {
                let second = self.page(page + 1);
                core::ptr::copy_nonoverlapping(second, dst.add(available), EXTENT - available);
            }
            validate(dst, id); dst
        } else if self.access == 2 {
            if let Some(slot) = self.ids[..self.used].iter().position(|&stored| stored == id) {
                return (SCRATCH + slot * SLOT + HEADER) as *const u8;
            }
            assert!(self.used < CACHE);
            let ptr = (SCRATCH + self.used * SLOT) as *mut u8;
            // Static extent check precedes the read. There is no length from
            // untrusted stored bytes controlling the syscall or destination.
            stable64_read(ptr as i64, source as i64, EXTENT as i64);
            validate(ptr, id);
            self.ids[self.used] = id;
            self.used += 1;
            ptr
        } else {
            let ptr = SCRATCH as *mut u8;
            if self.access == 0 {
                stable64_read(ptr as i64, source as i64, HEADER as i64);
                validate(ptr, id);
                stable64_read(ptr.add(HEADER) as i64, (source + HEADER) as i64, PAYLOAD as i64);
            } else {
                stable64_read(ptr as i64, source as i64, EXTENT as i64);
                validate(ptr, id);
            }
            ptr
        };
        ptr.add(HEADER)
    }
    unsafe fn lookup(&mut self, key: u64) -> u64 {
        assert!(key < 32768);
        let mut id = 0;
        for level in 0..3 {
            let node = self.node(id);
            assert_eq!(word(node, 8), 32);
            let kind = word(node, 0);
            assert_eq!(kind, (level == 2) as u64);
            // Same lower-bound search and same keys for every strategy.
            let mut lo = 0usize;
            let mut hi = 32usize;
            while lo < hi {
                let mid = (lo + hi) / 2;
                if word(node, 16 + mid * 8) < key { lo = mid + 1; } else { hi = mid; }
            }
            assert!(lo < 32);
            let value = word(node, 272 + lo * 8);
            if kind == 1 {
                assert_eq!(word(node, 16 + lo * 8), key);
                return value;
            }
            id = value as usize;
        }
        panic!("tree depth");
    }
}
#[inline(never)]
unsafe fn pass(reader: &mut Reader, count: usize) -> (u64, u64) {
    let start = performance_counter(0) as u64;
    let mut sum = 0;
    for i in 0..count {
        let key = ((i * 7919 + 12345) % 32768) as u64;
        let actual = reader.lookup(key);
        assert_eq!(actual, key * 7 + 11);
        sum += actual;
    }
    (performance_counter(0) as u64 - start, sum)
}
#[unsafe(export_name = "canister_init")]
pub extern "C" fn init() {
    unsafe {
        let wanted = (BASE + SPACE).div_ceil(PAGE);
        let current = core::arch::wasm64::memory_size::<0>();
        if current < wanted { assert_ne!(core::arch::wasm64::memory_grow::<0>(wanted-current), usize::MAX); }
        assert_eq!(stable64_size(), 0);
        assert_eq!(stable64_grow(SPACE.div_ceil(PAGE) as i64), 0);
        // Nonzero committed scratch avoids depending on untouched zero pages.
        for at in (0..CACHE*SLOT).step_by(4096) { ((SCRATCH+at) as *mut u64).write_volatile(1); }
        for at in (0..CACHE*4096).step_by(4096) { ((PAGE_CACHE+at) as *mut u64).write_volatile(1); }
        for id in 0..NODES {
            let mut bytes = [0u8; EXTENT];
            put(&mut bytes, 0, MAGIC); put(&mut bytes, 8, id as u64);
            put(&mut bytes, 16, 1); put(&mut bytes, 24, PAYLOAD as u64);
            let p = &mut bytes[HEADER..];
            put(p, 0, (id >= 33) as u64); put(p, 8, 32);
            for i in 0..32 {
                let (key, child) = if id == 0 {
                    (((i+1)*1024-1) as u64, (1+i) as u64)
                } else if id < 33 {
                    (((id-1)*1024+(i+1)*32-1) as u64, (33+(id-1)*32+i) as u64)
                } else {
                    let key = ((id-33)*32+i) as u64;
                    (key, key*7+11)
                };
                put(p, 16+i*8, key); put(p, 272+i*8, child);
            }
            for layout in 0..2 {
                let target = offset(id, layout);
                core::ptr::copy_nonoverlapping(bytes.as_ptr(), (BASE+target) as *mut u8, EXTENT);
                stable64_write(target as i64, bytes.as_ptr() as i64, EXTENT as i64);
            }
        }
    }
}
unsafe fn run() {
    assert_eq!(msg_arg_data_size(), 40);
    let mut input = [0u8; 40];
    msg_arg_data_copy(input.as_mut_ptr() as i64, 0, 40);
    let get = |at| u64::from_le_bytes(input[at..at+8].try_into().unwrap()) as usize;
    let (backend, access, layout, count, scratch) = (get(0), get(8), get(16), get(24), get(32));
    assert!(backend <= 1 && access <= 3 && layout <= 1 && scratch <= 1);
    assert!(matches!(count, 1 | 32));
    let mut reader = Reader { backend, access, layout, ids: [usize::MAX; CACHE], used: 0 };
    let prep_start = performance_counter(0) as u64;
    if scratch == 0 && backend == 1 {
        let size = if access == 2 { CACHE*SLOT } else { EXTENT };
        for at in (0..size).step_by(4096) { ((SCRATCH+at) as *mut u64).write_volatile(1); }
        if access == 3 { for at in (0..CACHE*4096).step_by(4096) { ((PAGE_CACHE+at) as *mut u64).write_volatile(1); } }
    }
    let prep = performance_counter(0) as u64 - prep_start;
    let first = pass(&mut reader, count);
    // Cache persists only within this endpoint and includes the first pass.
    let second = pass(&mut reader, count);
    assert_eq!(first.1, second.1);
    let output = [prep, first.0, second.0, first.1, second.1, count as u64, reader.used as u64, 1];
    let mut reply = [0u8; 64];
    for (i, value) in output.into_iter().enumerate() { put(&mut reply, i*8, value); }
    msg_reply_data_append(reply.as_ptr() as i64, 64); msg_reply();
}
#[unsafe(export_name = "canister_update probe_update")]
pub extern "C" fn update() { unsafe { run() } }
#[unsafe(export_name = "canister_query probe_query")]
pub extern "C" fn query() { unsafe { run() } }
