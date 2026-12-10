//! Dedicated transient measurements of the portable garbling function core.
pub mod aes32;
pub mod api;
mod driver;
pub mod fixture;
pub mod game_prg;
pub mod root;
pub mod secret_batch;
pub mod xof;

const SMALL: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 32768,
    allocation: 1048576,
    nodes: 16384,
    depth: 16,
};
const XOF_LIMITS: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 32768,
    allocation: 1048576,
    nodes: 131072,
    depth: 16,
};

#[cdk_rsx::update(request_limits=SMALL,response_limits=SMALL)]
fn setup(case_id: String, batch: u16, prg_bytes: u32, seed: u64) -> api::Setup {
    root::with(|app| app.bench().setup(&case_id, batch, prg_bytes, seed))
}

#[cdk_rsx::update(request_limits=SMALL,response_limits=SMALL)]
fn run(fixture_id: u64, control: bool) -> api::Report {
    let entered = fixture::instructions();
    root::with(|app| app.bench().run(fixture_id, control, entered))
}

#[cdk_rsx::update(request_limits=SMALL,response_limits=SMALL)]
fn clear() {
    root::with(|app| app.bench().clear());
}

#[cdk_rsx::update(request_limits=SMALL,response_limits=SMALL)]
fn noop() {}

#[cdk_rsx::query(request_limits=SMALL,response_limits=SMALL)]
fn footprint() -> api::Footprint {
    root::read(|app| app.bench().footprint())
}

/// Explicitly local label selection for gate-only interoperability, never OT.
#[cdk_rsx::update(request_limits=SMALL,response_limits=SMALL)]
fn probe_equality(cases: Vec<api::EqualityProbe>, seed: u64) -> api::ProbeResult {
    fixture::probe_equality(&cases, seed)
}

/// Bytewise qualification of all BLAKE3 modes, positions, tails and chunking.
#[cdk_rsx::update(request_limits=XOF_LIMITS,response_limits=XOF_LIMITS)]
fn probe_xof(cases: Vec<api::XofCase>, seed: u64) -> api::XofProbe {
    xof::probe(&cases, seed)
}

#[cdk_rsx::update(request_limits=XOF_LIMITS,response_limits=XOF_LIMITS)]
fn probe_game_prg(cases: Vec<api::GamePrgCase>, seed: u64) -> api::GamePrgProbe {
    game_prg::probe(&cases, seed)
}

#[cdk_rsx::update(request_limits=XOF_LIMITS,response_limits=XOF_LIMITS)]
fn probe_aes(cases: Vec<api::AesCase>) -> api::ByteProbe {
    aes32::probe(&cases)
}

/// Full-output batch qualification, including partial lanes and atomic query rejection.
#[cdk_rsx::update(request_limits=XOF_LIMITS,response_limits=XOF_LIMITS)]
fn probe_secret_batch(cases: Vec<api::SecretBatchCase>, seed: u64) -> api::SecretBatchProbe {
    secret_batch::probe(&cases, seed)
}

#[cfg(test)]
mod tests {
    #[test]
    fn wire_bounds_admit_secret_batch_requests_and_maximum_cohorts() {
        let cases = crate::secret_batch::reference_cases();
        assert_eq!(cases.len(), 68);
        assert_eq!(
            cases
                .iter()
                .map(|case| case.count as usize * 32)
                .sum::<usize>(),
            28928
        );
        // Match the host's count/24KiB split: the first 64 actual records
        // contain 24,512 bytes and the remaining four contain 4,416 bytes.
        let mut decoded_count = 0;
        for cohort in cases.chunks(64) {
            assert!(
                cohort
                    .iter()
                    .map(|case| case.count as usize * 32)
                    .sum::<usize>()
                    <= 24 * 1024
            );
            let bytes =
                cdk_rsx::wire::encode(&(cohort.to_vec(), u64::MAX), super::XOF_LIMITS).unwrap();
            let (decoded, _): (Vec<crate::api::SecretBatchCase>, u64) =
                cdk_rsx::wire::decode(&bytes, super::XOF_LIMITS).unwrap();
            assert_eq!(decoded.len(), cohort.len());
            decoded_count += decoded.len();
        }
        assert_eq!(decoded_count, 68);
        let response = crate::api::SecretBatchProbe {
            ok: true,
            error: String::new(),
            records: (0..64)
                .map(|_| crate::api::SecretBatchRecord {
                    output: vec![255; 384].into(),
                    canaries_ok: true,
                    accepted: false,
                })
                .collect(),
        };
        let bytes = cdk_rsx::wire::encode(&response, super::XOF_LIMITS).unwrap();
        let decoded: crate::api::SecretBatchProbe =
            cdk_rsx::wire::decode(&bytes, super::XOF_LIMITS).unwrap();
        assert_eq!(decoded.records.len(), 64);
        assert_eq!(
            decoded
                .records
                .iter()
                .map(|record| record.output.len())
                .sum::<usize>(),
            24 * 1024
        );
    }

    #[test]
    fn frozen_gc_batch_probe_rejects_invalid_purpose_before_output() {
        let mut cases = crate::secret_batch::reference_cases();
        assert!(cases[..51].iter().all(|case| case.profile <= 2));
        assert!(
            cases[51..]
                .iter()
                .all(|case| case.profile == 3 && case.purpose <= 2)
        );
        cases[51].purpose = 3;
        let rejected = crate::secret_batch::probe(&cases[51..52], 1);
        assert!(!rejected.ok);
        assert!(rejected.records.is_empty());
    }

    #[test]
    fn wire_bounds_admit_new_primitive_probes() {
        let request = (crate::game_prg::reference_cases(), u64::MAX);
        let bytes = cdk_rsx::wire::encode(&request, super::XOF_LIMITS).unwrap();
        let (decoded, _): (Vec<crate::api::GamePrgCase>, u64) =
            cdk_rsx::wire::decode(&bytes, super::XOF_LIMITS).unwrap();
        assert_eq!(decoded.len(), 50);
        let aes = (0..64)
            .map(|_| crate::api::AesCase {
                key: [255; 16],
                input: [[255; 16]; 4],
                blocks: 4,
            })
            .collect::<Vec<_>>();
        let bytes = cdk_rsx::wire::encode(&(aes,), super::XOF_LIMITS).unwrap();
        let (decoded,): (Vec<crate::api::AesCase>,) =
            cdk_rsx::wire::decode(&bytes, super::XOF_LIMITS).unwrap();
        assert_eq!(decoded.len(), 64);
        let reply = crate::api::GamePrgProbe {
            ok: true,
            error: String::new(),
            records: (0..64)
                .map(|_| crate::api::GamePrgRecord {
                    output: vec![255; 384].into(),
                    canaries_ok: true,
                    end_position: u64::MAX,
                    accepted: false,
                })
                .collect(),
        };
        let bytes = cdk_rsx::wire::encode(&reply, super::XOF_LIMITS).unwrap();
        let decoded: crate::api::GamePrgProbe =
            cdk_rsx::wire::decode(&bytes, super::XOF_LIMITS).unwrap();
        assert_eq!(decoded.records.len(), 64);
    }
    #[test]
    fn wire_bounds_admit_maximum_xof_reply_and_case_count() {
        let response = crate::api::XofProbe {
            ok: true,
            error: String::new(),
            records: (0..64)
                .map(|_| crate::api::XofRecord {
                    output: vec![255; 384].into(),
                    canaries_ok: true,
                    end_position: u64::MAX,
                })
                .collect(),
        };
        let bytes = cdk_rsx::wire::encode(&response, super::XOF_LIMITS).unwrap();
        let decoded: crate::api::XofProbe =
            cdk_rsx::wire::decode(&bytes, super::XOF_LIMITS).unwrap();
        assert_eq!(decoded.records.len(), 64);
        assert_eq!(
            decoded
                .records
                .iter()
                .map(|record| record.output.len())
                .sum::<usize>(),
            24 * 1024
        );
        let cases = crate::xof::reference_cases();
        let bytes = cdk_rsx::wire::encode(&(cases, u64::MAX), super::XOF_LIMITS).unwrap();
        let (decoded, _): (Vec<crate::api::XofCase>, u64) =
            cdk_rsx::wire::decode(&bytes, super::XOF_LIMITS).unwrap();
        assert_eq!(decoded.len(), 64);
    }
    #[test]
    fn prg_checksum_rejects_swapped_64_byte_blocks() {
        let bytes = (0..192).map(|i| (i * 29 + 3) as u8).collect::<Vec<_>>();
        let mut swapped = bytes.clone();
        swapped[..64].copy_from_slice(&bytes[64..128]);
        swapped[64..128].copy_from_slice(&bytes[..64]);
        assert_ne!(
            crate::fixture::byte_checksum(&bytes),
            crate::fixture::byte_checksum(&swapped)
        );
    }
    #[test]
    fn wire_bounds_admit_maximum_probe_and_reply() {
        let cases = (0..1024)
            .map(|_| crate::api::EqualityProbe {
                alice: 255,
                bob: 255,
            })
            .collect::<Vec<_>>();
        let producer = cdk_rsx::wire::Limits {
            nodes: 8 * (3 * cases.len() + 5),
            ..super::SMALL
        };
        let bytes = cdk_rsx::wire::encode(&(cases, u64::MAX), producer).unwrap();
        let (decoded, _): (Vec<crate::api::EqualityProbe>, u64) =
            cdk_rsx::wire::decode(&bytes, super::SMALL).unwrap();
        assert_eq!(decoded.len(), 1024);
        let report = crate::api::Report {
            ok: true,
            error: String::new(),
            control: false,
            batch: 1000,
            checksum: u64::MAX,
            checksums: vec![u64::MAX; 1000],
            checked_outputs: 1000,
            prelude_instructions: u64::MAX,
            body_instructions: u64::MAX,
            check_instructions: u64::MAX,
        };
        cdk_rsx::wire::encode(&report, super::SMALL).unwrap();
    }
}
