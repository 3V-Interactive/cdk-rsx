//! Explicit independent-secret batch fixture, separate from stream-loop costs.
use crate::{
    api,
    fixture::{byte_checksum, fixture_bytes},
    game_prg::PROFILES,
};
use cdk_rsx_crypto_garbled_circuit::{PrgSession, Purpose};
use cdk_rsx_crypto_prg::{Profile, Session};
use std::hint::black_box;

pub fn profile(case_id: &str) -> Option<Profile> {
    PROFILES
        .into_iter()
        .find(|profile| case_id == format!("{}.batch-secret32", profile.id()))
}

fn session(seed: u64, profile: Profile) -> Session {
    // Exactly the existing stream-loop fixture's public seed/session frame.
    Session::new(
        fixture_bytes(seed ^ 0x47414d455f505247, 0),
        &fixture_bytes(seed ^ 0x47435f42454e4348, 0),
        profile,
    )
}

pub struct Work {
    session: Session,
    output: Vec<[u8; 32]>,
    expected: Vec<[u8; 32]>,
}
impl Work {
    pub fn new(case_id: &str, batch: u16, seed: u64) -> Option<Self> {
        let profile = profile(case_id)?;
        let session = session(seed, profile);
        let mut expected = vec![[0; 32]; batch as usize];
        // The prepared expectation uses separate ordinary counter-zero streams,
        // never the batch API that the timed kernel is supposed to qualify.
        for (query, secret) in expected.iter_mut().enumerate() {
            session.stream(query as u64, 0).fill(secret).unwrap();
        }
        Some(Self {
            session,
            output: vec![[0; 32]; batch as usize],
            expected,
        })
    }

    #[inline(never)]
    pub fn kernel(&mut self) {
        black_box(&self.session)
            .fill_secrets(black_box(0), black_box(0), black_box(&mut self.output))
            .expect("bounded consecutive independent secrets");
        black_box(&self.output);
    }

    pub fn check(&self, checksums: &mut [u64]) -> bool {
        for (secret, checksum) in self.output.iter().zip(checksums) {
            *checksum = byte_checksum(secret);
        }
        self.output == self.expected
    }
}

pub fn probe(cases: &[api::SecretBatchCase], seed: u64) -> api::SecretBatchProbe {
    let mut result = api::SecretBatchProbe {
        ok: false,
        error: String::new(),
        records: Vec::new(),
    };
    let total = cases.iter().try_fold(0usize, |sum, case| {
        sum.checked_add(case.count as usize * 32)
    });
    if cases.is_empty()
        || cases.len() > 64
        || total.is_none_or(|n| n > 24 * 1024)
        || cases.iter().any(|case| {
            case.profile > 3
                || (case.profile == 3 && case.purpose > 2)
                || case.count > 128
                || case.output_offset > 31
        })
    {
        result.error = "secret batch probe exceeds count/geometry bounds".into();
        return result;
    }
    for case in cases {
        let start = case.output_offset as usize;
        let end = start + case.count as usize * 32;
        let mut output = vec![0xa5; end + 32];
        let (secrets, tail) = output[start..end].as_chunks_mut::<32>();
        debug_assert!(tail.is_empty());
        let accepted = if case.profile == 3 {
            // Frozen GC profile: exactly the existing prg-secret32 frame,
            // distinct from the standalone profiles' GAME_PRG seed domain.
            let session = PrgSession::new(
                fixture_bytes(seed ^ 0x53454544, 0),
                &fixture_bytes(seed ^ 0x47435f42454e4348, 0),
            );
            let purpose =
                [Purpose::Garbling, Purpose::BaseOt, Purpose::OtExtension][case.purpose as usize];
            session
                .fill_secrets(case.first_query, purpose, secrets)
                .is_ok()
        } else {
            session(seed, PROFILES[case.profile as usize])
                .fill_secrets(case.first_query, case.purpose, secrets)
                .is_ok()
        };
        result.records.push(api::SecretBatchRecord {
            canaries_ok: output[..start]
                .iter()
                .chain(&output[end..])
                .all(|&b| b == 0xa5),
            accepted,
            output: output[start..end].to_vec().into(),
        });
    }
    result.ok = true;
    result
}

pub fn reference_cases() -> Vec<api::SecretBatchCase> {
    let mut cases = Vec::new();
    for profile in 0..3u8 {
        for (index, (first_query, count)) in [
            (u64::MAX, 0),
            (0, 1),
            (u64::MAX, 1),
            (u32::MAX as u64, 2),
            (u64::MAX - 2, 3),
            (u32::MAX as u64 - 1, 4),
            (u64::MAX - 4, 5),
            (255, 7),
            (256, 8),
            (u64::MAX - 8, 9),
            (0, 15),
            (1 << 63, 16),
            (u64::MAX - 16, 17),
            ((1 << 32) - 64, 128),
            (u64::MAX, 2),
            (u64::MAX - 1, 3),
            (u64::MAX - 3, 5),
        ]
        .into_iter()
        .enumerate()
        {
            cases.push(api::SecretBatchCase {
                profile,
                first_query,
                purpose: [0, 1, 127, 128, 255][index % 5],
                count,
                output_offset: ((index * 7 + profile as usize) % 32) as u8,
            });
        }
    }
    // Append profile 3 only. The original 51 records, including standalone
    // purposes up to 255, remain byte-for-byte unchanged and in the same order.
    for (index, (first_query, count)) in [
        (u64::MAX, 0),
        (0, 1),
        (u64::MAX, 1),
        (u32::MAX as u64, 2),
        (u64::MAX - 2, 3),
        (u32::MAX as u64 - 1, 4),
        (u64::MAX - 4, 5),
        (255, 7),
        (256, 8),
        (u64::MAX - 8, 9),
        (0, 15),
        (1 << 63, 16),
        (u64::MAX - 16, 17),
        ((1 << 32) - 64, 128),
        (u64::MAX, 2),
        (u64::MAX - 1, 3),
        (u64::MAX - 3, 5),
    ]
    .into_iter()
    .enumerate()
    {
        cases.push(api::SecretBatchCase {
            profile: 3,
            first_query,
            purpose: (index % 3) as u8,
            count,
            output_offset: ((index * 7 + 3) % 32) as u8,
        });
    }
    cases
}

#[cfg(not(target_family = "wasm"))]
pub fn oracle_checksums(case_id: &str, batch: u16, seed: u64) -> Option<Vec<u64>> {
    let profile = profile(case_id)?;
    crate::game_prg::oracle_checksums(&format!("{}.secret32", profile.id()), batch, 0, seed)
}
