use super::*;
use core::mem::ManuallyDrop;
use std::collections::BTreeSet;
use std::vec::Vec;

const PROFILES: [Profile; 3] = [
    Profile::GameChaCha8V1,
    Profile::GameChaCha12V1,
    Profile::ChaCha20ControlV1,
];

fn unhex(s: &str) -> Vec<u8> {
    assert_eq!(s.len() % 2, 0);
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
        .collect()
}

// Test-only scalar interpreter of the RFC quarter-round schedule. It does not
// call RustCrypto's round, block or buffering implementation. Frozen Botan
// vectors below independently anchor all three round counts.
fn reference_block(rounds: u8, key: &[u8; 32], nonce: &[u8; 12], counter: u32) -> [u8; 64] {
    fn quarter(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
        s[a] = s[a].wrapping_add(s[b]);
        s[d] = (s[d] ^ s[a]).rotate_left(16);
        s[c] = s[c].wrapping_add(s[d]);
        s[b] = (s[b] ^ s[c]).rotate_left(12);
        s[a] = s[a].wrapping_add(s[b]);
        s[d] = (s[d] ^ s[a]).rotate_left(8);
        s[c] = s[c].wrapping_add(s[d]);
        s[b] = (s[b] ^ s[c]).rotate_left(7);
    }
    let mut initial = [0; 16];
    for (i, bytes) in b"expand 32-byte k".chunks_exact(4).enumerate() {
        initial[i] = u32::from_le_bytes(bytes.try_into().unwrap());
    }
    for (i, bytes) in key.chunks_exact(4).enumerate() {
        initial[4 + i] = u32::from_le_bytes(bytes.try_into().unwrap());
    }
    initial[12] = counter;
    for (i, bytes) in nonce.chunks_exact(4).enumerate() {
        initial[13 + i] = u32::from_le_bytes(bytes.try_into().unwrap());
    }
    let mut state = initial;
    for _ in 0..rounds / 2 {
        for (a, b, c, d) in [(0, 4, 8, 12), (1, 5, 9, 13), (2, 6, 10, 14), (3, 7, 11, 15)] {
            quarter(&mut state, a, b, c, d);
        }
        for (a, b, c, d) in [(0, 5, 10, 15), (1, 6, 11, 12), (2, 7, 8, 13), (3, 4, 9, 14)] {
            quarter(&mut state, a, b, c, d);
        }
    }
    let mut out = [0; 64];
    for i in 0..16 {
        out[i * 4..i * 4 + 4].copy_from_slice(&state[i].wrapping_add(initial[i]).to_le_bytes());
    }
    out
}

fn reference_bytes(
    profile: Profile,
    key: &[u8; 32],
    nonce: &[u8; 12],
    mut position: u64,
    out: &mut [u8],
) {
    assert!(position + out.len() as u64 <= MAX_BYTES);
    let mut written = 0;
    while written < out.len() {
        let block = reference_block(profile.rounds(), key, nonce, (position / 64) as u32);
        let offset = (position % 64) as usize;
        let take = core::cmp::min(64 - offset, out.len() - written);
        out[written..written + take].copy_from_slice(&block[offset..offset + take]);
        written += take;
        position += take as u64;
    }
}

fn stream_for_key_at(profile: Profile, key: &[u8; 32], nonce: [u8; 12], position: u64) -> Stream {
    let offset = (position % 64) as usize;
    let mut stream = Stream {
        inner: Backend::new(profile, key, nonce, (position / 64) as u32),
        position: position - offset as u64,
    };
    let mut skipped = Zeroizing::new([0; 64]);
    stream.fill(&mut skipped[..offset]).unwrap();
    stream
}

#[test]
fn frozen_botan_known_answers_cover_all_round_counts() {
    let mut counts = [0; 3];
    for line in include_str!("../fixtures/ietf-vectors.tsv").lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 7);
        let (profile, index) = match fields[1] {
            "8" => (Profile::GameChaCha8V1, 0),
            "12" => (Profile::GameChaCha12V1, 1),
            "20" => (Profile::ChaCha20ControlV1, 2),
            other => panic!("unknown fixture rounds {other}"),
        };
        let key: [u8; 32] = unhex(fields[2]).try_into().unwrap();
        let nonce: [u8; 12] = unhex(fields[4]).try_into().unwrap();
        let position = fields[5].parse::<u64>().unwrap();
        let expected = unhex(fields[6]);
        let mut actual = std::vec![0x5a; expected.len()];
        let mut independent = std::vec![0; expected.len()];
        stream_for_key_at(profile, &key, nonce, position)
            .fill(&mut actual)
            .unwrap();
        reference_bytes(profile, &key, &nonce, position, &mut independent);
        assert_eq!(actual, expected, "{}", fields[0]);
        assert_eq!(independent, expected, "{}", fields[0]);
        counts[index] += 1;
    }
    assert!(counts.iter().all(|&count| count > 0));
}

#[test]
fn standard_session_key_derivation_and_profile_domains() {
    for seed in [[0; 32], [0xff; 32], core::array::from_fn(|i| i as u8)] {
        for session_id in [[0; 32], [0x93; 32]] {
            let mut material = [0; 64];
            material[..32].copy_from_slice(&seed);
            material[32..].copy_from_slice(&session_id);
            let mut keys = BTreeSet::new();
            let mut ids = BTreeSet::new();
            let mut contexts = BTreeSet::new();
            for profile in PROFILES {
                let session = Session::new(seed, &session_id, profile);
                assert_eq!(
                    session.key,
                    blake3::derive_key(profile.key_context(), &material)
                );
                assert_eq!(session.profile(), profile);
                assert!(keys.insert(session.key));
                assert!(ids.insert(profile.id()));
                assert!(contexts.insert(profile.key_context()));
            }
        }
    }
}

#[test]
fn key_nonce_and_counter_layout_match_independent_reference() {
    for profile in PROFILES {
        for seed in [[0; 32], [0xff; 32], [0x35; 32]] {
            let session = Session::new(seed, &[0x79; 32], profile);
            for query in [0, 1, 255, 256, u64::from(u32::MAX), 1 << 63, u64::MAX] {
                for purpose in [0, 1, 2, 127, 128, 255] {
                    let mut nonce = [0; 12];
                    for (i, byte) in nonce[..8].iter_mut().enumerate() {
                        *byte = (query >> (8 * i)) as u8;
                    }
                    nonce[8] = purpose;
                    let mut expected = [0; 1089];
                    let mut actual = [0xa5; 1089];
                    reference_bytes(profile, &session.key, &nonce, 0, &mut expected);
                    session.stream(query, purpose).fill(&mut actual).unwrap();
                    assert_eq!(
                        actual, expected,
                        "{profile:?} query={query} purpose={purpose}"
                    );
                }
            }
        }
    }
}

#[test]
fn every_purpose_byte_and_query_has_a_separate_stream() {
    let mut results = BTreeSet::new();
    for profile in PROFILES {
        let session = Session::new([0x35; 32], &[0x79; 32], profile);
        for query in [0, 1, 255, 256, u64::MAX] {
            for purpose in 0..=255u8 {
                let mut output = [0; 32];
                session.stream(query, purpose).fill(&mut output).unwrap();
                assert!(results.insert(output));
            }
        }
    }
    let base = Session::new([0x35; 32], &[0x79; 32], Profile::GameChaCha8V1);
    let changed_seed = Session::new([0x36; 32], &[0x79; 32], Profile::GameChaCha8V1);
    let changed_session = Session::new([0x35; 32], &[0x78; 32], Profile::GameChaCha8V1);
    let mut original = [0; 32];
    base.stream(0, 0).fill(&mut original).unwrap();
    for session in [&changed_seed, &changed_session] {
        let mut output = [0; 32];
        session.stream(0, 0).fill(&mut output).unwrap();
        assert_ne!(output, original);
    }
}

#[test]
fn fills_overwrite_old_bytes_and_preserve_chunking_and_continuation() {
    for profile in PROFILES {
        let session = Session::new([0x35; 32], &[0x79; 32], profile);
        let mut expected = [0xa5; 4097];
        session.stream(u64::MAX, 255).fill(&mut expected).unwrap();
        for chunk in [
            1, 3, 7, 16, 31, 32, 63, 64, 65, 127, 128, 129, 255, 256, 257, 1023, 1024, 1025,
        ] {
            let mut output = [0x5a; 4097];
            let mut stream = session.stream(u64::MAX, 255);
            stream.fill(&mut []).unwrap();
            for part in output.chunks_mut(chunk) {
                stream.fill(part).unwrap();
                let position = stream.position();
                stream.fill(&mut []).unwrap();
                assert_eq!(stream.position(), position);
            }
            assert_eq!(stream.position(), 4097);
            assert_eq!(output, expected);
        }
        for length in [
            0, 1, 16, 31, 32, 63, 64, 65, 255, 256, 257, 1023, 1024, 1025, 4096, 4097,
        ] {
            let mut output = [0xff; 4097];
            let mut stream = session.stream(u64::MAX, 255);
            stream.fill(&mut output[..length]).unwrap();
            assert_eq!(stream.position(), length as u64);
            stream.fill(&mut output[length..]).unwrap();
            assert_eq!(output, expected);
        }
    }
}

#[test]
fn independent_stream_owners_survive_session_drop_and_interleaved_reads() {
    for profile in PROFILES {
        let (mut first, mut second, expected_key) = {
            let session = Session::new([0x35; 32], &[0x79; 32], profile);
            (session.stream(7, 2), session.stream(7, 2), session.key)
        };
        let mut expected = [0; 129];
        reference_bytes(profile, &expected_key, &query_nonce(7, 2), 0, &mut expected);
        let mut a = [0x5a; 129];
        let mut b = [0xa5; 129];
        first.fill(&mut a[..31]).unwrap();
        second.fill(&mut b[..65]).unwrap();
        first.fill(&mut a[31..]).unwrap();
        second.fill(&mut b[65..]).unwrap();
        assert_eq!(a, expected);
        assert_eq!(b, expected);
    }
}

#[test]
fn allocation_free_length_preflight_covers_u64_and_ietf_limits() {
    assert_eq!(MAX_BYTES, 274_877_906_944);
    assert_eq!(checked_end(0, MAX_BYTES), Ok(MAX_BYTES));
    assert_eq!(checked_end(MAX_BYTES - 1, 1), Ok(MAX_BYTES));
    assert_eq!(checked_end(MAX_BYTES, 0), Ok(MAX_BYTES));
    for (position, length) in [
        (0, MAX_BYTES + 1),
        (MAX_BYTES, 1),
        (MAX_BYTES - 1, 2),
        (u64::MAX, 1),
        (1, u64::MAX),
    ] {
        assert_eq!(checked_end(position, length), Err(Error::Exhausted));
    }
}

#[test]
fn last_block_and_partial_tail_reject_before_any_write_or_advance() {
    for profile in PROFILES {
        let session = Session::new([0x35; 32], &[0x79; 32], profile);
        let mut expected = [0; 64];
        reference_bytes(
            profile,
            &session.key,
            &query_nonce(u64::MAX, 255),
            MAX_BYTES - 64,
            &mut expected,
        );
        let mut stream = session.stream_at(u64::MAX, 255, MAX_BYTES - 64).unwrap();
        let mut too_long = [0xa5; 65];
        assert_eq!(stream.fill(&mut too_long), Err(Error::Exhausted));
        assert_eq!(too_long, [0xa5; 65]);
        assert_eq!(stream.position(), MAX_BYTES - 64);
        let mut actual = [0x5a; 64];
        stream.fill(&mut actual[..1]).unwrap();
        stream.fill(&mut actual[1..]).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(stream.position(), MAX_BYTES);
        let mut untouched = [0x93];
        assert_eq!(stream.fill(&mut untouched), Err(Error::Exhausted));
        assert_eq!(untouched, [0x93]);
        stream.fill(&mut []).unwrap();
        assert_eq!(stream.position(), MAX_BYTES);

        let mut tail = session.stream_at(u64::MAX, 255, MAX_BYTES - 1).unwrap();
        let mut two = [0x79; 2];
        assert_eq!(tail.fill(&mut two), Err(Error::Exhausted));
        assert_eq!(two, [0x79; 2]);
        assert_eq!(tail.position(), MAX_BYTES - 1);
        tail.fill(&mut two[..1]).unwrap();
        assert_eq!(two, [expected[63], 0x79]);
        assert_eq!(tail.position(), MAX_BYTES);
        assert_eq!(tail.fill(&mut two[..1]), Err(Error::Exhausted));
        assert_eq!(two, [expected[63], 0x79]);
    }
}

#[test]
fn random_access_matches_reference_at_counter_boundaries() {
    for profile in PROFILES {
        let session = Session::new([0x35; 32], &[0x79; 32], profile);
        for position in [
            0,
            1,
            31,
            32,
            63,
            64,
            65,
            1023,
            1024,
            (1 << 32) - 1,
            1 << 32,
            MAX_BYTES - 257,
        ] {
            let mut expected = [0; 257];
            reference_bytes(
                profile,
                &session.key,
                &query_nonce(0x1234_5678_9abc_def0, 0x80),
                position,
                &mut expected,
            );
            let mut actual = [0xa5; 257];
            let mut stream = session
                .stream_at(0x1234_5678_9abc_def0, 0x80, position)
                .unwrap();
            stream.fill(&mut actual).unwrap();
            assert_eq!(actual, expected, "{profile:?} position={position}");
        }
        let mut exhausted = session.stream_at(0, 0, MAX_BYTES).unwrap();
        exhausted.fill(&mut []).unwrap();
        assert_eq!(exhausted.position(), MAX_BYTES);
        let mut output = [0x35; 1];
        assert_eq!(exhausted.fill(&mut output), Err(Error::Exhausted));
        assert_eq!(output, [0x35]);
        for invalid in [MAX_BYTES + 1, u64::MAX] {
            assert!(matches!(
                session.stream_at(0, 0, invalid),
                Err(Error::Exhausted)
            ));
        }
    }
}

#[test]
fn actual_session_drop_wipes_its_initialized_key_storage() {
    for profile in PROFILES {
        let mut session = ManuallyDrop::new(Session::new([0x35; 32], &[0x79; 32], profile));
        assert!(session.key.iter().any(|&byte| byte != 0));
        let key_ptr = session.key.as_ptr();
        // SAFETY: ManuallyDrop keeps the allocation in place, and Session::drop
        // does not deallocate anything. Read only the 32 initialized u8 key
        // bytes through their original raw pointer, never padding or a dropped
        // typed Session reference. The owner is not used or dropped again.
        unsafe {
            ManuallyDrop::drop(&mut session);
            for i in 0..32 {
                assert_eq!(core::ptr::read_volatile(key_ptr.add(i)), 0);
            }
        }
    }
}

#[test]
fn every_secret_owner_requires_drop_wiping() {
    fn requires_drop_wipe<T: ZeroizeOnDrop>() {}
    requires_drop_wipe::<Session>();
    requires_drop_wipe::<Stream>();
    requires_drop_wipe::<ChaCha8>();
    requires_drop_wipe::<ChaCha12>();
    requires_drop_wipe::<ChaCha20>();
}

#[test]
fn bulk_secrets_match_independent_counter_zero_streams() {
    for profile in PROFILES {
        let session = Session::new([0x35; 32], &[0x79; 32], profile);
        for purpose in [0, 1, 127, 255] {
            for first in [
                0,
                1,
                255,
                256,
                u32::MAX as u64 - 1,
                u32::MAX as u64,
                1u64 << 32,
                u64::MAX - 16,
            ] {
                for count in [0, 1, 2, 3, 4, 5, 7, 8, 15, 16, 17] {
                    let mut actual = std::vec![[0xa5; 32]; count];
                    session.fill_secrets(first, purpose, &mut actual).unwrap();
                    for (index, secret) in actual.iter().enumerate() {
                        let query = first + index as u64;
                        let expected = reference_block(
                            profile.rounds(),
                            &session.key,
                            &query_nonce(query, purpose),
                            0,
                        );
                        assert_eq!(
                            secret.as_slice(),
                            &expected[..32],
                            "{profile:?} first={first} count={count} index={index}"
                        );
                        let mut separate = [0x5a; 32];
                        session.stream(query, purpose).fill(&mut separate).unwrap();
                        assert_eq!(secret, &separate);
                    }
                }
            }
        }
    }
}

#[test]
fn bulk_secret_range_rejects_before_any_output_write() {
    for profile in PROFILES {
        let session = Session::new([0x35; 32], &[0x79; 32], profile);
        session.fill_secrets(u64::MAX, 255, &mut []).unwrap();
        for (first, count) in [(u64::MAX, 2), (u64::MAX - 1, 3), (u64::MAX - 3, 5)] {
            let mut output = std::vec![[0x93; 32]; count];
            assert_eq!(
                session.fill_secrets(first, 255, &mut output),
                Err(Error::Exhausted)
            );
            assert!(output.iter().all(|secret| *secret == [0x93; 32]));
        }
        for count in [1, 2, 3, 4, 5, 7, 8, 9] {
            let first = u64::MAX - (count as u64 - 1);
            let mut output = std::vec![[0x79; 32]; count];
            session.fill_secrets(first, 255, &mut output).unwrap();
            for (index, secret) in output.iter().enumerate() {
                let expected = reference_block(
                    profile.rounds(),
                    &session.key,
                    &query_nonce(first + index as u64, 255),
                    0,
                );
                assert_eq!(secret.as_slice(), &expected[..32]);
            }
        }
    }
}

#[test]
fn allocation_free_bulk_query_preflight_covers_u64_boundary() {
    for first in [0, 1, u64::MAX - 1, u64::MAX] {
        assert_eq!(checked_query_range(first, 0), Ok(()));
        assert_eq!(checked_query_range(first, 1), Ok(()));
    }
    assert_eq!(checked_query_range(0, u64::MAX), Ok(()));
    assert_eq!(checked_query_range(1, u64::MAX), Ok(()));
    for (first, count) in [(2, u64::MAX), (u64::MAX, 2), (u64::MAX - 1, 3)] {
        assert_eq!(checked_query_range(first, count), Err(Error::Exhausted));
    }
}
