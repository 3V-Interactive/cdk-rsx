//! Print registered benchmark IDs and their measurement contracts.
fn main() {
    for case in cdk_rsx_crypto_bench_cases::cases() {
        println!("{}\t{}", case.id, case.description);
    }
}
