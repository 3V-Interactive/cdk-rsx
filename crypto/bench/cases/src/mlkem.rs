//! KEM-only controls. All fixture entropy is public and deterministic; never
//! use these benchmark seed functions to protect a real message or generate keys.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use std::hint::black_box;

fn seed(mut s: u64) -> [u8; 32] {
    let mut out = [0; 32];
    for chunk in out.chunks_exact_mut(8) {
        s = s.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        chunk.copy_from_slice(&(z ^ (z >> 31)).to_le_bytes());
    }
    out
}

macro_rules! profile {
    ($name:ident,$kem:ident) => {
        mod $name {
            use super::*;
            use cdk_rsx_crypto_mlkem::{SharedSecret, $kem as kem};

            #[derive(Clone, Copy)]
            enum Mode {
                Keygen,
                PublicDecode,
                SecretDecode,
                EncapsulatePrepared,
                DecapsulatePrepared,
                EncapsulateFreshKey,
                DecapsulateFreshKey,
                EncapsulateSameCallKey,
                DecapsulateSameCallKey,
                EncapsulateExpandedSameCallKey,
                DecapsulateExpandedSameCallKey,
            }
            impl Mode {
                fn decapsulates(self) -> bool {
                    matches!(
                        self,
                        Self::DecapsulatePrepared
                            | Self::DecapsulateFreshKey
                            | Self::DecapsulateSameCallKey
                            | Self::DecapsulateExpandedSameCallKey
                    )
                }
                fn same_call_key(self) -> bool {
                    matches!(
                        self,
                        Self::EncapsulateSameCallKey
                            | Self::DecapsulateSameCallKey
                            | Self::EncapsulateExpandedSameCallKey
                            | Self::DecapsulateExpandedSameCallKey
                    )
                }
                fn prepared(self) -> bool {
                    matches!(self, Self::EncapsulatePrepared | Self::DecapsulatePrepared)
                }
            }

            struct Row {
                d: [u8; 32],
                z: [u8; 32],
                m: [u8; 32],
                public: [u8; kem::PUBLIC_KEY_BYTES],
                secret: kem::SecretKeyBytes,
                ciphertext: kem::Ciphertext,
                expected: SharedSecret,
            }
            enum Outputs {
                Keys(Vec<Option<kem::KeyPair>>),
                PublicKeys(Vec<Option<kem::EncapsulationKey>>),
                SecretKeys(Vec<Option<kem::DecapsulationKey>>),
                Encaps(Vec<Option<(kem::Ciphertext, SharedSecret)>>),
                Shared(Vec<Option<SharedSecret>>),
            }
            #[derive(Clone, Copy)]
            enum CallKey<'a> {
                None,
                Public(&'a kem::EncapsulationKey),
                Secret(&'a kem::DecapsulationKey),
                ExpandedPublic(&'a kem::PreparedEncapsulationKey),
                ExpandedSecret(&'a kem::PreparedDecapsulationKey),
            }
            struct Kem {
                rows: Vec<Row>,
                // Populated only by the explicitly labeled prior-setup controls.
                prepared: Vec<kem::KeyPair>,
                mode: Mode,
                outputs: Outputs,
                ran: bool,
            }
            fn prepare(p: &Params, mode: Mode) -> Result<Box<dyn Operation>, String> {
                if p.batch == 0 || p.batch > 500 {
                    return Err("ML-KEM batch must be 1..=500".into());
                }
                if !mode.decapsulates() && p.pattern != Pattern::Valid {
                    return Err("ML-KEM keygen/import/encapsulation require valid inputs".into());
                }
                let mut rows = Vec::with_capacity(p.batch);
                let mut prepared = Vec::new();
                for i in 0..p.batch {
                    let identity = if p.distinct { i as u64 } else { 0 };
                    let key_identity = if mode.same_call_key() { 0 } else { identity };
                    let d = seed(p.seed ^ key_identity.wrapping_mul(3));
                    let z = seed(p.seed ^ key_identity.wrapping_mul(3) ^ 0x7a7a7a7a7a7a7a7a);
                    let m = seed(p.seed ^ identity.wrapping_mul(3) ^ 0x6d6d6d6d6d6d6d6d);
                    let pair = kem::keygen_from_seeds(&d, &z);
                    let (mut ciphertext, valid_shared) = pair.public.encapsulate_from_seed(&m);
                    let invalid = matches!(p.pattern, Pattern::Invalid)
                        || matches!(p.pattern, Pattern::Mixed) && i % 2 == 1;
                    if invalid {
                        let mut bytes = ciphertext.to_bytes();
                        bytes[0] ^= 1;
                        ciphertext = kem::Ciphertext::from_bytes(&bytes)
                            .map_err(|e| format!("ciphertext: {e:?}"))?;
                    }
                    let expected = pair
                        .secret
                        .decapsulate(&ciphertext)
                        .map_err(|e| format!("fixture: {e:?}"))?;
                    if invalid == (expected.as_bytes() == valid_shared.as_bytes()) {
                        return Err("ML-KEM fixture acceptance mismatch".into());
                    }
                    rows.push(Row {
                        d,
                        z,
                        m,
                        public: pair.public.to_bytes(),
                        secret: pair.secret.to_bytes(),
                        ciphertext,
                        expected,
                    });
                    if mode.prepared() {
                        prepared.push(pair);
                    }
                }
                let outputs = match mode {
                    Mode::Keygen => Outputs::Keys((0..p.batch).map(|_| None).collect()),
                    Mode::PublicDecode => Outputs::PublicKeys((0..p.batch).map(|_| None).collect()),
                    Mode::SecretDecode => Outputs::SecretKeys((0..p.batch).map(|_| None).collect()),
                    mode if mode.decapsulates() => {
                        Outputs::Shared((0..p.batch).map(|_| None).collect())
                    }
                    _ => Outputs::Encaps((0..p.batch).map(|_| None).collect()),
                };
                Ok(Box::new(Kem {
                    rows,
                    prepared,
                    mode,
                    outputs,
                    ran: false,
                }))
            }
            impl Kem {
                // Keep large expanded contexts in these call-local frames so
                // fresh-key modes do not reserve their unused stack storage.
                #[inline(never)]
                fn run_public(&mut self, iteration: u64) -> u64 {
                    let key =
                        kem::EncapsulationKey::from_bytes(black_box(&self.rows[0].public)).unwrap();
                    self.run_body(iteration, CallKey::Public(&key))
                }
                #[inline(never)]
                fn run_secret(&mut self, iteration: u64) -> u64 {
                    let key =
                        kem::DecapsulationKey::from_bytes(black_box(&self.rows[0].secret[..]))
                            .unwrap();
                    self.run_body(iteration, CallKey::Secret(&key))
                }
                #[inline(never)]
                fn run_expanded_public(&mut self, iteration: u64) -> u64 {
                    let key = kem::EncapsulationKey::from_bytes(black_box(&self.rows[0].public))
                        .unwrap()
                        .prepare();
                    self.run_body(iteration, CallKey::ExpandedPublic(&key))
                }
                #[inline(never)]
                fn run_expanded_secret(&mut self, iteration: u64) -> u64 {
                    let key =
                        kem::DecapsulationKey::from_bytes(black_box(&self.rows[0].secret[..]))
                            .unwrap()
                            .prepare();
                    self.run_body(iteration, CallKey::ExpandedSecret(&key))
                }
                fn run_body(&mut self, iteration: u64, call_key: CallKey<'_>) -> u64 {
                    let mut checksum = iteration;
                    for (i, row) in black_box(&self.rows).iter().enumerate() {
                        let byte = match &mut self.outputs {
                            Outputs::Keys(keys) => {
                                keys[i] = Some(kem::keygen_from_seeds(
                                    black_box(&row.d),
                                    black_box(&row.z),
                                ));
                                black_box(&keys[i]);
                                keys[i].as_ref().unwrap().public.as_bytes()[0]
                            }
                            Outputs::PublicKeys(keys) => {
                                keys[i] = Some(
                                    kem::EncapsulationKey::from_bytes(black_box(&row.public))
                                        .unwrap(),
                                );
                                black_box(&keys[i]);
                                keys[i].as_ref().unwrap().as_bytes()[0]
                            }
                            Outputs::SecretKeys(keys) => {
                                keys[i] = Some(
                                    kem::DecapsulationKey::from_bytes(black_box(&row.secret[..]))
                                        .unwrap(),
                                );
                                black_box(&keys[i]);
                                // Full encodings are checked after timing. The
                                // checksum observes successful retained imports
                                // without another sensitive export and wipe.
                                u8::from(black_box(&keys[i]).is_some())
                            }
                            Outputs::Encaps(encaps) => {
                                let result = match call_key {
                                    CallKey::ExpandedPublic(key) => {
                                        key.encapsulate_from_seed(black_box(&row.m))
                                    }
                                    CallKey::Public(key) => {
                                        key.encapsulate_from_seed(black_box(&row.m))
                                    }
                                    _ if matches!(self.mode, Mode::EncapsulateFreshKey) => {
                                        let key = kem::EncapsulationKey::from_bytes(black_box(
                                            &row.public,
                                        ))
                                        .unwrap();
                                        key.encapsulate_from_seed(black_box(&row.m))
                                    }
                                    _ => self.prepared[i]
                                        .public
                                        .encapsulate_from_seed(black_box(&row.m)),
                                };
                                encaps[i] = Some(result);
                                black_box(&encaps[i]);
                                encaps[i].as_ref().unwrap().1.as_bytes()[0]
                            }
                            Outputs::Shared(shared) => {
                                let result = match call_key {
                                    CallKey::ExpandedSecret(key) => {
                                        key.decapsulate(black_box(&row.ciphertext)).unwrap()
                                    }
                                    CallKey::Secret(key) => {
                                        key.decapsulate(black_box(&row.ciphertext)).unwrap()
                                    }
                                    _ if matches!(self.mode, Mode::DecapsulateFreshKey) => {
                                        let key = kem::DecapsulationKey::from_bytes(black_box(
                                            &row.secret[..],
                                        ))
                                        .unwrap();
                                        key.decapsulate(black_box(&row.ciphertext)).unwrap()
                                    }
                                    _ => self.prepared[i]
                                        .secret
                                        .decapsulate(black_box(&row.ciphertext))
                                        .unwrap(),
                                };
                                shared[i] = Some(result);
                                black_box(&shared[i]);
                                shared[i].as_ref().unwrap().as_bytes()[0]
                            }
                        };
                        checksum = checksum.rotate_left(5) ^ u64::from(black_box(byte));
                    }
                    self.ran = true;
                    checksum
                }
            }
            impl Operation for Kem {
                fn operations_per_run(&self) -> usize {
                    self.rows.len()
                }
                fn run(&mut self, iteration: u64) -> u64 {
                    match self.mode {
                        Mode::EncapsulateSameCallKey => self.run_public(iteration),
                        Mode::DecapsulateSameCallKey => self.run_secret(iteration),
                        Mode::EncapsulateExpandedSameCallKey => self.run_expanded_public(iteration),
                        Mode::DecapsulateExpandedSameCallKey => self.run_expanded_secret(iteration),
                        _ => self.run_body(iteration, CallKey::None),
                    }
                }
                fn check(&mut self) -> Result<(), String> {
                    if !self.ran {
                        return Err("ML-KEM operation has not run".into());
                    }
                    for (i, row) in self.rows.iter().enumerate() {
                        let ok = match &self.outputs {
                            Outputs::Keys(keys) => keys[i].as_ref().is_some_and(|k| {
                                k.public.as_bytes() == &row.public
                                    && *k.secret.to_bytes() == *row.secret
                            }),
                            Outputs::PublicKeys(keys) => keys[i]
                                .as_ref()
                                .is_some_and(|k| k.as_bytes() == &row.public),
                            Outputs::SecretKeys(keys) => keys[i]
                                .as_ref()
                                .is_some_and(|k| *k.to_bytes() == *row.secret),
                            Outputs::Encaps(encaps) => {
                                encaps[i].as_ref().is_some_and(|(ct, ss)| {
                                    ct.as_bytes() == row.ciphertext.as_bytes()
                                        && ss.as_bytes() == row.expected.as_bytes()
                                })
                            }
                            Outputs::Shared(shared) => shared[i]
                                .as_ref()
                                .is_some_and(|ss| ss.as_bytes() == row.expected.as_bytes()),
                        };
                        if !ok {
                            return Err(format!("ML-KEM output mismatch at row {i}"));
                        }
                    }
                    Ok(())
                }
            }
            pub fn keygen(p: &Params) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::Keygen)
            }
            pub fn public_decode(p: &Params) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::PublicDecode)
            }
            pub fn secret_decode(p: &Params) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::SecretDecode)
            }
            pub fn encapsulate(p: &Params) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::EncapsulatePrepared)
            }
            pub fn decapsulate(p: &Params) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::DecapsulatePrepared)
            }
            pub fn encapsulate_fresh_key(p: &Params) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::EncapsulateFreshKey)
            }
            pub fn decapsulate_fresh_key(p: &Params) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::DecapsulateFreshKey)
            }
            pub fn encapsulate_expanded_same_call_key(
                p: &Params,
            ) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::EncapsulateExpandedSameCallKey)
            }
            pub fn decapsulate_expanded_same_call_key(
                p: &Params,
            ) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::DecapsulateExpandedSameCallKey)
            }
            pub fn encapsulate_same_call_key(p: &Params) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::EncapsulateSameCallKey)
            }
            pub fn decapsulate_same_call_key(p: &Params) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::DecapsulateSameCallKey)
            }
        }
    };
}
profile!(kem512, mlkem512);
profile!(kem768, mlkem768);

#[cfg(test)]
mod tests {
    use super::*;
    fn run_exactly_once(case: Case, batch: usize, pattern: Pattern, distinct: bool) {
        let p = Params {
            message_len: 32,
            batch,
            seed: 7,
            pattern,
            distinct,
        };
        let mut operation = (case.prepare)(&p).unwrap();
        assert!(operation.check().is_err());
        let group = operation.operations_per_run();
        assert_eq!(group, batch);
        assert_eq!(batch / group, 1, "a cohort runs once per logical batch");
        black_box(operation.run(0));
        operation.check().unwrap();
        // A same-message warmup cannot leave a prepared key in a fresh-key case.
        black_box(operation.run(1));
        operation.check().unwrap();
    }
    #[test]
    fn every_case_runs_exactly_100_records_with_repeated_and_distinct_inputs() {
        for case in cases() {
            for distinct in [false, true] {
                run_exactly_once(case, 100, Pattern::Valid, distinct);
                if case.id.contains("decapsulate") {
                    for pattern in [Pattern::Invalid, Pattern::Mixed] {
                        run_exactly_once(case, 100, pattern, distinct);
                    }
                }
            }
        }
    }
    #[test]
    fn decapsulation_capacity_sweep_preserves_exact_cohort_accounting() {
        for case in cases().into_iter().filter(|c| c.id.contains("decapsulate")) {
            for batch in [1, 8, 32, 100, 128, 500] {
                run_exactly_once(case, batch, Pattern::Mixed, true);
            }
        }
    }
}

pub fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    macro_rules! parameter {
        ($module:ident, $prefix:literal, $bits:literal) => {
            out.extend([
                Case { id: concat!($prefix, ".keygen"), description: concat!("FIPS203 ", $bits, " keygen from64 explicit seed bytes; public benchmark entropy"), prepare: $module::keygen },
                Case { id: concat!($prefix, ".public-key-decode"), description: concat!("FIPS203 ", $bits, " checked encoded public-key import for every record"), prepare: $module::public_decode },
                Case { id: concat!($prefix, ".secret-key-decode"), description: concat!("FIPS203 ", $bits, " checked encoded secret-key import for every record"), prepare: $module::secret_decode },
                Case { id: concat!($prefix, ".encapsulate-fresh-key"), description: concat!("FIPS203 ", $bits, " checked fresh key import and encapsulation for every record; explicit benchmark entropy"), prepare: $module::encapsulate_fresh_key },
                Case { id: concat!($prefix, ".decapsulate-fresh-key"), description: concat!("FIPS203 ", $bits, " checked fresh key import and decapsulation for every record, including implicit rejection"), prepare: $module::decapsulate_fresh_key },
                Case { id: concat!($prefix, ".encapsulate-same-call-key"), description: concat!("FIPS203 ", $bits, " one checked key import inside this call, reused across records; explicit benchmark entropy"), prepare: $module::encapsulate_same_call_key },
                Case { id: concat!($prefix, ".decapsulate-same-call-key"), description: concat!("FIPS203 ", $bits, " one checked key import inside this call, reused across records, including implicit rejection"), prepare: $module::decapsulate_same_call_key },
                Case { id: concat!($prefix, ".encapsulate-expanded-same-call-key"), description: concat!("FIPS203 ", $bits, " one checked import and full key/matrix expansion inside this call, reused across all records"), prepare: $module::encapsulate_expanded_same_call_key },
                Case { id: concat!($prefix, ".decapsulate-expanded-same-call-key"), description: concat!("FIPS203 ", $bits, " one checked import and full key/matrix expansion inside this call, reused across all records; implicit rejection"), prepare: $module::decapsulate_expanded_same_call_key },
                Case { id: concat!($prefix, ".encapsulate"), description: concat!("FIPS203 ", $bits, " prior-setup validated-key diagnostic; key import excluded; explicit benchmark entropy"), prepare: $module::encapsulate },
                Case { id: concat!($prefix, ".decapsulate"), description: concat!("FIPS203 ", $bits, " prior-setup validated-key diagnostic; key import excluded; implicit rejection retained"), prepare: $module::decapsulate },
            ]);
        };
    }
    parameter!(kem512, "mlkem512", "512");
    parameter!(kem768, "mlkem768", "768");
    out
}
