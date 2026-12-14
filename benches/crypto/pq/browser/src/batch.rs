//! Shared public-record verifier for Chromium and the native replay tool.
use cdk_rsx_crypto_mldsa as ml;

pub const MAX_ROWS: usize = 10;
pub type Row = [u8; 256 + 8 + ml::SIGNATURE_BYTES + ml::PUBLIC_KEY_BYTES];

pub struct Input<'a> {
    pub message: &'a [u8],
    pub context: &'a [u8],
    pub signature: &'a [u8],
    pub key: &'a [u8; ml::PUBLIC_KEY_BYTES],
}

pub fn decode(row: &Row) -> Input<'_> {
    let (message, rest) = row.split_at(256);
    let (context, rest) = rest.split_at(8);
    let (signature, key) = rest.split_at(ml::SIGNATURE_BYTES);
    Input {
        message,
        context,
        signature,
        key: key.try_into().unwrap(),
    }
}

// Bit i belongs to row i. A malformed lane must never suppress its sibling.
pub fn verify(rows: &[Row]) -> u16 {
    assert!((1..=MAX_ROWS).contains(&rows.len()));
    #[repr(align(8))]
    struct Aligned([u8; ml::WORKSPACE_BYTES]);

    ml::with_workspace(&mut Aligned([0; ml::WORKSPACE_BYTES]).0, |work| {
        let mut mask = 0;
        let (pairs, tail) = rows.as_chunks::<2>();
        for (i, [left, right]) in pairs.iter().enumerate() {
            let a = decode(left);
            let b = decode(right);
            let [x, y] = work.verify_pair_bytes(
                [a.key, b.key],
                [a.message, b.message],
                [a.context, b.context],
                [a.signature, b.signature],
            );
            mask |= (u16::from(x) | (u16::from(y) << 1)) << (2 * i);
        }
        if let [last] = tail {
            let row = decode(last);
            work.prepare_paired_bytes(row.key);
            mask |= u16::from(work.verify(row.message, row.context, row.signature))
                << (2 * pairs.len());
        }
        mask
    })
    .unwrap()
}
