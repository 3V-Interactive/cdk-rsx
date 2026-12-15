use cdk_rsx_crypto_lean_xmss::*;

const RECORD_BYTES: usize = PUBLIC_KEY_BYTES + MESSAGE_BYTES + SIGNATURE_BYTES;
const KAT: &[u8; RECORD_BYTES] = include_bytes!("vectors/known.kat");
const WRONG_SUMS: &[u8; 2628] = include_bytes!("vectors/wrong-sums.kat");

type Record<'a> = [&'a [u8]; 3];

fn split(bytes: &[u8]) -> Record<'_> {
    let (pk, rest) = bytes.split_at(PUBLIC_KEY_BYTES);
    let (msg, sig) = rest.split_at(MESSAGE_BYTES);
    [pk, msg, sig]
}

fn check_pair(a: Record<'_>, b: Record<'_>, expected: [bool; 2]) {
    assert_eq!(
        verify_bytes_x2([a[0], b[0]], [a[1], b[1]], [a[2], b[2]]),
        expected
    );
}

fn check(input: Record<'_>, expected: bool) {
    let [pk, msg, sig] = input;
    assert_eq!(verify_bytes(pk, msg, sig), expected);
    assert_eq!(verify_bytes_paired(pk, msg, sig), expected);
    check_pair(input, split(KAT), [expected, true]);
    check_pair(split(KAT), input, [true, expected]);
    check_pair(input, input, [expected; 2]);
}

#[cfg_attr(test, test)]
fn upstream_known_answer_and_nine_bit_flips() {
    check(split(KAT), true);
    for offset in [72, 76, 94, 1389, 1390, 1965, 0, 18, 36] {
        let mut bad = *KAT;
        bad[offset] ^= 1;
        check(split(&bad), false);
    }
}

#[cfg_attr(test, test)]
fn reject_off_sum_even_with_the_right_root() {
    for values in WRONG_SUMS.as_chunks::<1314>().0 {
        let mut bad = *KAT;
        bad[76..1390].copy_from_slice(values);
        check(split(&bad), false);
    }
}

#[cfg_attr(test, test)]
fn exact_lengths_and_independent_lanes() {
    for part in 0..3 {
        let mut record = split(KAT);
        let mut bytes = record[part].to_vec();
        let size = bytes.len();
        bytes.push(0);
        for len in [0, size - 1, size + 1] {
            record[part] = &bytes[..len];
            check(record, false);
        }
    }
    check([&[][..]; 3], false);
    let mut late = *KAT;
    late[RECORD_BYTES - 1] ^= 1;
    let mut early = *KAT;
    early[76..1390].copy_from_slice(&WRONG_SUMS[..1314]);
    for bad in [split(&late), split(&early), [&[][..]; 3]] {
        check_pair(bad, split(&late), [false, false]);
        check_pair(split(&early), bad, [false, false]);
    }
}

// The Wasm probe links this same test source as a freestanding library.
#[cfg(not(test))]
#[unsafe(no_mangle)]
pub extern "C" fn verify_wasm() {
    upstream_known_answer_and_nine_bit_flips();
    reject_off_sum_even_with_the_right_root();
    exact_lengths_and_independent_lanes();
    check_pruned(
        include_bytes!(env!("LEAN_XMSS_VALID")),
        include_bytes!(env!("LEAN_XMSS_INVALID")),
    );
}

/// Generate both files with the independent leanVM fixture generator.
#[test]
#[ignore = "set LEAN_XMSS_VALID and LEAN_XMSS_INVALID to matching raw fixture files"]
fn independent_pruned_records() {
    let read = |name| std::fs::read(std::env::var_os(name).unwrap()).unwrap();
    check_pruned(&read("LEAN_XMSS_VALID"), &read("LEAN_XMSS_INVALID"));
}

fn check_pruned(valid: &[u8], invalid: &[u8]) {
    assert_eq!(valid.len(), invalid.len());
    assert!(valid.len().is_multiple_of(RECORD_BYTES));
    let good = valid.as_chunks::<RECORD_BYTES>().0;
    let bad = invalid.as_chunks::<RECORD_BYTES>().0;
    assert!((2..=500).contains(&good.len()));
    for range in [0..36, 36..72, 72..76, 72..RECORD_BYTES] {
        let distinct = good
            .iter()
            .map(|r| &r[range.clone()])
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(distinct.len(), good.len());
    }
    for i in 0..good.len() {
        let j = (i + 1) % good.len();
        let mut flipped = good[i];
        flipped[RECORD_BYTES - 1] ^= 1;
        assert_eq!(flipped, bad[i]);
        check(split(&good[i]), true);
        check(split(&bad[i]), false);
        for (left, x) in [(good, true), (bad, false)] {
            for (right, y) in [(good, true), (bad, false)] {
                check_pair(split(&left[i]), split(&right[j]), [x, y]);
            }
        }
    }
}
