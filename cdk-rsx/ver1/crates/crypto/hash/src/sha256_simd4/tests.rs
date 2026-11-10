use super::*;
use std::{vec, vec::Vec};

#[derive(Clone, Copy)]
pub(super) enum WipeKind {
    Packed,
    Parallel,
    Shared,
    Tails,
    Scalar,
    Stream,
}

#[derive(Clone, Copy, Default)]
struct WipeRecord {
    counts: [usize; 6],
    nonzero: usize,
}

std::thread_local! {
    static WIPE_RECORD: std::cell::Cell<WipeRecord> = const {
        std::cell::Cell::new(WipeRecord { counts: [0; 6], nonzero: 0 })
    };
}

// Called inside the real production Drop bodies after erasure, while the
// initialized object is still alive. This never reads freed or dead storage.
pub(super) fn record_wipe(kind: WipeKind, zero: bool) {
    WIPE_RECORD.with(|record| {
        let mut next = record.get();
        next.counts[kind as usize] += 1;
        next.nonzero += usize::from(!zero);
        record.set(next);
    });
}

fn inspect_wipes(action: impl FnOnce(), required: &[WipeKind]) {
    WIPE_RECORD.with(|record| record.set(WipeRecord::default()));
    action();
    WIPE_RECORD.with(|record| {
        let observed = record.get();
        assert_eq!(
            observed.nonzero, 0,
            "owned backing retained nonzero data after Drop wipe"
        );
        for &kind in required {
            assert!(
                observed.counts[kind as usize] > 0,
                "missing owned-buffer Drop category {}",
                kind as usize
            );
        }
    });
}

fn input(length: usize, lane: usize) -> Vec<u8> {
    (0..length)
        .map(|i| ((i * 29 + i / 251 + lane * 73 + (lane / 256) * (i % 7)) & 255) as u8)
        .collect()
}

fn expected(inputs: [&[u8]; 4]) -> [[u8; 32]; 4] {
    inputs.map(crate::baseline::sha256)
}

fn check(inputs: [&[u8]; 4]) {
    let mut actual = [[0xa5; 32]; 4];
    sha2564(inputs, &mut actual).unwrap();
    assert_eq!(actual, expected(inputs));
}

fn from_hex(hex: &str) -> [u8; 32] {
    assert_eq!(hex.len(), 64);
    core::array::from_fn(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap())
}

#[test]
fn nist_known_answers() {
    let vectors: [(&[u8], &str); 4] = [
        (b"", "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        (b"abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        (
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        ),
        (
            b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
            "cf5b16a778af8380036ce59e7b0492370b249b11e8f07a51afac45037afee9d1",
        ),
    ];
    let mut actual = [[0; 32]; 4];
    sha2564(vectors.map(|(message, _)| message), &mut actual).unwrap();
    assert_eq!(actual, vectors.map(|(_, digest)| from_hex(digest)));

    let million_a = vec![b'a'; 1_000_000];
    sha2564([&million_a; 4], &mut actual).unwrap();
    assert_eq!(
        actual,
        [from_hex("cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"); 4]
    );
}

#[test]
fn every_length_through_33_blocks() {
    for length in 0..=2112 {
        let messages = core::array::from_fn::<_, 4, _>(|lane| input(length, lane));
        check(messages.each_ref().map(Vec::as_slice));
    }
    for length in [8191, 8192, 8193, 65535, 65536, 65537] {
        let messages = core::array::from_fn::<_, 4, _>(|lane| input(length, lane));
        check(messages.each_ref().map(Vec::as_slice));
    }
}

#[test]
fn ragged_lengths_and_lane_permutations() {
    for lengths in [
        [0, 1, 55, 56],
        [63, 64, 65, 81],
        [128, 256, 512, 2048],
        [8192, 3, 1025, 64],
        [18, 81, 49, 59],
    ] {
        let messages = core::array::from_fn::<_, 4, _>(|lane| input(lengths[lane], lane));
        for rotation in 0..4 {
            check(core::array::from_fn(|lane| {
                messages[(lane + rotation) % 4].as_slice()
            }));
        }
    }
}

#[test]
fn every_stream_partition_and_ragged_update() {
    let messages = core::array::from_fn::<_, 4, _>(|lane| input(4096 + lane * 59, lane));
    let refs = messages.each_ref().map(Vec::as_slice);
    let answer = expected(refs);
    for chunk in 1..=129 {
        let mut context = Sha256x4::new();
        let mut offsets = [0usize; 4];
        while offsets
            .iter()
            .enumerate()
            .any(|(lane, &offset)| offset < messages[lane].len())
        {
            let pieces: [&[u8]; 4] = core::array::from_fn(|lane| {
                let take = (chunk + lane * 17).min(messages[lane].len() - offsets[lane]);
                let start = offsets[lane];
                offsets[lane] += take;
                &messages[lane][start..start + take]
            });
            context.update(pieces).unwrap();
            context.update([&[]; 4]).unwrap();
        }
        let mut actual = [[0; 32]; 4];
        context.digest(&mut actual);
        assert_eq!(actual, answer, "digest partition {chunk}");
        context.finalize(&mut actual);
        assert_eq!(actual, answer, "finalize partition {chunk}");
    }
}

#[test]
fn snapshots_continuation_and_reset() {
    let messages = core::array::from_fn::<_, 4, _>(|lane| input(256, lane));
    for split in 0..=256 {
        let mut context = Sha256x4::new();
        context
            .update(messages.each_ref().map(|message| &message[..split]))
            .unwrap();
        let mut actual = [[0; 32]; 4];
        context.digest(&mut actual);
        assert_eq!(
            actual,
            expected(messages.each_ref().map(|message| &message[..split]))
        );
        context
            .update(messages.each_ref().map(|message| &message[split..]))
            .unwrap();
        context.digest(&mut actual);
        assert_eq!(actual, expected(messages.each_ref().map(Vec::as_slice)));
        context.reset();
        context.finalize(&mut actual);
        assert_eq!(actual, [crate::baseline::sha256(&[]); 4]);
    }
}

#[test]
fn length_rejection_is_atomic_across_lanes() {
    let mut context = Sha256x4::new();
    context.update([b"prefix"; 4]).unwrap();
    context.lengths[3] = u64::MAX / 8;
    let before = context.clone();
    assert_eq!(context.update([b"x"; 4]), Err(Error::InputTooLong));
    let mut words_before = [[0; 8]; 4];
    let mut words_after = [[0; 8]; 4];
    lanes::unpack(&before.words, &mut words_before);
    lanes::unpack(&context.words, &mut words_after);
    assert_eq!(words_before, words_after);
    assert_eq!(context.tails, before.tails);
    assert_eq!(context.lengths, before.lengths);
    assert_eq!(check_length(u64::MAX, 1), Err(Error::InputTooLong));
    assert_eq!(check_length(u64::MAX / 8, 0), Ok(u64::MAX / 8));
}

#[test]
fn complete_raw_compression_with_distinct_initial_states() {
    for count in 0..=33 {
        let messages = core::array::from_fn::<_, 4, _>(|lane| input(count * 64, lane));
        let mut actual = core::array::from_fn(|lane| {
            INITIAL256.map(|word| word.wrapping_add(lane as u32 * 0x1234567))
        });
        let mut answer = actual;
        for lane in 0..4 {
            for block in messages[lane].chunks_exact(64) {
                crate::baseline::compress256(&mut answer[lane], block.try_into().unwrap());
            }
        }
        compress256_4_blocks(&mut actual, messages.each_ref().map(Vec::as_slice)).unwrap();
        assert_eq!(actual, answer, "block count {count}");
    }
}

#[test]
fn raw_compression_rejection_does_not_write_states() {
    let mut states = [INITIAL256; 4];
    let block = [0u8; 64];
    assert_eq!(
        compress256_4_blocks(&mut states, [&block, &block, &block, &block[..63]]),
        Err(CompressionError::UnequalLengths)
    );
    assert_eq!(states, [INITIAL256; 4]);
    assert_eq!(
        compress256_4_blocks(&mut states, [&block[..63]; 4]),
        Err(CompressionError::IncompleteBlock)
    );
    assert_eq!(states, [INITIAL256; 4]);
}

#[test]
fn cohort_counts_and_honest_scalar_tails() {
    for count in [1, 8, 32, 100, 128, 500] {
        for length in [32, 128, 256, 512, 2048] {
            let messages: Vec<_> = (0..count).map(|lane| input(length, lane)).collect();
            let unique: std::collections::BTreeSet<_> = messages.iter().collect();
            assert_eq!(unique.len(), count, "actual distinct cohort population");
            let mut outputs = vec![[0; 32]; count];
            let mut offset = 0;
            while offset + 4 <= count {
                sha2564(
                    core::array::from_fn(|lane| messages[offset + lane].as_slice()),
                    (&mut outputs[offset..offset + 4]).try_into().unwrap(),
                )
                .unwrap();
                offset += 4;
            }
            while offset < count {
                outputs[offset] = crate::sha256(&messages[offset]);
                offset += 1;
            }
            for (output, message) in outputs.iter().zip(&messages) {
                assert_eq!(*output, crate::baseline::sha256(message));
            }
        }
    }
}

#[test]
fn python_hashlib_all_lengths_and_certification_shapes() {
    // Every entry is checked, not sampled. The fixture is generated by the
    // retained Python script and includes four different contents per length.
    for line in include_str!("python-vectors.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let mut fields = line.split_whitespace();
        let length: usize = fields.next().unwrap().parse().unwrap();
        let lane: usize = fields.next().unwrap().parse().unwrap();
        let answer = from_hex(fields.next().unwrap());
        assert!(fields.next().is_none());
        let message = input(length, lane);
        let mut outputs = [[0; 32]; 4];
        sha2564([&message; 4], &mut outputs).unwrap();
        assert_eq!(outputs, [answer; 4], "Python length {length}, lane {lane}");
    }
    for (domain, rest) in [
        (b"ic-hashtree-empty".as_slice(), Vec::new()),
        (b"ic-hashtree-fork".as_slice(), input(64, 3)),
        (
            b"ic-hashtree-labeled".as_slice(),
            [b"rechain".as_slice(), &input(32, 2)].concat(),
        ),
        (b"ic-hashtree-leaf".as_slice(), input(32, 1)),
    ] {
        let mut message = vec![domain.len() as u8];
        message.extend_from_slice(domain);
        message.extend_from_slice(&rest);
        check([&message; 4]);
    }
}

#[test]
fn lane_boolean_truth_tables_and_word_roundtrip() {
    for a in [0, u32::MAX, 0x55555555, 0x12345678] {
        for b in [0, u32::MAX, 0xaaaaaaaa, 0x87654321] {
            for c in [0, u32::MAX, 0x33333333, 0xdeadbeef] {
                let mut words = [Four::splat(0); 8];
                words[0] = Four::splat(a).choose(Four::splat(b), Four::splat(c));
                words[1] = Four::splat(a).majority(Four::splat(b), Four::splat(c));
                let mut actual = [[0; 8]; 4];
                lanes::unpack(&words, &mut actual);
                for lane in actual {
                    assert_eq!(lane[0], (a & b) | (!a & c));
                    assert_eq!(lane[1], (a & b) | (a & c) | (b & c));
                }
            }
        }
    }
}

#[test]
fn certification_domain_fragments_and_all_rechain_labels() {
    let labels: [&[u8]; 7] = [
        b"rechain",
        b"chains",
        &[1],
        b"state",
        b"last_block_index",
        b"last_block_hash",
        b"http_expr",
    ];
    for label in labels {
        let domain = b"ic-hashtree-labeled".as_slice();
        let children = core::array::from_fn::<_, 4, _>(|lane| input(32, lane));
        let mut messages = core::array::from_fn::<_, 4, _>(|_| vec![domain.len() as u8]);
        for lane in 0..4 {
            messages[lane].extend_from_slice(domain);
            messages[lane].extend_from_slice(label);
            messages[lane].extend_from_slice(&children[lane]);
        }
        let answer = expected(messages.each_ref().map(Vec::as_slice));
        let mut context = Sha256x4::new();
        context.update([&[domain.len() as u8]; 4]).unwrap();
        context.update([domain; 4]).unwrap();
        context.update([label; 4]).unwrap();
        context
            .update(children.each_ref().map(Vec::as_slice))
            .unwrap();
        let mut outputs = [[0; 32]; 4];
        context.finalize(&mut outputs);
        assert_eq!(outputs, answer);
        check(messages.each_ref().map(Vec::as_slice));
    }
}

#[test]
fn drop_erases_every_explicit_owned_buffer_before_lifetime_ends() {
    inspect_wipes(
        || {
            drop(Packed([Four::splat(0xdeadbeef); 8]));
            drop(Parallel([Four::splat(0x12345678); 16]));
            drop(Shared([0x87654321; 16]));
            drop(Tails([[0xa5; 64]; 4]));
            drop(ScalarStates([[0xfedcba98; 8]; 4]));
            let mut context = Sha256x4::new();
            context.words.fill(Four::splat(0x5aa55aa5));
            context.tails.fill([0xa5; 64]);
            context.lengths.fill(37);
            drop(context);
        },
        &[
            WipeKind::Packed,
            WipeKind::Parallel,
            WipeKind::Shared,
            WipeKind::Tails,
            WipeKind::Scalar,
            WipeKind::Stream,
        ],
    );
}

#[test]
fn real_hash_compression_and_ragged_paths_drop_their_owned_backings() {
    for length in [32, 64, 81, 59] {
        let messages = core::array::from_fn::<_, 4, _>(|lane| input(length, lane));
        let refs = messages.each_ref().map(Vec::as_slice);
        let mut required = vec![WipeKind::Packed, WipeKind::Parallel];
        if length % 64 == 0 || length % 64 >= 56 {
            required.push(WipeKind::Shared);
        }
        if length % 64 != 0 && length != 32 {
            required.push(WipeKind::Tails);
        }
        inspect_wipes(|| check(refs), &required);
    }
    let block = [0xa5; 128];
    inspect_wipes(
        || {
            let mut states = [INITIAL256; 4];
            compress256_4_blocks(&mut states, [&block; 4]).unwrap();
            let mut answer = INITIAL256;
            for block in block.chunks_exact(64) {
                crate::baseline::compress256(&mut answer, block.try_into().unwrap());
            }
            assert_eq!(
                states, [answer; 4],
                "caller-owned states retain their requested outputs"
            );
        },
        &[WipeKind::Packed, WipeKind::Parallel],
    );
    inspect_wipes(
        || {
            let mut context = Sha256x4::new();
            context.update([b"x"; 4]).unwrap();
            context.update([&block[..63], &[], &[], &[]]).unwrap();
            context.update([&[], &block, &block[..65], &block]).unwrap();
            let mut outputs = [[0; 32]; 4];
            context.finalize(&mut outputs);
            let messages = [
                [b"x".as_slice(), &block[..63]].concat(),
                [b"x".as_slice(), &block].concat(),
                [b"x".as_slice(), &block[..65]].concat(),
                [b"x".as_slice(), &block].concat(),
            ];
            assert_eq!(outputs, expected(messages.each_ref().map(Vec::as_slice)));
        },
        &[
            WipeKind::Packed,
            WipeKind::Parallel,
            WipeKind::Scalar,
            WipeKind::Stream,
        ],
    );
}
