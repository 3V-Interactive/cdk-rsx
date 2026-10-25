//! Diagnostic-only actual-IC allocator lifetime and rollback checks.
use std::cell::RefCell;
thread_local! {
    static HELD: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static POOL: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
}
fn sum(bytes: &[u8]) -> u64 {
    bytes.iter().map(|b| u64::from(*b)).sum()
}
fn local(bytes: &[u8]) -> bool {
    let base = cdk_rsx::codec_heap_profile().base;
    base != 0 && (bytes.as_ptr().addr() as u64).wrapping_sub(base) < 32 * 1024
}
#[cdk_rsx::update]
fn codec_hold(bytes: Vec<u8>) -> (u64, u64, bool) {
    let output = (bytes.len() as u64, sum(&bytes), local(&bytes));
    HELD.with_borrow_mut(|held| *held = bytes);
    output
}
#[cdk_rsx::query]
fn codec_held() -> (u64, u64, bool) {
    HELD.with_borrow(|bytes| (bytes.len() as u64, sum(bytes), local(bytes)))
}
#[cdk_rsx::update]
fn codec_resize(size: u64) -> (u64, u64, bool) {
    HELD.with_borrow_mut(|bytes| {
        bytes.resize(size as usize, 0x5a);
        (bytes.len() as u64, sum(bytes), local(bytes))
    })
}
#[cdk_rsx::update]
fn codec_fill() -> (u64, u64) {
    let mut blocks = Vec::with_capacity(40);
    cdk_rsx::codec_allocations(|| {
        for value in 0..40 {
            blocks.push(vec![value; 1024]);
        }
    });
    let compact = blocks.iter().filter(|bytes| local(bytes)).count() as u64;
    POOL.with_borrow_mut(|held| *held = blocks);
    (compact, 40 - compact)
}
#[cdk_rsx::update]
fn codec_clear() -> bool {
    POOL.with_borrow_mut(Vec::clear);
    HELD.with_borrow_mut(Vec::clear);
    // New allocations outside codec scopes use System even after a trapped
    // nested codec selection. Clear left enough free pool space to detect it.
    let ordinary = vec![0x81; 128];
    !local(&ordinary)
}
#[cdk_rsx::update]
fn codec_nested() -> bool {
    let escaped = cdk_rsx::codec_allocations(|| {
        let first = vec![0x35; 128];
        let second = cdk_rsx::codec_allocations(|| vec![0x49; 128]);
        assert!(local(&first) && local(&second));
        (first, second)
    });
    assert_eq!(sum(&escaped.0), 0x35 * 128);
    assert_eq!(sum(&escaped.1), 0x49 * 128);
    let published = cdk_rsx::general_heap_bytes(escaped.0);
    assert!(!local(&published));
    assert_eq!(sum(&published), 0x35 * 128);
    let ordinary = vec![0x81; 128];
    !local(&ordinary)
}
#[cdk_rsx::update]
fn codec_trap() {
    cdk_rsx::codec_allocations(|| {
        POOL.with_borrow_mut(Vec::clear);
        HELD.with_borrow_mut(|bytes| {
            bytes.resize(100_000, 0x73);
            bytes[0] ^= 0xff;
        });
        let temporary = vec![0x19; 16_000];
        assert!(local(&temporary));
        cdk_rsx::trap("intentional codec rollback qualification");
    });
}
const PING_METHOD_ID: u64 = 0x48525001;
const PING_LIMITS: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 64,
    allocation: 1024,
    nodes: 16,
    depth: 4,
};
#[cdk_rsx::update(raw, max_arg_bytes = 64)]
fn codec_ping(bytes: Vec<u8>) -> Vec<u8> {
    cdk_rsx::wire::decode_request::<()>(PING_METHOD_ID, &bytes, PING_LIMITS)
        .expect("codec ping request");
    let blocks = cdk_rsx::codec_allocations(|| (0..40).map(|v| vec![v; 1024]).collect::<Vec<_>>());
    let total: u64 = blocks.iter().map(|b| sum(b)).sum();
    cdk_rsx::wire::encode_response(PING_METHOD_ID, &total, PING_LIMITS)
        .expect("codec ping response")
}
#[cdk_rsx::update]
async fn codec_await(mut bytes: Vec<u8>) -> (u64, u64, bool, bool) {
    let before = sum(&bytes);
    let size = bytes.len();
    let pooled = local(&bytes);
    let request = cdk_rsx::wire::encode_request(PING_METHOD_ID, &(), PING_LIMITS)
        .expect("codec ping request");
    let response = cdk_rsx::call::Call::unbounded_wait(cdk_rsx::api::canister_self(), "codec_ping")
        .with_raw_args(&request)
        .await
        .expect("self call")
        .into_bytes();
    let _: u64 = cdk_rsx::wire::decode_response(PING_METHOD_ID, &response, PING_LIMITS)
        .expect("codec ping response");
    assert_eq!(sum(&bytes), before);
    bytes.resize(100_000, 0x5a);
    assert_eq!(sum(&bytes[..size]), before);
    (bytes.len() as u64, sum(&bytes), pooled, local(&bytes))
}
