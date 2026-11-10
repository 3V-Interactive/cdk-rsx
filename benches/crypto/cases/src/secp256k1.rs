//! Synthetic deterministic fixtures. Private test keys are not credentials.
//! Verification patterns alter the public digest/message, never scalar ranges,
//! so invalid and mixed rows still execute the complete verification equation.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_secp256k1 as secp;
use core::hint::black_box;
use secp::{Error, Inversion, LowSPolicy};
pub(crate) mod fresh_qwindow;
pub(crate) mod fresh_tables;

const POLICY: LowSPolicy = LowSPolicy::RequireLowS;
const BATCH_CAPACITY: usize = 128;

mod fresh;
mod generator_wide;
mod pipeline;
mod simd4;

#[derive(Clone, Copy)]
enum Kind {
    Keygen,
    ParseCompressed,
    ParseUncompressed,
    Sign,
    SignContext,
    Verify,
    VerifyReference,
    VerifyParsed,
    VerifyPrepared,
    VerifyNative,
    VerifyNativeSafeGcd,
    VerifyHint,
    VerifyPreparedHint,
    VerifyNativeHint,
    VerifyNativeHintJacobian,
    VerifyNativeHintJacobianWindow8,
    VerifyNativeHintPoolControl,
    VerifyNativeHintPool,
    VerifyConstantInverse,
    VerifySafeGcd,
    VerifyHighS,
    Prepare,
    PrepareNative,
    Batch,
    Invert,
    InvertConstant,
    InvertSafeGcd,
    InverseEncoded,
    ExplicitR,
    SchnorrKeygen,
    SchnorrSign,
    SchnorrSignContext,
    SchnorrVerify,
    SchnorrParsed,
    SchnorrPrepared,
    SchnorrMidstate,
    SchnorrPreparedMidstate,
    SchnorrNative,
    SchnorrNativeMidstate,
    SchnorrPrepare,
    SchnorrPrepareNative,
}

macro_rules! prepare_fn {
    ($name:ident, $kind:ident) => {
        fn $name(params: &Params) -> Result<Box<dyn Operation>, String> {
            prepare(params, Kind::$kind)
        }
    };
}
prepare_fn!(keygen, Keygen);
prepare_fn!(parse_compressed, ParseCompressed);
prepare_fn!(parse_uncompressed, ParseUncompressed);
prepare_fn!(sign, Sign);
prepare_fn!(sign_context, SignContext);
prepare_fn!(verify, Verify);
prepare_fn!(verify_reference, VerifyReference);
prepare_fn!(verify_parsed, VerifyParsed);
prepare_fn!(verify_prepared, VerifyPrepared);
prepare_fn!(verify_native, VerifyNative);
prepare_fn!(verify_native_safegcd, VerifyNativeSafeGcd);
prepare_fn!(verify_hint, VerifyHint);
prepare_fn!(verify_prepared_hint, VerifyPreparedHint);
prepare_fn!(verify_native_hint, VerifyNativeHint);
prepare_fn!(verify_native_hint_pool_control, VerifyNativeHintPoolControl);
prepare_fn!(verify_native_hint_pool, VerifyNativeHintPool);
prepare_fn!(verify_native_hint_jacobian, VerifyNativeHintJacobian);
prepare_fn!(
    verify_native_hint_jacobian_window8,
    VerifyNativeHintJacobianWindow8
);
prepare_fn!(verify_constant_inverse, VerifyConstantInverse);
prepare_fn!(verify_safegcd, VerifySafeGcd);
prepare_fn!(verify_high_s, VerifyHighS);
prepare_fn!(prepare_key, Prepare);
prepare_fn!(prepare_native, PrepareNative);
prepare_fn!(batch, Batch);
prepare_fn!(invert, Invert);
prepare_fn!(invert_constant, InvertConstant);
prepare_fn!(invert_safegcd, InvertSafeGcd);
prepare_fn!(inverse_encoded, InverseEncoded);
prepare_fn!(explicit_r, ExplicitR);
prepare_fn!(schnorr_keygen, SchnorrKeygen);
prepare_fn!(schnorr_sign, SchnorrSign);
prepare_fn!(schnorr_sign_context, SchnorrSignContext);
prepare_fn!(schnorr_verify, SchnorrVerify);
prepare_fn!(schnorr_parsed, SchnorrParsed);
prepare_fn!(schnorr_prepared, SchnorrPrepared);
prepare_fn!(schnorr_midstate, SchnorrMidstate);
prepare_fn!(schnorr_prepared_midstate, SchnorrPreparedMidstate);
prepare_fn!(schnorr_native, SchnorrNative);
prepare_fn!(schnorr_native_midstate, SchnorrNativeMidstate);
prepare_fn!(schnorr_prepare, SchnorrPrepare);
prepare_fn!(schnorr_prepare_native, SchnorrPrepareNative);

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "secp256k1.ecdsa.keygen",
            description: "constant-time compressed public key from secret32",
            prepare: keygen,
        },
        Case {
            id: "secp256k1.ecdsa.parse-compressed",
            description: "strict compressed SEC1 parse and canonical serialization",
            prepare: parse_compressed,
        },
        Case {
            id: "secp256k1.ecdsa.parse-uncompressed",
            description: "strict uncompressed SEC1 parse and compressed serialization",
            prepare: parse_uncompressed,
        },
        Case {
            id: "secp256k1.ecdsa.sign",
            description: "RFC6979 low-S prehash signing including secret import",
            prepare: sign,
        },
        Case {
            id: "secp256k1.ecdsa.sign-context",
            description: "RFC6979 low-S prehash signing with staged secret context",
            prepare: sign_context,
        },
        Case {
            id: "secp256k1.ecdsa.verify",
            description: "low-S direct verification including SEC1 parse",
            prepare: verify,
        },
        Case {
            id: "secp256k1.ecdsa.verify-reference",
            description: "constant-time GLV and affine-X verification control",
            prepare: verify_reference,
        },
        Case {
            id: "secp256k1.ecdsa.verify-parsed",
            description: "low-S verification with staged validated public point",
            prepare: verify_parsed,
        },
        Case {
            id: "secp256k1.ecdsa.verify-prepared",
            description: "low-S verification with staged 512-byte public table",
            prepare: verify_prepared,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native",
            description: "low-S verification borrowing staged native affine table",
            prepare: verify_native,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-safegcd",
            description: "native affine table with independently selected safegcd public inverse",
            prepare: verify_native_safegcd,
        },
        Case {
            id: "secp256k1.ecdsa.verify-hint",
            description: "low-S direct verification checking supplied s*w=1",
            prepare: verify_hint,
        },
        Case {
            id: "secp256k1.ecdsa.verify-prepared-hint",
            description: "staged public table plus checked inverse hint",
            prepare: verify_prepared_hint,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint",
            description: "native affine table plus checked inverse hint",
            prepare: verify_native_hint,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-jacobian",
            description: "native table and checked inverse hint with public Jacobian accumulation",
            prepare: verify_native_hint_jacobian,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-jacobian-window8",
            description: "public Jacobian plus width-eight immutable G window and unchanged native key table",
            prepare: verify_native_hint_jacobian_window8,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-pool-baseline",
            description: "checked-hint control with identical shared-pool setup allocations",
            prepare: verify_native_hint_pool_control,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-pool-borrowed",
            description: "checked-hint native verification borrowing one shared public constant pool",
            prepare: verify_native_hint_pool,
        },
        Case {
            id: "secp256k1.ecdsa.verify-chain-inverse",
            description: "direct verification with fixed exponent inverse",
            prepare: verify_constant_inverse,
        },
        Case {
            id: "secp256k1.ecdsa.verify-safegcd",
            description: "direct verification with pinned Bernstein-Yang inverse",
            prepare: verify_safegcd,
        },
        Case {
            id: "secp256k1.ecdsa.verify-high-s",
            description: "explicit high-S acceptance; alternating S signs",
            prepare: verify_high_s,
        },
        Case {
            id: "secp256k1.ecdsa.prepare",
            description: "strict SEC1 parse and construct 512-byte verification table",
            prepare: prepare_key,
        },
        Case {
            id: "secp256k1.ecdsa.prepare-native",
            description: "strict SEC1 parse and construct native affine table",
            prepare: prepare_native,
        },
        Case {
            id: "secp256k1.ecdsa.batch-inverse",
            description: "exact independent verifications in bounded 128-row inversion tiles",
            prepare: batch,
        },
        Case {
            id: "secp256k1.scalar.inverse-stein",
            description: "public scalar inversion using existing binary GCD",
            prepare: invert,
        },
        Case {
            id: "secp256k1.scalar.inverse-chain",
            description: "public scalar inversion using fixed exponent chain",
            prepare: invert_constant,
        },
        Case {
            id: "secp256k1.scalar.inverse-safegcd",
            description: "public scalar inversion using pinned crypto-bigint safegcd",
            prepare: invert_safegcd,
        },
        Case {
            id: "secp256k1.experimental.inverse-encoded",
            description: "NONSTANDARD r||w verification; accepts either mathematical S sign",
            prepare: inverse_encoded,
        },
        Case {
            id: "secp256k1.experimental.explicit-r",
            description: "NONSTANDARD R33||s32 point-equation verification with low-S policy",
            prepare: explicit_r,
        },
        Case {
            id: "secp256k1.bip340.keygen",
            description: "constant-time normalized x-only public key from secret32",
            prepare: schnorr_keygen,
        },
        Case {
            id: "secp256k1.bip340.sign",
            description: "BIP340 raw-message signing including normalized key construction",
            prepare: schnorr_sign,
        },
        Case {
            id: "secp256k1.bip340.sign-context",
            description: "BIP340 raw-message signing with staged secret/public context",
            prepare: schnorr_sign_context,
        },
        Case {
            id: "secp256k1.bip340.verify",
            description: "BIP340 direct verification including even-Y key lift",
            prepare: schnorr_verify,
        },
        Case {
            id: "secp256k1.bip340.verify-parsed",
            description: "BIP340 verification with staged even-Y public point",
            prepare: schnorr_parsed,
        },
        Case {
            id: "secp256k1.bip340.verify-prepared",
            description: "BIP340 verification with staged 512-byte even-Y table",
            prepare: schnorr_prepared,
        },
        Case {
            id: "secp256k1.bip340.verify-midstate",
            description: "direct even-Y lift with staged fixed tagged-SHA256 midstate",
            prepare: schnorr_midstate,
        },
        Case {
            id: "secp256k1.bip340.verify-prepared-midstate",
            description: "canonical 512-byte table plus staged tagged-SHA256 midstate",
            prepare: schnorr_prepared_midstate,
        },
        Case {
            id: "secp256k1.bip340.verify-native",
            description: "BIP340 verification borrowing native even-Y affine table",
            prepare: schnorr_native,
        },
        Case {
            id: "secp256k1.bip340.verify-native-midstate",
            description: "native even-Y affine table plus fixed tagged-SHA256 midstate",
            prepare: schnorr_native_midstate,
        },
        Case {
            id: "secp256k1.bip340.prepare",
            description: "even-Y key lift and construct 512-byte verification table",
            prepare: schnorr_prepare,
        },
        Case {
            id: "secp256k1.bip340.prepare-native",
            description: "even-Y key lift and construct native affine verification table",
            prepare: schnorr_prepare_native,
        },
    ]
    .into_iter()
    .chain(pipeline::cases())
    .chain(fresh::cases())
    .chain(generator_wide::cases())
    .chain(simd4::cases())
    .collect()
}

struct SourceRow {
    secret: [u8; 32],
    key: [u8; 33],
    digest: [u8; 32],
    signature: [u8; 64],
    message: Vec<u8>,
    schnorr_key: [u8; 32],
    schnorr_signature: [u8; 64],
    auxiliary: [u8; 32],
    expected: bool,
}

fn valid_row(pattern: Pattern, index: usize) -> bool {
    match pattern {
        Pattern::Valid => true,
        Pattern::Invalid => false,
        Pattern::Mixed => index % 2 == 0,
    }
}

fn sources(params: &Params) -> Result<Vec<SourceRow>, String> {
    if params.batch == 0 || params.batch > 1024 {
        return Err("secp256k1 batch must be in 1..=1024".into());
    }
    if params.message_len > 1_048_576 {
        return Err("secp256k1 message exceeds 1 MiB fixture bound".into());
    }
    let mut rows = Vec::with_capacity(params.batch);
    for index in 0..params.batch {
        let key_index = if params.distinct { index as u64 } else { 0 };
        let mut seed = [0; 24];
        seed[..8].copy_from_slice(&params.seed.to_be_bytes());
        seed[8..16].copy_from_slice(&key_index.to_be_bytes());
        let secret = loop {
            let candidate = secp::sha256(&seed);
            if secp::EcdsaSigningKey::from_bytes(&candidate).is_ok() {
                break candidate;
            }
            seed[23] = seed[23].wrapping_add(1);
        };
        let key = secp::public_key(&secret).map_err(|e| e.to_string())?;
        let mut message = vec![0; params.message_len];
        let salt =
            secp::sha256(&[params.seed.to_be_bytes(), (index as u64).to_be_bytes()].concat());
        for (i, byte) in message.iter_mut().enumerate() {
            *byte = salt[i % 32].wrapping_add(i as u8);
        }
        let digest = secp::sha256(&message);
        let signature = secp::sign_prehash(&secret, &digest).map_err(|e| e.to_string())?;
        let schnorr_key = secp::schnorr_public_key(&secret).map_err(|e| e.to_string())?;
        let auxiliary = secp::sha256(&salt);
        let schnorr_signature =
            secp::schnorr_sign(&secret, &message, &auxiliary).map_err(|e| e.to_string())?;
        rows.push(SourceRow {
            secret,
            key,
            digest,
            signature,
            message,
            schnorr_key,
            schnorr_signature,
            auxiliary,
            expected: valid_row(params.pattern, index),
        });
    }
    Ok(rows)
}

fn prepare(params: &Params, kind: Kind) -> Result<Box<dyn Operation>, String> {
    let source = sources(params)?;
    let key_count = if params.distinct { params.batch } else { 1 };
    match kind {
        Kind::Keygen | Kind::SchnorrKeygen | Kind::ParseCompressed | Kind::ParseUncompressed => {
            let secrets = source.iter().map(|r| r.secret).collect();
            let keys = source.iter().map(|r| r.key).collect();
            let schnorr_keys = source.iter().map(|r| r.schnorr_key).collect();
            let uncompressed = source
                .iter()
                .map(|r| {
                    secp::EcdsaPublicKey::from_sec1(&r.key)
                        .unwrap()
                        .to_uncompressed()
                })
                .collect();
            Ok(Box::new(KeyOperation {
                kind,
                secrets,
                keys,
                schnorr_keys,
                uncompressed,
                outputs: vec![None; params.batch],
            }))
        }
        Kind::Sign | Kind::SignContext | Kind::SchnorrSign | Kind::SchnorrSignContext => {
            let contexts = if matches!(kind, Kind::SignContext) {
                source
                    .iter()
                    .take(key_count)
                    .map(|r| secp::EcdsaSigningKey::from_bytes(&r.secret).unwrap())
                    .collect()
            } else {
                Vec::new()
            };
            let schnorr_contexts = if matches!(kind, Kind::SchnorrSignContext) {
                source
                    .iter()
                    .take(key_count)
                    .map(|r| secp::SchnorrSigningKey::from_bytes(&r.secret).unwrap())
                    .collect()
            } else {
                Vec::new()
            };
            let rows = source
                .into_iter()
                .map(|r| SigningRow {
                    secret: r.secret,
                    digest: r.digest,
                    message: r.message,
                    auxiliary: r.auxiliary,
                    expected: if matches!(kind, Kind::SchnorrSign | Kind::SchnorrSignContext) {
                        r.schnorr_signature
                    } else {
                        r.signature
                    },
                })
                .collect();
            Ok(Box::new(SigningOperation {
                kind,
                rows,
                contexts,
                schnorr_contexts,
                outputs: vec![None; params.batch],
            }))
        }
        Kind::Invert | Kind::InvertConstant | Kind::InvertSafeGcd => {
            let mode = match kind {
                Kind::Invert => Inversion::VariableTime,
                Kind::InvertConstant => Inversion::ConstantTime,
                _ => Inversion::SafeGcd,
            };
            let scalars: Vec<[u8; 32]> = source
                .iter()
                .map(|r| r.signature[32..].try_into().unwrap())
                .collect();
            let expected = scalars
                .iter()
                .map(|s| secp::invert_public_scalar(s, Inversion::ConstantTime).unwrap())
                .collect();
            Ok(Box::new(InversionOperation {
                mode,
                scalars,
                expected,
                outputs: vec![None; params.batch],
            }))
        }
        Kind::SchnorrVerify
        | Kind::SchnorrParsed
        | Kind::SchnorrPrepared
        | Kind::SchnorrMidstate
        | Kind::SchnorrPreparedMidstate
        | Kind::SchnorrNative
        | Kind::SchnorrNativeMidstate
        | Kind::SchnorrPrepare
        | Kind::SchnorrPrepareNative => {
            let parsed = if matches!(kind, Kind::SchnorrParsed) {
                source
                    .iter()
                    .take(key_count)
                    .map(|r| secp::SchnorrPublicKey::from_bytes(&r.schnorr_key).unwrap())
                    .collect()
            } else {
                Vec::new()
            };
            let prepared = if matches!(kind, Kind::SchnorrPrepared | Kind::SchnorrPreparedMidstate)
            {
                source
                    .iter()
                    .take(key_count)
                    .map(|r| secp::PreparedSchnorrPublicKey::from_bytes(&r.schnorr_key).unwrap())
                    .collect()
            } else {
                Vec::new()
            };
            let native = if matches!(kind, Kind::SchnorrNative | Kind::SchnorrNativeMidstate) {
                source
                    .iter()
                    .take(key_count)
                    .map(|r| {
                        secp::NativePreparedSchnorrPublicKey::from_bytes(&r.schnorr_key).unwrap()
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let challenge = if matches!(
                kind,
                Kind::SchnorrMidstate | Kind::SchnorrPreparedMidstate | Kind::SchnorrNativeMidstate
            ) {
                Some(Box::new(secp::PreparedSchnorrChallenge::new()))
            } else {
                None
            };
            let rows = source
                .into_iter()
                .map(|r| {
                    let mut message = r.message;
                    // Empty is a valid BIP340 message; use a different nonempty
                    // message for negative rows instead of indexing an empty slice.
                    if !r.expected {
                        if message.is_empty() {
                            message.push(1);
                        } else {
                            message[0] ^= 1;
                        }
                    }
                    SchnorrRow {
                        key: r.schnorr_key,
                        message,
                        signature: r.schnorr_signature,
                        expected: r.expected,
                    }
                })
                .collect();
            Ok(Box::new(SchnorrOperation {
                kind,
                rows,
                parsed,
                prepared,
                native,
                challenge,
                outputs: vec![None; params.batch],
                newly_prepared: if matches!(kind, Kind::SchnorrPrepare) {
                    (0..params.batch).map(|_| None).collect()
                } else {
                    Vec::new()
                },
                newly_native: if matches!(kind, Kind::SchnorrPrepareNative) {
                    (0..params.batch).map(|_| None).collect()
                } else {
                    Vec::new()
                },
            }))
        }
        _ => {
            let parsed = if matches!(kind, Kind::VerifyParsed) {
                source
                    .iter()
                    .take(key_count)
                    .map(|r| secp::EcdsaPublicKey::from_sec1(&r.key).unwrap())
                    .collect()
            } else {
                Vec::new()
            };
            let prepared = if matches!(kind, Kind::VerifyPrepared | Kind::VerifyPreparedHint) {
                source
                    .iter()
                    .take(key_count)
                    .map(|r| secp::PreparedEcdsaPublicKey::from_sec1(&r.key).unwrap())
                    .collect()
            } else {
                Vec::new()
            };
            let native = if matches!(
                kind,
                Kind::VerifyNative
                    | Kind::VerifyNativeSafeGcd
                    | Kind::VerifyNativeHint
                    | Kind::VerifyNativeHintJacobian
                    | Kind::VerifyNativeHintJacobianWindow8
                    | Kind::VerifyNativeHintPoolControl
                    | Kind::VerifyNativeHintPool
            ) {
                source
                    .iter()
                    .take(key_count)
                    .map(|r| secp::NativePreparedEcdsaPublicKey::from_sec1(&r.key).unwrap())
                    .collect()
            } else {
                Vec::new()
            };
            // Both experiment arms retain exactly the same additional object.
            // Only the candidate reads it during verification; the control uses
            // the existing immutable linked constants without warming the pool.
            let constants = if matches!(
                kind,
                Kind::VerifyNativeHintPoolControl | Kind::VerifyNativeHintPool
            ) {
                Some(Box::new(secp::NativeEcdsaVerificationConstants::new()))
            } else {
                None
            };
            let mut rows = Vec::with_capacity(params.batch);
            let mut hints = Vec::new();
            let mut experimental = Vec::new();
            for (index, r) in source.into_iter().enumerate() {
                let signature = if matches!(kind, Kind::VerifyHighS) && index % 2 == 1 {
                    secp::Signature::from_bytes(&r.signature)
                        .unwrap()
                        .opposite_s()
                        .to_bytes()
                } else {
                    r.signature
                };
                if matches!(
                    kind,
                    Kind::VerifyHint
                        | Kind::VerifyPreparedHint
                        | Kind::VerifyNativeHint
                        | Kind::VerifyNativeHintJacobian
                        | Kind::VerifyNativeHintJacobianWindow8
                        | Kind::VerifyNativeHintPoolControl
                        | Kind::VerifyNativeHintPool
                ) {
                    hints.push(
                        secp::Signature::from_bytes(&signature)
                            .unwrap()
                            .inverse_hint()
                            .to_bytes(),
                    );
                }
                if matches!(kind, Kind::InverseEncoded) {
                    experimental.push(
                        secp::experimental::InverseEncodedSignature::from_standard(&signature)
                            .unwrap()
                            .to_bytes()
                            .to_vec(),
                    );
                }
                if matches!(kind, Kind::ExplicitR) {
                    experimental.push(
                        secp::experimental::ExplicitRSignature::from_standard(
                            &r.key, &r.digest, &signature, POLICY,
                        )
                        .unwrap()
                        .to_bytes()
                        .to_vec(),
                    );
                }
                let mut digest = r.digest;
                if !r.expected {
                    digest[0] ^= 1;
                }
                rows.push(EcdsaRow {
                    key: r.key,
                    digest,
                    signature,
                    expected: r.expected,
                });
            }
            Ok(Box::new(EcdsaOperation {
                kind,
                rows,
                parsed,
                prepared,
                native,
                constants,
                hints,
                experimental,
                outputs: vec![None; params.batch],
                newly_prepared: if matches!(kind, Kind::Prepare) {
                    (0..params.batch).map(|_| None).collect()
                } else {
                    Vec::new()
                },
                newly_native: if matches!(kind, Kind::PrepareNative) {
                    (0..params.batch).map(|_| None).collect()
                } else {
                    Vec::new()
                },
                workspace: if matches!(kind, Kind::Batch) {
                    Some(Box::new(secp::BatchWorkspace::<BATCH_CAPACITY>::default()))
                } else {
                    None
                },
                batch_output: if matches!(kind, Kind::Batch) {
                    vec![false; params.batch]
                } else {
                    Vec::new()
                },
            }))
        }
    }
}

fn checksum(result: Result<bool, Error>) -> u64 {
    match black_box(result) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => u64::MAX,
    }
}

fn context_index(count: usize, row: usize) -> usize {
    if count == 1 { 0 } else { row }
}

struct EcdsaRow {
    key: [u8; 33],
    digest: [u8; 32],
    signature: [u8; 64],
    expected: bool,
}
struct EcdsaOperation {
    kind: Kind,
    rows: Vec<EcdsaRow>,
    parsed: Vec<secp::EcdsaPublicKey>,
    prepared: Vec<secp::PreparedEcdsaPublicKey>,
    native: Vec<secp::NativePreparedEcdsaPublicKey>,
    constants: Option<Box<secp::NativeEcdsaVerificationConstants>>,
    hints: Vec<[u8; 32]>,
    experimental: Vec<Vec<u8>>,
    outputs: Vec<Option<Result<bool, Error>>>,
    newly_prepared: Vec<Option<secp::PreparedEcdsaPublicKey>>,
    newly_native: Vec<Option<secp::NativePreparedEcdsaPublicKey>>,
    workspace: Option<Box<secp::BatchWorkspace<BATCH_CAPACITY>>>,
    batch_output: Vec<bool>,
}

impl Operation for EcdsaOperation {
    fn operations_per_run(&self) -> usize {
        if matches!(self.kind, Kind::Batch) {
            self.rows.len()
        } else {
            1
        }
    }
    fn run(&mut self, iteration: u64) -> u64 {
        if matches!(self.kind, Kind::Batch) {
            // A bounded stack array avoids allocating a Vec of borrowed rows
            // during measurement. Every live slot is overwritten before use.
            let empty = secp::BatchItem {
                public_key: &[],
                digest: &[],
                signature: &[],
            };
            let mut items = [empty; BATCH_CAPACITY];
            let mut sum = 0u64;
            for (tile_index, rows) in self.rows.chunks(BATCH_CAPACITY).enumerate() {
                let offset = tile_index * BATCH_CAPACITY;
                for (slot, row) in items.iter_mut().zip(rows) {
                    *slot = secp::BatchItem {
                        public_key: black_box(&row.key),
                        digest: black_box(&row.digest),
                        signature: black_box(&row.signature),
                    };
                }
                let output = &mut self.batch_output[offset..offset + rows.len()];
                let result = secp::verify_batch_prehash(
                    black_box(&items[..rows.len()]),
                    POLICY,
                    self.workspace.as_mut().unwrap(),
                    black_box(&mut *output),
                );
                black_box(&result);
                for (i, &valid) in black_box(output).iter().enumerate() {
                    let verdict = result.map(|_| valid).map_err(|e| e.error);
                    self.outputs[offset + i] = Some(verdict);
                    sum = sum.wrapping_add(checksum(verdict));
                }
            }
            black_box(&self.batch_output);
            return sum;
        }
        let i = iteration as usize % self.rows.len();
        let row = &self.rows[i];
        let key = black_box(&row.key);
        let digest = black_box(&row.digest);
        let signature = black_box(&row.signature);
        if matches!(self.kind, Kind::Prepare) {
            self.newly_prepared[i] = Some(black_box(
                secp::PreparedEcdsaPublicKey::from_sec1(key).expect("fixture key"),
            ));
            return black_box(self.newly_prepared[i].as_ref().unwrap().table_bytes() as u64);
        }
        if matches!(self.kind, Kind::PrepareNative) {
            self.newly_native[i] = Some(black_box(
                secp::NativePreparedEcdsaPublicKey::from_sec1(key).expect("fixture key"),
            ));
            return black_box(self.newly_native[i].as_ref().unwrap().table_bytes() as u64);
        }
        let verdict = match self.kind {
            Kind::VerifyReference => secp::verify_prehash_reference(key, digest, signature, POLICY),
            Kind::VerifyParsed => self.parsed[context_index(self.parsed.len(), i)]
                .verify_prehash(digest, signature, POLICY),
            Kind::VerifyPrepared => self.prepared[context_index(self.prepared.len(), i)]
                .verify_prehash(digest, signature, POLICY),
            Kind::VerifyNative => self.native[context_index(self.native.len(), i)]
                .verify_prehash(digest, signature, POLICY),
            Kind::VerifyNativeSafeGcd => self.native[context_index(self.native.len(), i)]
                .verify_prehash_with_inversion(digest, signature, POLICY, Inversion::SafeGcd),
            Kind::VerifyHint => secp::verify_prehash_with_hint(
                key,
                digest,
                signature,
                black_box(&self.hints[i]),
                POLICY,
            ),
            Kind::VerifyPreparedHint => self.prepared[context_index(self.prepared.len(), i)]
                .verify_prehash_with_hint(digest, signature, black_box(&self.hints[i]), POLICY),
            Kind::VerifyNativeHint => self.native[context_index(self.native.len(), i)]
                .verify_prehash_with_hint(digest, signature, black_box(&self.hints[i]), POLICY),
            Kind::VerifyNativeHintJacobian => self.native[context_index(self.native.len(), i)]
                .verify_prehash_with_hint_jacobian(
                    digest,
                    signature,
                    black_box(&self.hints[i]),
                    POLICY,
                ),
            Kind::VerifyNativeHintJacobianWindow8 => self.native
                [context_index(self.native.len(), i)]
            .verify_prehash_with_hint_jacobian_window8(
                digest,
                signature,
                black_box(&self.hints[i]),
                POLICY,
            ),
            Kind::VerifyNativeHintPoolControl => self.native[context_index(self.native.len(), i)]
                .verify_prehash_with_hint(digest, signature, black_box(&self.hints[i]), POLICY),
            Kind::VerifyNativeHintPool => self.native[context_index(self.native.len(), i)]
                .verify_prehash_with_hint_and_constants(
                    digest,
                    signature,
                    black_box(&self.hints[i]),
                    POLICY,
                    black_box(self.constants.as_deref().expect("constant pool fixture")),
                ),
            Kind::VerifyConstantInverse => secp::verify_prehash_with_inversion(
                key,
                digest,
                signature,
                POLICY,
                Inversion::ConstantTime,
            ),
            Kind::VerifySafeGcd => secp::verify_prehash_with_inversion(
                key,
                digest,
                signature,
                POLICY,
                Inversion::SafeGcd,
            ),
            Kind::VerifyHighS => {
                secp::verify_prehash(key, digest, signature, LowSPolicy::AllowHighS)
            }
            Kind::InverseEncoded => secp::experimental::InverseEncodedSignature::from_bytes(
                black_box(&self.experimental[i]),
            )
            .and_then(|s| s.verify_prehash(key, digest)),
            Kind::ExplicitR => {
                secp::experimental::ExplicitRSignature::from_bytes(black_box(&self.experimental[i]))
                    .and_then(|s| s.verify_prehash(key, digest, POLICY))
            }
            _ => secp::verify_prehash(key, digest, signature, POLICY),
        };
        self.outputs[i] = Some(black_box(verdict));
        checksum(verdict)
    }
    fn check(&mut self) -> Result<(), String> {
        for (i, row) in self.rows.iter().enumerate() {
            let output = if matches!(self.kind, Kind::Prepare) {
                self.newly_prepared[i]
                    .as_ref()
                    .ok_or_else(|| format!("ECDSA preparation row {i} did not run"))?
                    .verify_prehash(&row.digest, &row.signature, POLICY)
            } else if matches!(self.kind, Kind::PrepareNative) {
                self.newly_native[i]
                    .as_ref()
                    .ok_or_else(|| format!("ECDSA native preparation row {i} did not run"))?
                    .verify_prehash(&row.digest, &row.signature, POLICY)
            } else {
                self.outputs[i].ok_or_else(|| format!("ECDSA row {i} did not run"))?
            };
            if output != Ok(row.expected) {
                return Err(format!(
                    "ECDSA row {i}: {output:?}, expected {}",
                    row.expected
                ));
            }
        }
        Ok(())
    }
}

struct SigningRow {
    secret: [u8; 32],
    digest: [u8; 32],
    message: Vec<u8>,
    auxiliary: [u8; 32],
    expected: [u8; 64],
}
struct SigningOperation {
    kind: Kind,
    rows: Vec<SigningRow>,
    contexts: Vec<secp::EcdsaSigningKey>,
    schnorr_contexts: Vec<secp::SchnorrSigningKey>,
    outputs: Vec<Option<Result<[u8; 64], Error>>>,
}
impl Operation for SigningOperation {
    fn run(&mut self, iteration: u64) -> u64 {
        let i = iteration as usize % self.rows.len();
        let row = black_box(&self.rows[i]);
        let output = match self.kind {
            Kind::SignContext => {
                self.contexts[context_index(self.contexts.len(), i)].sign_prehash(&row.digest)
            }
            Kind::SchnorrSign => secp::schnorr_sign(&row.secret, &row.message, &row.auxiliary),
            Kind::SchnorrSignContext => self.schnorr_contexts
                [context_index(self.schnorr_contexts.len(), i)]
            .sign(&row.message, &row.auxiliary),
            _ => secp::sign_prehash(&row.secret, &row.digest),
        };
        self.outputs[i] = Some(black_box(output));
        output
            .map(|bytes| u64::from_le_bytes(bytes[..8].try_into().unwrap()))
            .unwrap_or(u64::MAX)
    }
    fn check(&mut self) -> Result<(), String> {
        for (i, row) in self.rows.iter().enumerate() {
            if self.outputs[i] != Some(Ok(row.expected)) {
                return Err(format!(
                    "signature row {i} mismatched exact deterministic output"
                ));
            }
        }
        Ok(())
    }
}

struct InversionOperation {
    mode: Inversion,
    scalars: Vec<[u8; 32]>,
    expected: Vec<[u8; 32]>,
    outputs: Vec<Option<Result<[u8; 32], Error>>>,
}
impl Operation for InversionOperation {
    fn run(&mut self, iteration: u64) -> u64 {
        let i = iteration as usize % self.scalars.len();
        let output = secp::invert_public_scalar(black_box(&self.scalars[i]), self.mode);
        self.outputs[i] = Some(black_box(output));
        output
            .map(|bytes| u64::from_le_bytes(bytes[..8].try_into().unwrap()))
            .unwrap_or(u64::MAX)
    }
    fn check(&mut self) -> Result<(), String> {
        for (i, expected) in self.expected.iter().enumerate() {
            if self.outputs[i] != Some(Ok(*expected)) {
                return Err(format!(
                    "public scalar inverse row {i} mismatched fixed-chain control"
                ));
            }
        }
        Ok(())
    }
}

struct KeyOperation {
    kind: Kind,
    secrets: Vec<[u8; 32]>,
    keys: Vec<[u8; 33]>,
    schnorr_keys: Vec<[u8; 32]>,
    uncompressed: Vec<[u8; 65]>,
    outputs: Vec<Option<Result<[u8; 33], Error>>>,
}
impl Operation for KeyOperation {
    fn run(&mut self, iteration: u64) -> u64 {
        let i = iteration as usize % self.keys.len();
        let output = match self.kind {
            Kind::SchnorrKeygen => {
                secp::schnorr_public_key(black_box(&self.secrets[i])).map(|key| {
                    let mut out = [0; 33];
                    out[1..].copy_from_slice(black_box(&key));
                    out
                })
            }
            Kind::ParseCompressed => secp::EcdsaPublicKey::from_sec1(black_box(&self.keys[i]))
                .map(|key| key.to_compressed()),
            Kind::ParseUncompressed => {
                secp::EcdsaPublicKey::from_sec1(black_box(&self.uncompressed[i]))
                    .map(|key| key.to_compressed())
            }
            _ => secp::public_key(black_box(&self.secrets[i])),
        };
        self.outputs[i] = Some(black_box(output));
        output
            .map(|key| u64::from_le_bytes(key[1..9].try_into().unwrap()))
            .unwrap_or(u64::MAX)
    }
    fn check(&mut self) -> Result<(), String> {
        for i in 0..self.keys.len() {
            let expected = if matches!(self.kind, Kind::SchnorrKeygen) {
                let mut key = [0; 33];
                key[1..].copy_from_slice(&self.schnorr_keys[i]);
                key
            } else {
                self.keys[i]
            };
            if self.outputs[i] != Some(Ok(expected)) {
                return Err(format!(
                    "key operation row {i} mismatched validated fixture"
                ));
            }
        }
        Ok(())
    }
}

struct SchnorrRow {
    key: [u8; 32],
    message: Vec<u8>,
    signature: [u8; 64],
    expected: bool,
}
struct SchnorrOperation {
    kind: Kind,
    rows: Vec<SchnorrRow>,
    parsed: Vec<secp::SchnorrPublicKey>,
    prepared: Vec<secp::PreparedSchnorrPublicKey>,
    native: Vec<secp::NativePreparedSchnorrPublicKey>,
    challenge: Option<Box<secp::PreparedSchnorrChallenge>>,
    outputs: Vec<Option<Result<bool, Error>>>,
    newly_prepared: Vec<Option<secp::PreparedSchnorrPublicKey>>,
    newly_native: Vec<Option<secp::NativePreparedSchnorrPublicKey>>,
}
impl Operation for SchnorrOperation {
    fn run(&mut self, iteration: u64) -> u64 {
        let i = iteration as usize % self.rows.len();
        let row = black_box(&self.rows[i]);
        if matches!(self.kind, Kind::SchnorrPrepare) {
            self.newly_prepared[i] = Some(black_box(
                secp::PreparedSchnorrPublicKey::from_bytes(&row.key).expect("fixture key"),
            ));
            return black_box(self.newly_prepared[i].as_ref().unwrap().table_bytes() as u64);
        }
        if matches!(self.kind, Kind::SchnorrPrepareNative) {
            self.newly_native[i] = Some(black_box(
                secp::NativePreparedSchnorrPublicKey::from_bytes(&row.key).expect("fixture key"),
            ));
            return black_box(self.newly_native[i].as_ref().unwrap().table_bytes() as u64);
        }
        let output = match self.kind {
            Kind::SchnorrParsed => self.parsed[context_index(self.parsed.len(), i)]
                .verify(&row.message, &row.signature),
            Kind::SchnorrPrepared => self.prepared[context_index(self.prepared.len(), i)]
                .verify(&row.message, &row.signature),
            Kind::SchnorrMidstate => secp::schnorr_verify_with_challenge(
                &row.key,
                &row.message,
                &row.signature,
                black_box(self.challenge.as_ref().unwrap()),
            ),
            Kind::SchnorrPreparedMidstate => self.prepared[context_index(self.prepared.len(), i)]
                .verify_with_challenge(
                    &row.message,
                    &row.signature,
                    black_box(self.challenge.as_ref().unwrap()),
                ),
            Kind::SchnorrNative => self.native[context_index(self.native.len(), i)]
                .verify(&row.message, &row.signature),
            Kind::SchnorrNativeMidstate => self.native[context_index(self.native.len(), i)]
                .verify_with_challenge(
                    &row.message,
                    &row.signature,
                    black_box(self.challenge.as_ref().unwrap()),
                ),
            _ => secp::schnorr_verify(&row.key, &row.message, &row.signature),
        };
        self.outputs[i] = Some(black_box(output));
        checksum(output)
    }
    fn check(&mut self) -> Result<(), String> {
        for (i, row) in self.rows.iter().enumerate() {
            let output = if matches!(self.kind, Kind::SchnorrPrepare) {
                self.newly_prepared[i]
                    .as_ref()
                    .ok_or_else(|| format!("BIP340 preparation row {i} did not run"))?
                    .verify(&row.message, &row.signature)
            } else if matches!(self.kind, Kind::SchnorrPrepareNative) {
                self.newly_native[i]
                    .as_ref()
                    .ok_or_else(|| format!("BIP340 native preparation row {i} did not run"))?
                    .verify(&row.message, &row.signature)
            } else {
                self.outputs[i].ok_or_else(|| format!("BIP340 row {i} did not run"))?
            };
            if output != Ok(row.expected) {
                return Err(format!(
                    "BIP340 row {i}: {output:?}, expected {}",
                    row.expected
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constant_pool_arms_verify_one_hundred_complete_records_once() {
        let arms: Vec<_> = cases()
            .into_iter()
            .filter(|c| c.id.len() == 48 && c.id.contains("-hint-pool-"))
            .collect();
        assert_eq!(arms.len(), 2);
        assert_eq!(
            arms[0].id.len(),
            arms[1].id.len(),
            "matched setup Wire string sizes"
        );
        for (message_len, distinct) in [(0, false), (256, false), (256, true)] {
            for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                let params = Params {
                    message_len,
                    batch: 100,
                    seed: 53,
                    pattern,
                    distinct,
                };
                let control = verify_native_hint_pool_control(&params).unwrap();
                let candidate = verify_native_hint_pool(&params).unwrap();
                assert_eq!(control.operations_per_run(), 1);
                assert_eq!(candidate.operations_per_run(), 1);
                let mut arms = [control, candidate];
                let mut checksums = [0u64; 2];
                for (arm, operation) in arms.iter_mut().enumerate() {
                    for index in 0..100 {
                        checksums[arm] = checksums[arm].wrapping_add(operation.run(index));
                    }
                    operation.check().unwrap();
                }
                assert_eq!(checksums[0], checksums[1]);
            }
        }
    }

    #[test]
    fn all_cases_check_full_outputs_for_valid_invalid_mixed_and_key_reuse() {
        for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
            for distinct in [false, true] {
                for case in cases() {
                    let params = Params {
                        message_len: 17,
                        batch: 4,
                        seed: 73,
                        pattern,
                        distinct,
                    };
                    let mut op = (case.prepare)(&params).unwrap();
                    for i in 0..params.batch / op.operations_per_run() {
                        black_box(op.run(i as u64));
                    }
                    op.check().unwrap_or_else(|e| {
                        panic!("{} {pattern:?} distinct={distinct}: {e}", case.id)
                    });
                }
            }
        }
    }
    #[test]
    fn empty_messages_and_repeated_runs_preserve_all_verdicts() {
        for case in cases() {
            let params = Params {
                message_len: 0,
                batch: 2,
                seed: 9,
                pattern: Pattern::Mixed,
                distinct: true,
            };
            let mut op = (case.prepare)(&params).unwrap();
            for _ in 0..2 {
                for i in 0..params.batch / op.operations_per_run() {
                    black_box(op.run(i as u64));
                }
                op.check().unwrap_or_else(|e| panic!("{}: {e}", case.id));
            }
        }
    }
    #[test]
    fn five_hundred_records_are_checked_once_across_four_bounded_tiles() {
        let case = cases()
            .into_iter()
            .find(|case| case.id == "secp256k1.ecdsa.batch-inverse")
            .unwrap();
        let params = Params {
            message_len: 32,
            batch: 500,
            seed: 53,
            pattern: Pattern::Mixed,
            distinct: true,
        };
        let mut op = (case.prepare)(&params).unwrap();
        assert_eq!(op.operations_per_run(), 500);
        for _ in 0..2 {
            assert_eq!(op.run(0), 250);
            op.check().unwrap();
        }
    }
    #[test]
    fn one_hundred_jacobian_verifications_match_controls_with_one_or_many_signers() {
        for distinct in [false, true] {
            let params = Params {
                message_len: 256,
                batch: 100,
                seed: 91,
                pattern: Pattern::Mixed,
                distinct,
            };
            let fixture = sources(&params).unwrap();
            assert_ne!(fixture[0].digest, fixture[1].digest);
            assert_ne!(fixture[0].signature, fixture[1].signature);
            assert_eq!(fixture[0].key == fixture[1].key, !distinct);
            for kind in [
                Kind::VerifyNativeHint,
                Kind::VerifyNativeHintJacobian,
                Kind::VerifyNativeHintJacobianWindow8,
            ] {
                let mut operation = prepare(&params, kind).unwrap();
                assert_eq!(operation.operations_per_run(), 1);
                for call in 0..2 {
                    let mut accepted = 0;
                    for row in 0..100 {
                        accepted += operation.run(call * 100 + row);
                    }
                    assert_eq!(accepted, 50);
                    operation.check().unwrap();
                }
            }
        }
    }
}
