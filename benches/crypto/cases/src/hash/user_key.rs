//! Exact HKDF user-key workload: IKM32, salt32, domain || user_id32, output32.
//! Raw inputs and independent expected keys are staged; no HKDF state is staged.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params};
use cdk_rsx_crypto_hash as h;
use std::hint::black_box;

const DOMAIN: &[u8] = b"rsx.user-key.v1";
const INFO_BYTES: usize = DOMAIN.len() + 32;

#[derive(Clone, Copy)]
enum Kind {
    DistinctFull,
    DistinctSaltReused,
    MasterFull,
    MasterReused,
}

struct Item {
    ikm: [u8; 32],
    user_id: [u8; 32],
    output: [u8; 32],
    expected: [u8; 32],
}

struct Fixture {
    kind: Kind,
    salt: [u8; 32],
    items: Vec<Item>,
    ran: bool,
}

// Fixed domain and fixed-width ID make the concatenation unambiguous.
fn user_info(user_id: &[u8; 32]) -> [u8; INFO_BYTES] {
    let mut info = [0; INFO_BYTES];
    info[..DOMAIN.len()].copy_from_slice(DOMAIN);
    info[DOMAIN.len()..].copy_from_slice(user_id);
    info
}

fn fixture(params: &Params, kind: Kind) -> Result<Fixture, String> {
    if params.message_len != 32 {
        return Err("user-key HKDF requires message_len32 for the canonical user ID".into());
    }
    if params.batch == 0 || params.batch > 500 {
        return Err("user-key HKDF batch must be in 1..=500".into());
    }
    let salt = [0x31; 32];
    let mut items = Vec::with_capacity(params.batch);
    for index in 0..params.batch {
        let secret_index = if matches!(kind, Kind::DistinctFull | Kind::DistinctSaltReused) {
            index as u64
        } else {
            0
        };
        let ikm: [u8; 32] = super::fill(
            (params.seed ^ 0xc127_893e_568b_23a9).wrapping_add(secret_index),
            32,
        )
        .try_into()
        .expect("IKM32");
        // Canonical fixed-width 256-bit synthetic user IDs. The last eight
        // bytes distinguish all rows in the primary distinct-input population.
        let mut user_id = [0; 32];
        user_id[..8].copy_from_slice(&params.seed.to_be_bytes());
        let user_index = if params.distinct { index as u64 } else { 0 };
        user_id[24..].copy_from_slice(&(user_index + 1).to_be_bytes());
        let mut expected = [0; 32];
        h::baseline::hkdf_sha256(Some(&salt), &ikm, &user_info(&user_id), &mut expected)
            .map_err(|error| format!("{error:?}"))?;
        items.push(Item {
            ikm,
            user_id,
            output: [0; 32],
            expected,
        });
    }
    Ok(Fixture {
        kind,
        salt,
        items,
        ran: false,
    })
}

impl Operation for Fixture {
    fn operations_per_run(&self) -> usize {
        self.items.len()
    }

    fn run(&mut self, _iteration: u64) -> u64 {
        if matches!(self.kind, Kind::DistinctSaltReused) {
            // The public salt is common, but every row has a distinct secret:
            // only salt prefixes are shared, never Extract's PRK/result.
            let salt = h::PreparedHmacSha256::new(black_box(&self.salt));
            let mut checksum = 0u64;
            for item in &mut self.items {
                let info = user_info(black_box(&item.user_id));
                h::HkdfSha256::from_prepared_salt(&salt, black_box(&item.ikm))
                    .expand(black_box(&info), &mut item.output)
                    .expect("output32");
                let output = black_box(&item.output);
                checksum = checksum.rotate_left(7)
                    ^ u64::from_le_bytes(output[..8].try_into().expect("checksum"));
            }
            self.ran = true;
            return checksum;
        }
        // Both construction and destruction happen inside this run. The shared
        // case amortizes Extract plus PRK preparation only for an actual common
        // master IKM; the distinct-secret case always performs full HKDF.
        let master = if matches!(self.kind, Kind::MasterReused) {
            Some(h::HkdfSha256::new(
                Some(black_box(&self.salt)),
                black_box(&self.items[0].ikm),
            ))
        } else {
            None
        };
        let mut checksum = 0u64;
        for item in &mut self.items {
            let info = user_info(black_box(&item.user_id));
            if let Some(master) = &master {
                master
                    .expand(black_box(&info), &mut item.output)
                    .expect("output32");
            } else {
                h::HkdfSha256::new(Some(black_box(&self.salt)), black_box(&item.ikm))
                    .expand(black_box(&info), &mut item.output)
                    .expect("output32");
            }
            let output = black_box(&item.output);
            checksum = checksum.rotate_left(7)
                ^ u64::from_le_bytes(output[..8].try_into().expect("checksum"));
        }
        self.ran = true;
        checksum
    }

    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("user-key HKDF operation has not run".into());
        }
        for (index, item) in self.items.iter().enumerate() {
            if item.output != item.expected {
                return Err(format!("user-key HKDF output mismatch at item {index}"));
            }
        }
        Ok(())
    }
}

fn distinct_full(params: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(fixture(params, Kind::DistinctFull)?))
}
fn distinct_salt_reused(params: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(fixture(params, Kind::DistinctSaltReused)?))
}
fn master_full(params: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(fixture(params, Kind::MasterFull)?))
}
fn master_reused(params: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(fixture(params, Kind::MasterReused)?))
}

pub(super) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "hkdf-sha256-user-key-distinct-full",
            description: "User key32: full HKDF per distinct IKM32, salt32, info=rsx.user-key.v1||ID32; ID width32 only; no X25519 work",
            prepare: distinct_full,
        },
        Case {
            id: "hkdf-sha256-user-key-distinct-salt-reused",
            description: "User key32: distinct IKM32, public salt32 prefixes prepared once INSIDE call; full Extract per row, info=rsx.user-key.v1||ID32",
            prepare: distinct_salt_reused,
        },
        Case {
            id: "hkdf-sha256-user-key-master-full",
            description: "User key32: shared master IKM32, full HKDF per ID32; salt32, info=rsx.user-key.v1||ID32; ID width32 only",
            prepare: master_full,
        },
        Case {
            id: "hkdf-sha256-user-key-master-reused",
            description: "User key32: shared master IKM32, Extract/PRK setup once inside each call then Expand per ID32; ID width32 only",
            prepare: master_reused,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_crypto_bench_api::Pattern;

    fn params() -> Params {
        Params {
            message_len: 32,
            batch: 100,
            seed: 0x2468_1234,
            pattern: Pattern::Valid,
            distinct: true,
        }
    }

    #[test]
    fn primary100_retains_every_key_and_matches_independent_hkdf() {
        let params = params();
        let mut distinct = fixture(&params, Kind::DistinctFull).unwrap();
        let mut salt_reused = fixture(&params, Kind::DistinctSaltReused).unwrap();
        let mut full = fixture(&params, Kind::MasterFull).unwrap();
        let mut reused = fixture(&params, Kind::MasterReused).unwrap();
        assert_eq!(INFO_BYTES, 47);
        for index in 0..100 {
            assert_eq!(distinct.items[index].user_id, full.items[index].user_id);
            assert_eq!(distinct.items[index].ikm, salt_reused.items[index].ikm);
            assert_eq!(
                distinct.items[index].user_id,
                salt_reused.items[index].user_id
            );
            assert_eq!(full.items[index].user_id, reused.items[index].user_id);
            assert_eq!(full.items[index].ikm, reused.items[index].ikm);
            assert_eq!(full.items[index].ikm, full.items[0].ikm);
            if index != 0 {
                assert_ne!(distinct.items[index].ikm, distinct.items[0].ikm);
                assert_ne!(full.items[index].user_id, full.items[index - 1].user_id);
                assert_ne!(full.items[index].expected, full.items[index - 1].expected);
            }
        }
        for operation in [&mut distinct, &mut salt_reused, &mut full, &mut reused] {
            assert_eq!(operation.operations_per_run(), 100);
            assert_eq!(params.batch / operation.operations_per_run(), 1);
            assert!(operation.check().is_err());
            for call in 0..2 {
                for item in &mut operation.items {
                    item.output.fill(0xa5);
                }
                operation.run(call);
                operation.check().unwrap();
            }
        }
        for index in 0..100 {
            assert_eq!(full.items[index].output, reused.items[index].output);
            assert_eq!(
                distinct.items[index].output,
                salt_reused.items[index].output
            );
        }
    }

    #[test]
    fn reused_contexts_are_rebuilt_from_current_inputs_each_call() {
        for kind in [Kind::MasterReused, Kind::DistinctSaltReused] {
            let mut operation = fixture(&params(), kind).unwrap();
            operation.run(0);
            operation.check().unwrap();
            let old = operation.items[0].output;
            operation.salt[0] ^= 1;
            for item in &mut operation.items {
                item.ikm[31] ^= 1;
                h::baseline::hkdf_sha256(
                    Some(&operation.salt),
                    &item.ikm,
                    &user_info(&item.user_id),
                    &mut item.expected,
                )
                .unwrap();
            }
            operation.run(1);
            operation.check().unwrap();
            assert_ne!(operation.items[0].output, old);
        }
    }

    #[test]
    fn fixed_id_width_and_batch_bounds_are_enforced() {
        for case in cases() {
            for message_len in [0, 1, 31, 33, 128, 2048] {
                let params = Params {
                    message_len,
                    ..params()
                };
                assert!((case.prepare)(&params).is_err());
            }
            for batch in [0, 501] {
                let params = Params { batch, ..params() };
                assert!((case.prepare)(&params).is_err());
            }
            for batch in [1, 8, 32, 100, 128, 500] {
                let params = Params { batch, ..params() };
                let mut operation = (case.prepare)(&params).unwrap();
                assert_eq!(operation.operations_per_run(), batch);
                operation.run(0);
                operation.check().unwrap();
            }
        }
    }
}
