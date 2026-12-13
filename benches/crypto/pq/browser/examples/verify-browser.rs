//! Replay public worker outputs on stdin. No key generation or signing here.
#[path = "../src/batch.rs"]
mod batch;

use cdk_rsx_crypto_mldsa as ml;
use ml_dsa::MlDsa44;
use std::io::{self, Read};

fn main() -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut storage = [[0; size_of::<batch::Row>()]; batch::MAX_ROWS];
    let (mut batches, mut pairs, mut tails, mut rejected) = (0, 0, 0, 0);
    let mut count = [0];
    while input.read(&mut count)? != 0 {
        let n = usize::from(count[0]);
        assert!((1..=batch::MAX_ROWS).contains(&n), "bad batch length");
        let mut mask = [0; 2];
        input.read_exact(&mut mask)?;
        let expected = u16::from_le_bytes(mask);
        let rows = &mut storage[..n];
        input.read_exact(rows.as_flattened_mut())?;
        assert_eq!(batch::verify(rows), expected, "native batch {batches}");
        for (i, row) in rows.iter().enumerate() {
            let r = batch::decode(row);
            let valid = expected & (1 << i) != 0;
            let key = ml::PublicKey::from_bytes(r.key).unwrap();
            assert_eq!(
                key.verify(r.message, r.context, r.signature),
                valid,
                "fips204 batch {batches} row {i}"
            );
            let key = ml_dsa::VerifyingKey::<MlDsa44>::decode(&(*r.key).into());
            let reference = ml_dsa::Signature::try_from(r.signature)
                .is_ok_and(|s| key.verify_with_context(r.message, r.context, &s));
            assert_eq!(reference, valid, "RustCrypto batch {batches} row {i}");
            rejected += usize::from(!valid);
        }
        batches += 1;
        pairs += n / 2;
        tails += n % 2;
    }
    assert!(batches > 0, "empty replay");
    println!(
        "{}",
        serde_json::json!({
            "batches": batches, "pairs": pairs, "tails": tails, "rejected": rejected,
        })
    );
    Ok(())
}
