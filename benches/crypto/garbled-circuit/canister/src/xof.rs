//! Bounded, untimed actual-Wasm bytewise XOF qualification.
use crate::api::{XofCase, XofProbe, XofRecord};

pub const MAX_CASES: usize = 64;
pub const MAX_OUTPUT: usize = 24 * 1024;
pub const MESSAGE_LENGTHS: &[u16] = &[0, 1, 63, 64, 65, 73, 1023, 1024, 1025];
pub const OUTPUT_LENGTHS: &[u16] = &[
    0, 1, 63, 64, 65, 255, 256, 257, 272, 511, 512, 513, 1024, 4097,
];
pub const CHUNKS: &[u16] = &[0, 1, 16, 63, 64, 65, 257];

pub fn probe(cases: &[XofCase], seed: u64) -> XofProbe {
    let mut result = XofProbe {
        ok: false,
        error: String::new(),
        records: Vec::new(),
    };
    let total = cases.iter().try_fold(0usize, |sum, case| {
        sum.checked_add(case.output_len as usize)
    });
    // Check the complete request before hashing, allocating message/output
    // buffers or decoding any expensive operation. No arbitrary positions wrap.
    if cases.is_empty()
        || cases.len() > MAX_CASES
        || total.is_none_or(|n| n > MAX_OUTPUT)
        || cases.iter().any(|case| {
            case.mode > 2
                || !MESSAGE_LENGTHS.contains(&case.message_len)
                || !OUTPUT_LENGTHS.contains(&case.output_len)
                || case.output_offset > 31
                || !CHUNKS.contains(&case.chunk)
                || case.position.checked_add(case.output_len as u64).is_none()
        })
    {
        result.error = "XOF probe exceeds count/size/geometry bounds".into();
        return result;
    }
    let key = std::array::from_fn(|i| {
        (seed.rotate_left((i % 8 * 8) as u32) as u8).wrapping_add(i as u8 * 7)
    });
    for case in cases {
        let message = (0..case.message_len as usize)
            .map(|i| {
                (i as u8).wrapping_mul(29).wrapping_add(seed as u8)
                    ^ case.mode
                    ^ (case.message_len as u8)
            })
            .collect::<Vec<_>>();
        let mut hasher = match case.mode {
            0 => blake3::Hasher::new(),
            1 => blake3::Hasher::new_keyed(&key),
            _ => blake3::Hasher::new_derive_key("gc-bench/xof-bytewise/v1"),
        };
        hasher.update(&message);
        let mut reader = hasher.finalize_xof();
        reader.set_position(case.position);
        let start = case.output_offset as usize;
        let end = start + case.output_len as usize;
        let mut buffer = vec![0xa5; end + 32];
        if case.chunk == 0 {
            reader.fill(&mut buffer[start..end]);
        } else {
            for chunk in buffer[start..end].chunks_mut(case.chunk as usize) {
                reader.fill(chunk);
            }
        }
        let canaries_ok = buffer[..start]
            .iter()
            .chain(&buffer[end..])
            .all(|&byte| byte == 0xa5);
        result.records.push(XofRecord {
            output: buffer[start..end].to_vec().into(),
            canaries_ok,
            end_position: reader.position(),
        });
    }
    result.ok = true;
    result
}

/// Sixty-four representatives, partitioned by the host under the reply cap.
pub fn reference_cases() -> Vec<XofCase> {
    (0..64usize)
        .map(|i| {
            let mode = if i < 42 {
                (i / 14) as u8
            } else {
                (i % 3) as u8
            };
            let output_len = if i < 42 {
                OUTPUT_LENGTHS[i % 14]
            } else {
                OUTPUT_LENGTHS[6 + (i - 42) % 8]
            };
            let position = match i % 5 {
                0 => 0,
                1 => 1,
                2 => 63,
                3 => (u32::MAX as u64 - 2) * 64,
                _ => u64::MAX - output_len as u64,
            };
            XofCase {
                mode,
                message_len: MESSAGE_LENGTHS[i % MESSAGE_LENGTHS.len()],
                output_len,
                position,
                output_offset: (i * 7 % 32) as u8,
                chunk: CHUNKS[i % CHUNKS.len()],
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn reject_invalid_cohort_before_work() {
        let cases = super::reference_cases();
        assert!(!super::probe(&cases, 1).ok);
        let mut case = super::reference_cases().remove(0);
        case.output_len = 1;
        case.position = u64::MAX;
        assert!(!super::probe(&[case], 1).ok);
    }
}
