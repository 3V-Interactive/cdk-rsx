// Actual-source target witness. The Root's metadata allocator is modeled by
// Global; the canonical methods themselves are staged without rewriting.
fn owner_report() -> u8 {
    let root = fresh_root(17);
    let canonical = root.owner().unwrap();
    let valid = root.validate(canonical).is_ok();
    let altered = CollectionId { owner: canonical.owner + (1u64 << 32), ..canonical };
    let checked = root.validate(altered) == Err(Error::InvalidInput("retired Minima owner"));
    let foreign = CollectionId { domain: 18, ..altered };
    let precedence = root.validate(foreign) == Err(Error::InvalidInput("foreign Minima owner"));
    let outside = root.validate(CollectionId { owner: u64::MAX, ..canonical })
        == Err(Error::InvalidInput("retired Minima owner"));
    root.retire_owner(canonical);
    let replacement = root.owner().unwrap();
    let stale = root.validate(canonical) == Err(Error::InvalidInput("retired Minima owner"))
        && root.validate(replacement).is_ok();
    root.retire_owner(replacement);
    valid as u8 | (checked as u8) << 1 | (precedence as u8) << 2
        | (outside as u8) << 3 | (stale as u8) << 4
}
#[cfg(not(target_arch="wasm32"))]
fn main() { println!("{}", owner_report()); }
#[cfg(target_arch="wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn report() -> u32 { owner_report() as u32 }
#[cfg(target_arch="wasm32")]
#[link(wasm_import_module="ic0")]
unsafe extern "C" {
    fn msg_reply_data_append(src: usize, size: usize);
    fn msg_reply();
    fn msg_arg_data_size() -> usize;
    fn msg_arg_data_copy(dst: usize, offset: usize, size: usize);
    fn performance_counter(counter: u32) -> u64;
}
#[cfg(target_arch="wasm32")]
#[unsafe(export_name="canister_query check")]
pub extern "C" fn check() {
    let response = [usize::BITS as u8, owner_report()];
    unsafe { msg_reply_data_append(response.as_ptr() as usize, response.len()); msg_reply(); }
}
#[cfg(target_arch="wasm32")]
#[unsafe(export_name="canister_query work")]
pub extern "C" fn work() {
    assert!(unsafe { msg_arg_data_size() } == 4);
    let mut input = [0u8; 4];
    unsafe { msg_arg_data_copy(input.as_mut_ptr() as usize, 0, 4); }
    let count = u32::from_le_bytes(input);
    assert!(count <= 65_536);
    let root = fresh_root(17);
    let canonical = root.owner().unwrap();
    let start = unsafe { performance_counter(0) };
    let mut completed = 0u64;
    for _ in 0..count {
        let id = std::hint::black_box(canonical);
        assert!(root.validate(id).is_ok());
        completed += 1;
    }
    let instructions = unsafe { performance_counter(0) } - start;
    root.retire_owner(canonical);
    let mut response = [0u8; 16];
    response[..8].copy_from_slice(&instructions.to_le_bytes());
    response[8..].copy_from_slice(&completed.to_le_bytes());
    unsafe { msg_reply_data_append(response.as_ptr() as usize, response.len()); msg_reply(); }
}
