#![no_std]
#![feature(simd_wasm64)]
#![allow(unsafe_op_in_unsafe_fn)]

const BASE: usize = 16 * 1024 * 1024;
const PAGE: usize = 65536;
const REGIONS: usize = 128;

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
    unsafe { ic_trap(b"region probe assertion".as_ptr() as i64, 22) }
}

#[inline(never)]
unsafe fn execute(
    backend: u64,
    write: bool,
    stride: usize,
    operations: usize,
    scratch: *mut u64,
) -> (u64, u64) {
    let mut checksum = 0u64;
    let start = performance_counter(0) as u64;
    for i in 0..operations {
        let offset = i * stride;
        let expected = (offset / 4096 + 1) as u64;
        let value = match (backend, write) {
            (0, false) => ((BASE + offset) as *const u64).read_volatile(),
            (0, true) => {
                ((BASE + offset) as *mut u64).write_volatile(expected);
                expected
            }
            (1, false) => {
                stable64_read(scratch as i64, offset as i64, 8);
                scratch.read_volatile()
            }
            (1, true) => {
                scratch.write_volatile(expected);
                stable64_write(offset as i64, scratch as i64, 8);
                expected
            }
            _ => panic!("backend"),
        };
        assert_eq!(value, expected);
        checksum += value;
    }
    (performance_counter(0) as u64 - start, checksum)
}

#[unsafe(export_name = "canister_init")]
pub extern "C" fn init() {
    unsafe {
        let wanted = (BASE + REGIONS * PAGE) / PAGE;
        let existing = core::arch::wasm64::memory_size::<0>();
        if existing < wanted {
            assert_ne!(
                core::arch::wasm64::memory_grow::<0>(wanted - existing),
                usize::MAX
            );
        }
        assert_eq!(stable64_size(), 0);
        assert_eq!(stable64_grow(REGIONS as i64), 0);
        // Commit a nonzero word in every 4-KiB subregion before measuring.
        // The test therefore does not rely on untouched zero-page behavior.
        for offset in (0..REGIONS * PAGE).step_by(4096) {
            let word = (offset / 4096 + 1) as u64;
            ((BASE + offset) as *mut u64).write_volatile(word);
            stable64_write(offset as i64, (&word as *const u64) as i64, 8);
        }
    }
}

#[unsafe(export_name = "canister_update probe")]
pub extern "C" fn probe() {
    unsafe {
        assert_eq!(msg_arg_data_size(), 32);
        let mut input = [0u8; 32];
        msg_arg_data_copy(input.as_mut_ptr() as i64, 0, 32);
        let word = |at| u64::from_le_bytes(input[at..at + 8].try_into().unwrap());
        let backend = word(0);
        let mode = word(8);
        let stride = word(16) as usize;
        let operations = word(24) as usize;
        assert!(backend <= 1 && mode <= 2);
        assert!(matches!(stride, 0 | 4096 | 65536));
        assert!((1..=64).contains(&operations));
        let mut scratch = 0u64;
        // The stable destination/source is already in a touched, dirty stack
        // region before either counter starts. Keep the destination constant.
        (&mut scratch as *mut u64).write_volatile(0);
        let first = execute(backend, mode == 1, stride, operations, &mut scratch);
        let second = execute(backend, mode != 0, stride, operations, &mut scratch);
        assert_eq!(first.1, second.1);
        // Verification is outside both timed intervals. Writes store the same
        // committed values, so every request begins with identical logical data.
        for i in 0..operations {
            let offset = i * stride;
            let expected = (offset / 4096 + 1) as u64;
            let actual = if backend == 0 {
                ((BASE + offset) as *const u64).read_volatile()
            } else {
                stable64_read((&mut scratch as *mut u64) as i64, offset as i64, 8);
                scratch
            };
            assert_eq!(actual, expected);
        }
        let words = [first.0, second.0, first.1, second.1, operations as u64, 1];
        let mut reply = [0u8; 48];
        for (i, word) in words.into_iter().enumerate() {
            reply[i * 8..i * 8 + 8].copy_from_slice(&word.to_le_bytes());
        }
        msg_reply_data_append(reply.as_ptr() as i64, 48);
        msg_reply();
    }
}
