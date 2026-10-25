//! Classical independent-weight aggregate control for modified ECDSA*.
//! The wire format is compressed SEC1 R33 || s32, distinct from standard compact
//! r32 || s32 and recoverable ECDSA. This module does not implement HSS-rand.
//! Every scalar/point is public; variable-time MSM must never process secrets.
use crate::{BatchReport, Coefficients, CryptoRng, MAX_BATCH, RngCore, Workspace, msm, tagged};
use k256::elliptic_curve::{PrimeField, bigint::U256, group::Group, ops::Reduce, scalar::IsHigh};
use k256::sha2::Digest;
use k256::{ProjectivePoint, PublicKey, Scalar};
use msm::{Algorithm, Term};

#[derive(Clone, Copy)]
pub struct Item<'a> {
    pub public_key: &'a [u8],
    pub digest: &'a [u8],
    pub signature: &'a [u8],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LowSPolicy {
    AllowHighS,
    RequireLowS,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    BatchSize,
    Workspace,
    PublicKey(usize),
    Digest(usize),
    Signature(usize),
    Randomness,
    Sampling,
}

fn validate_shape(items: &[Item<'_>]) -> Result<(), Error> {
    if items.is_empty() || items.len() > MAX_BATCH {
        return Err(Error::BatchSize);
    }
    for (i, item) in items.iter().enumerate() {
        if !matches!(
            (item.public_key.len(), item.public_key.first()),
            (33, Some(2 | 3)) | (65, Some(4))
        ) {
            return Err(Error::PublicKey(i));
        }
        if item.digest.len() != 32 {
            return Err(Error::Digest(i));
        }
        if item.signature.len() != 65 || !matches!(item.signature[0], 2 | 3) {
            return Err(Error::Signature(i));
        }
    }
    Ok(())
}

fn hash_validated_transcript(items: &[Item<'_>], policy: LowSPolicy) -> [u8; 32] {
    let mut hash = tagged(b"newstack/ECDSA-explicit-R/batch-transcript/v1");
    hash.update((items.len() as u32).to_le_bytes());
    hash.update([u8::from(policy == LowSPolicy::RequireLowS)]);
    for item in items {
        // Length-tagged canonical SEC1 Q33/Q65, digest32, R33||s32.
        hash.update([item.public_key.len() as u8]);
        hash.update(item.public_key);
        hash.update(item.digest);
        hash.update(item.signature);
    }
    hash.finalize().into()
}

pub fn transcript_hash(items: &[Item<'_>], policy: LowSPolicy) -> Result<[u8; 32], Error> {
    validate_shape(items)?;
    Ok(hash_validated_transcript(items, policy))
}

fn prepare(
    items: &[Item<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    policy: LowSPolicy,
) -> Result<([u8; 32], bool), Error> {
    validate_shape(items)?;
    let terms = 2 * items.len() + 1;
    if workspace.terms.len() < terms || !workspace.msm.supports(terms, algorithm) {
        return Err(Error::Workspace);
    }
    let transcript = hash_validated_transcript(items, policy);
    let mut policy_valid = true;
    for (i, item) in items.iter().enumerate() {
        let q = PublicKey::from_sec1_bytes(item.public_key).map_err(|_| Error::PublicKey(i))?;
        let r_point =
            PublicKey::from_sec1_bytes(&item.signature[..33]).map_err(|_| Error::Signature(i))?;
        // The full canonical x can exceed n. Keep its reduction relation; do
        // not assume the signature's scalar r equals the field x byte string.
        let x: &[u8; 32] = item.signature[1..33].try_into().unwrap();
        let r = <Scalar as Reduce<U256>>::reduce_bytes(x.into());
        let s_bytes: [u8; 32] = item.signature[33..].try_into().unwrap();
        let s =
            Option::<Scalar>::from(Scalar::from_repr(s_bytes.into())).ok_or(Error::Signature(i))?;
        if bool::from(r.is_zero()) || bool::from(s.is_zero()) {
            return Err(Error::Signature(i));
        }
        policy_valid &= policy == LowSPolicy::AllowHighS || !bool::from(s.is_high());
        workspace.terms[2 * i] = Term {
            point: r_point.to_projective(),
            scalar: s,
        };
        workspace.terms[2 * i + 1] = Term {
            point: q.to_projective(),
            scalar: r,
        };
    }
    Ok((transcript, policy_valid))
}

fn aggregate(
    items: &[Item<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    seed: &[u8; 32],
) -> Result<bool, Error> {
    let mut coefficients = Coefficients::new(seed);
    let mut generator = Scalar::ZERO;
    for (i, item) in items.iter().enumerate() {
        // Independent full-field nonzero randomizers for every equation. This
        // classical control deliberately does not halve or correlate weights.
        let a = coefficients.next().map_err(|_| Error::Sampling)?;
        let digest: &[u8; 32] = item.digest.try_into().unwrap();
        let z = <Scalar as Reduce<U256>>::reduce_bytes(digest.into());
        workspace.terms[2 * i].scalar *= a;
        workspace.terms[2 * i + 1].scalar *= -a;
        generator -= a * z;
    }
    workspace.terms[2 * items.len()] = Term {
        point: ProjectivePoint::GENERATOR,
        scalar: generator,
    };
    let result = msm::weighted_msm_vartime(
        &workspace.terms[..2 * items.len() + 1],
        &mut workspace.msm,
        algorithm,
    )
    .map_err(|_| Error::Workspace)?;
    Ok(bool::from(result.is_identity()))
}

/// Classical modified-ECDSA* aggregate equation with transcript-CSPRNG weights.
/// Deterministic coefficient derivation here is an experimental policy requiring
/// review; BIP340's normative derivation does not standardize ECDSA* batching.
pub fn verify_batch(
    items: &[Item<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    policy: LowSPolicy,
) -> Result<bool, Error> {
    let (seed, policy_valid) = prepare(items, workspace, algorithm, policy)?;
    if !policy_valid {
        return Ok(false);
    }
    aggregate(items, workspace, algorithm, &seed)
}

/// Fresh caller-CSPRNG independent weights after complete strict parsing and
/// transcript commitment. Every randomizer is sampled uniformly in 1..n-1.
pub fn verify_batch_randomized<R: CryptoRng + RngCore>(
    items: &[Item<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    policy: LowSPolicy,
    rng: &mut R,
) -> Result<bool, Error> {
    let (transcript, policy_valid) = prepare(items, workspace, algorithm, policy)?;
    if !policy_valid {
        return Ok(false);
    }
    let mut entropy = [0; 32];
    rng.try_fill_bytes(&mut entropy)
        .map_err(|_| Error::Randomness)?;
    let seed = tagged(b"newstack/ECDSA-explicit-R/batch-coefficients/randomized/v1")
        .chain_update(transcript)
        .chain_update(entropy)
        .finalize();
    aggregate(items, workspace, algorithm, &seed.into())
}

/// Exact individual equation control for a validated nonstandard R||s record.
/// It samples no coefficient; a1=1 is safe for a single prime-order equation.
pub fn verify_single(
    item: Item<'_>,
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    policy: LowSPolicy,
) -> Result<bool, Error> {
    let (_, policy_valid) = prepare(core::slice::from_ref(&item), workspace, algorithm, policy)?;
    if !policy_valid {
        return Ok(false);
    }
    let digest: &[u8; 32] = item.digest.try_into().unwrap();
    workspace.terms[1].scalar = -workspace.terms[1].scalar;
    workspace.terms[2] = Term {
        point: ProjectivePoint::GENERATOR,
        scalar: -<Scalar as Reduce<U256>>::reduce_bytes(digest.into()),
    };
    let result = msm::weighted_msm_vartime(&workspace.terms[..3], &mut workspace.msm, algorithm)
        .map_err(|_| Error::Workspace)?;
    Ok(bool::from(result.is_identity()))
}

fn identify_after_aggregate(
    items: &[Item<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    policy: LowSPolicy,
    verdicts: &mut [bool],
    result: Result<bool, Error>,
) -> Result<BatchReport, Error> {
    match result {
        Ok(true) => {
            verdicts[..items.len()].fill(true);
            Ok(BatchReport {
                aggregate_accepted: true,
                aggregate_attempts: 1,
                individual_checks: 0,
                invalid: 0,
            })
        }
        Ok(false) | Err(Error::PublicKey(_) | Error::Digest(_) | Error::Signature(_)) => {
            let mut invalid = 0;
            for (i, item) in items.iter().enumerate() {
                verdicts[i] = match verify_single(*item, workspace, algorithm, policy) {
                    Ok(valid) => valid,
                    Err(Error::PublicKey(_) | Error::Digest(_) | Error::Signature(_)) => false,
                    Err(error) => return Err(error),
                };
                invalid += usize::from(!verdicts[i]);
            }
            Ok(BatchReport {
                aggregate_accepted: false,
                aggregate_attempts: 1,
                individual_checks: items.len(),
                invalid,
            })
        }
        Err(error) => Err(error),
    }
}

/// Complete failed-batch identification, bounded by one aggregate plus N exact
/// single checks. On Err, disregard output. Aggregate success is probabilistic.
pub fn verify_batch_with_fallback(
    items: &[Item<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    policy: LowSPolicy,
    verdicts: &mut [bool],
) -> Result<BatchReport, Error> {
    if verdicts.len() < items.len() {
        return Err(Error::Workspace);
    }
    let result = verify_batch(items, workspace, algorithm, policy);
    identify_after_aggregate(items, workspace, algorithm, policy, verdicts, result)
}

pub fn verify_batch_randomized_with_fallback<R: CryptoRng + RngCore>(
    items: &[Item<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    policy: LowSPolicy,
    rng: &mut R,
    verdicts: &mut [bool],
) -> Result<BatchReport, Error> {
    if verdicts.len() < items.len() {
        return Err(Error::Workspace);
    }
    let result = verify_batch_randomized(items, workspace, algorithm, policy, rng);
    identify_after_aggregate(items, workspace, algorithm, policy, verdicts, result)
}
