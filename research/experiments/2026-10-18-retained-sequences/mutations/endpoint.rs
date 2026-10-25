
#[update]
fn hash_mutation(operation: u8, keys: Vec<u64>) -> (u64, u64, u64) {
    let start = cdk_rsx::api::instruction_counter();
    let (hot, count) = root::with(|app| app.hash_mutation(operation, &keys));
    (cdk_rsx::api::instruction_counter() - start, hot, count)
}
