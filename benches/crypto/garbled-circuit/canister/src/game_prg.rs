//! Separate application PRG profiles; never the frozen GC BLAKE3 contract.
use crate::{
    api,
    fixture::{byte_checksum, fixture_bytes},
};
use cdk_rsx_crypto_prg::{Profile, Session, Stream};
use std::hint::black_box;

pub const PROFILES: [Profile; 3] = [
    Profile::GameChaCha8V1,
    Profile::GameChaCha12V1,
    Profile::ChaCha20ControlV1,
];
pub fn profile(case_id: &str) -> Option<(Profile, bool)> {
    PROFILES.into_iter().find_map(|profile| {
        if case_id == format!("{}.secret32", profile.id()) {
            Some((profile, true))
        } else if case_id == format!("{}.fill", profile.id()) {
            Some((profile, false))
        } else {
            None
        }
    })
}
pub struct Work {
    session: Session,
    stream: Option<Stream>,
    secret32: bool,
    output: Vec<u8>,
    expected: Vec<u8>,
}
fn seed_and_session(seed: u64) -> ([u8; 32], [u8; 32]) {
    (
        fixture_bytes(seed ^ 0x47414d455f505247, 0),
        fixture_bytes(seed ^ 0x47435f42454e4348, 0),
    )
}
impl Work {
    pub fn new(
        case_id: &str,
        batch: u16,
        prg_bytes: u32,
        seed: u64,
    ) -> Result<Option<Self>, String> {
        let Some((profile, secret32)) = profile(case_id) else {
            return Ok(None);
        };
        if secret32 {
            if prg_bytes != 0 {
                return Err("secret32 requires prg_bytes=0".into());
            }
        } else if batch != 1 || !crate::fixture::PRG_SIZES.contains(&prg_bytes) {
            return Err("game PRG fill requires batch1 and declared size".into());
        }
        let (master, session_id) = seed_and_session(seed);
        let session = Session::new(master, &session_id, profile);
        let length = if secret32 {
            batch as usize * 32
        } else {
            prg_bytes as usize
        };
        let mut expected = vec![0; length];
        if secret32 {
            for (i, output) in expected.chunks_exact_mut(32).enumerate() {
                session
                    .stream(i as u64, 0)
                    .fill(output)
                    .map_err(|e| format!("{e:?}"))?
            }
        } else {
            session
                .stream(0, 0)
                .fill(&mut expected)
                .map_err(|e| format!("{e:?}"))?
        }
        let stream = if secret32 {
            None
        } else {
            Some(session.stream(0, 0))
        };
        Ok(Some(Self {
            session,
            stream,
            secret32,
            output: vec![0; length],
            expected,
        }))
    }
    #[inline(never)]
    pub fn kernel(&mut self) {
        if self.secret32 {
            for (i, output) in black_box(&mut self.output).chunks_exact_mut(32).enumerate() {
                let mut stream = black_box(&self.session).stream(black_box(i as u64), black_box(0));
                stream
                    .fill(black_box(output))
                    .expect("bounded game secret32");
            }
        } else {
            black_box(self.stream.as_mut().unwrap())
                .fill(black_box(&mut self.output))
                .expect("bounded game fill");
        }
        black_box(&self.output);
    }
    pub fn check(&self, checksums: &mut [u64]) -> bool {
        if self.secret32 {
            for (output, checksum) in self.output.chunks_exact(32).zip(checksums) {
                *checksum = byte_checksum(output)
            }
        } else {
            checksums[0] = byte_checksum(&self.output)
        }
        self.output == self.expected
    }
}

pub fn probe(cases: &[api::GamePrgCase], seed: u64) -> api::GamePrgProbe {
    let mut result = api::GamePrgProbe {
        ok: false,
        error: String::new(),
        records: Vec::new(),
    };
    let total = cases.iter().try_fold(0usize, |sum, case| {
        sum.checked_add(case.output_len as usize)
    });
    if cases.is_empty()
        || cases.len() > 64
        || total.is_none_or(|n| n > 24 * 1024)
        || cases.iter().any(|case| {
            case.profile > 2
                || case.output_len > 4097
                || case.output_offset > 31
                || case.chunk > 4097
                || case.position > cdk_rsx_crypto_prg::MAX_BYTES
        })
    {
        result.error = "game PRG probe exceeds count/geometry bounds".into();
        return result;
    }
    let (master, session_id) = seed_and_session(seed);
    for case in cases {
        let session = Session::new(master, &session_id, PROFILES[case.profile as usize]);
        let mut stream = session
            .stream_at(case.query, case.purpose, case.position)
            .expect("admitted position");
        let start = case.output_offset as usize;
        let end = start + case.output_len as usize;
        // Nonzero destination proves fill overwrites rather than XORs it.
        let mut output = vec![0xa5; end + 32];
        let accepted = if case.chunk == 0
            || case.output_len == 0
            || case.position + case.output_len as u64 > cdk_rsx_crypto_prg::MAX_BYTES
        {
            stream.fill(&mut output[start..end]).is_ok()
        } else {
            output[start..end]
                .chunks_mut(case.chunk as usize)
                .all(|chunk| stream.fill(chunk).is_ok())
        };
        result.records.push(api::GamePrgRecord {
            canaries_ok: output[..start]
                .iter()
                .chain(&output[end..])
                .all(|&b| b == 0xa5),
            end_position: stream.position(),
            accepted,
            output: output[start..end].to_vec().into(),
        });
    }
    result.ok = true;
    result
}
pub fn reference_cases() -> Vec<api::GamePrgCase> {
    let mut cases = (0..32usize)
        .map(|i| api::GamePrgCase {
            profile: (i % 3) as u8,
            query: if i % 4 == 0 {
                u64::MAX - i as u64
            } else {
                i as u64
            },
            purpose: [0, 1, 2, 255][i % 4],
            position: [0, 1, 63, 64, 65, 257][i % 6],
            output_len: [0, 1, 16, 63, 64, 65, 257, 4097][i % 8],
            output_offset: i as u8,
            chunk: [0, 1, 16, 63, 64, 65, 257][i % 7],
        })
        .collect::<Vec<_>>();
    for profile in 0..3 {
        for (position, output_len) in [
            (cdk_rsx_crypto_prg::MAX_BYTES - 257, 257),
            (cdk_rsx_crypto_prg::MAX_BYTES - 256, 256),
            (cdk_rsx_crypto_prg::MAX_BYTES - 64, 64),
            (cdk_rsx_crypto_prg::MAX_BYTES - 1, 1),
            (cdk_rsx_crypto_prg::MAX_BYTES, 0),
            (cdk_rsx_crypto_prg::MAX_BYTES, 1),
        ] {
            cases.push(api::GamePrgCase {
                profile,
                query: u64::MAX,
                purpose: 255,
                position,
                output_len,
                output_offset: 31,
                chunk: if output_len >= 256 { 0 } else { 16 },
            });
        }
    }
    cases
}

#[cfg(not(target_family = "wasm"))]
pub fn oracle(
    profile: Profile,
    query: u64,
    purpose: u8,
    skip: u64,
    length: usize,
    seed: u64,
) -> Vec<u8> {
    use chacha20::cipher::{KeyIvInit, StreamCipherCore};
    let (master, session_id) = seed_and_session(seed);
    let mut material = [0; 64];
    material[..32].copy_from_slice(&master);
    material[32..].copy_from_slice(&session_id);
    let key = blake3::derive_key(profile.key_context(), &material);
    let mut nonce = [0; 12];
    nonce[..8].copy_from_slice(&query.to_le_bytes());
    nonce[8] = purpose;
    let mut output = Vec::with_capacity(length);
    macro_rules! fill {
        ($rounds:ty) => {{
            let mut core = chacha20::ChaChaCore::<$rounds, chacha20::variants::Ietf>::new(
                (&key).into(),
                (&nonce).into(),
            );
            core.set_block_pos((skip / 64) as u32);
            let mut offset = (skip % 64) as usize;
            while output.len() < length {
                let mut block = chacha20::cipher::Block::<
                    chacha20::ChaChaCore<$rounds, chacha20::variants::Ietf>,
                >::default();
                core.write_keystream_block(&mut block);
                let take = (length - output.len()).min(64 - offset);
                output.extend_from_slice(&block[offset..offset + take]);
                offset = 0;
            }
        }};
    }
    match profile {
        Profile::GameChaCha8V1 => fill!(chacha20::R8),
        Profile::GameChaCha12V1 => fill!(chacha20::R12),
        Profile::ChaCha20ControlV1 => fill!(chacha20::R20),
    }
    output
}
#[cfg(not(target_family = "wasm"))]
pub fn oracle_checksums(case_id: &str, batch: u16, prg_bytes: u32, seed: u64) -> Option<Vec<u64>> {
    let (profile, secret32) = profile(case_id)?;
    Some(if secret32 {
        (0..batch)
            .map(|i| byte_checksum(&oracle(profile, i as u64, 0, 0, 32, seed)))
            .collect()
    } else {
        vec![byte_checksum(&oracle(
            profile,
            0,
            0,
            0,
            prg_bytes as usize,
            seed,
        ))]
    })
}
