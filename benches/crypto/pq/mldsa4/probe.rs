//! Import-free standalone probe. The host groups rows by the full public
//! key before the call and scatters each result back to its original index.
use cdk_rsx_crypto_mldsa::{PUBLIC_KEY_BYTES, SIGNATURE_BYTES, WORKSPACE_BYTES, with_workspace};

const LIMIT: usize = 500;
type Key = [u8; PUBLIC_KEY_BYTES];
type Record = [u8; PUBLIC_KEY_BYTES + 36 + SIGNATURE_BYTES];

fn split(row: &Record) -> (&Key, &[u8], &[u8]) {
    let (key, tail) = row.split_first_chunk().unwrap();
    let (message, signature) = tail.split_at(36);
    (key, message, signature)
}

#[unsafe(no_mangle)]
pub extern "C" fn run(
    records: &[Record; LIMIT],
    n: usize,
    bytes: &mut [u8; WORKSPACE_BYTES],
    results: &mut [u8; LIMIT],
) -> usize {
    let mut groups = records[..n]
        .chunk_by(|a, b| a[..PUBLIC_KEY_BYTES] == b[..PUBLIC_KEY_BYTES])
        .peekable();
    with_workspace(bytes, |work| {
        let mut i = 0;
        let mut count = 0;
        while let Some(group) = groups.next() {
            #[cfg(fresh_pair)]
            if group.len() == 1 && groups.peek().is_some_and(|next| next.len() == 1) {
                let (pk0, m0, s0) = split(&group[0]);
                let (pk1, m1, s1) = split(&groups.next().unwrap()[0]);
                let pair = work.verify_pair_bytes([pk0, pk1], [m0, m1], [b""; 2], [s0, s1]);
                results[i..i + 2].copy_from_slice(&pair.map(u8::from));
                count += 2;
                i += 2;
                continue;
            }
            work.prepare_paired_bytes(split(&group[0]).0);
            count += 1;
            for row in group {
                let (_, message, signature) = split(row);
                results[i] = u8::from(work.verify(message, b"", signature));
                i += 1;
            }
        }
        count
    })
    .unwrap()
}
