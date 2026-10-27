//! Exact parallel Horner reconstruction using untrusted affine checkpoints.
//! The original radix certificate and Fiat--Shamir seed are unchanged. Every
//! additional point is checked and every recurrence is verified, without a
//! probabilistic substitute for the original reconstruction.

use super::*;
use k256::{PublicSimdAffine, PublicSimdPoint, PublicSimdPoint4};

pub const fn proof_bytes(params: Params) -> usize {
    let count = params.columns() - 2;
    params.proof_bytes() + 64 * count + count.div_ceil(8)
}

fn encode(points: &[AffinePoint], output: &mut [u8]) {
    output.fill(0);
    for (i, point) in points.iter().enumerate() {
        if bool::from(point.is_identity()) {
            output[64 * points.len() + i / 8] |= 1 << (i % 8);
        } else {
            let encoded = point.to_encoded_point(false);
            output[64 * i..64 * i + 32].copy_from_slice(encoded.x().unwrap());
            output[64 * i + 32..64 * i + 64].copy_from_slice(encoded.y().unwrap());
        }
    }
}

fn decode(input: &[u8], points: &mut [AffinePoint]) -> Result<(), Error> {
    let count = points.len();
    if input.len() != 64 * count + count.div_ceil(8) {
        return Err(Error::ProofLength);
    }
    if count % 8 != 0 && input[input.len() - 1] >> (count % 8) != 0 {
        return Err(Error::ProofPoint(params_error_index(count)));
    }
    for (i, point) in points.iter_mut().enumerate() {
        let bytes = &input[64 * i..64 * i + 64];
        if input[64 * count + i / 8] & (1 << (i % 8)) != 0 {
            if bytes.iter().any(|&b| b != 0) {
                return Err(Error::ProofPoint(params_error_index(i)));
            }
            *point = AffinePoint::IDENTITY;
        } else {
            let mut sec1 = [4; 65];
            sec1[1..].copy_from_slice(bytes);
            *point = *PublicKey::from_sec1_bytes(&sec1)
                .map_err(|_| Error::ProofPoint(params_error_index(i)))?
                .as_affine();
        }
    }
    Ok(())
}

const fn params_error_index(i: usize) -> usize {
    MAX_COLUMNS + i
}

/// Append deterministic checkpoints to an existing canonical column proof.
/// This does not assert validity: the verifier independently checks every
/// recurrence, the terminal identity and the original randomized relation.
pub fn extend(params: Params, prefix: &[u8], suffix: &mut [u8]) -> Result<(), Error> {
    if suffix.len() != proof_bytes(params) - params.proof_bytes() {
        return Err(Error::ProofLength);
    }
    let mut columns = [Term::ZERO; MAX_COLUMNS];
    decode_columns(params, prefix, &mut columns)?;
    let mut saved = [PublicSimdPoint::IDENTITY; MAX_COLUMNS];
    let last = params.columns() - 1;
    let mut point =
        PublicSimdPoint::from_affine(&PublicSimdAffine::from_affine(&columns[last].point), false);
    for j in (1..last).rev() {
        for _ in 0..params.digit_bits() {
            point = point.double();
        }
        point = PublicSimdPoint4::from_points(&[
            point,
            PublicSimdPoint::IDENTITY,
            PublicSimdPoint::IDENTITY,
            PublicSimdPoint::IDENTITY,
        ])
        .add_affine(
            &[
                PublicSimdAffine::from_affine(&columns[j].point),
                PublicSimdAffine::IDENTITY,
                PublicSimdAffine::IDENTITY,
                PublicSimdAffine::IDENTITY,
            ],
            0,
        )
        .to_points()[0];
        saved[j - 1] = point;
    }
    let affine = PublicSimdPoint::batch_to_affine(&saved);
    encode(&affine[..last - 1], suffix);
    Ok(())
}

fn reconstruct(params: Params, columns: &[Term], saved: &[AffinePoint]) -> bool {
    let last = params.columns() - 1;
    for first in (0..last).step_by(4) {
        let lanes = (last - first).min(4);
        let mut initial = [PublicSimdPoint::IDENTITY; 4];
        let mut additions = [PublicSimdAffine::IDENTITY; 4];
        let mut expected = [PublicSimdAffine::IDENTITY; 4];
        for lane in 0..lanes {
            let j = first + lane;
            let next = if j + 1 == last {
                &columns[last].point
            } else {
                &saved[j]
            };
            initial[lane] =
                PublicSimdPoint::from_affine(&PublicSimdAffine::from_affine(next), false);
            additions[lane] = PublicSimdAffine::from_affine(&columns[j].point);
            if j > 0 {
                expected[lane] = PublicSimdAffine::from_affine(&saved[j - 1]);
            }
        }
        let mut result = PublicSimdPoint4::from_points(&initial);
        for _ in 0..params.digit_bits() {
            result = result.double();
        }
        let result = result.add_affine(&additions, 0).add_affine(&expected, 15);
        if result.to_points()[..lanes].iter().any(|p| !p.is_identity()) {
            return false;
        }
    }
    true
}

/// Verify the full original statement and all exact checkpoint recurrences.
pub fn verify(
    items: &[schnorr_hints::HintedItem<'_>],
    params: Params,
    proof: &[u8],
    workspace: &mut RadixWorkspace<'_>,
    window: Window,
) -> Result<bool, Error> {
    if proof.len() != proof_bytes(params) {
        return Err(Error::ProofLength);
    }
    let (prefix, suffix) = proof.split_at(params.proof_bytes());
    let transcript = prepare(items, params, workspace, window)?;
    let count = 2 * items.len() + 1;
    decode_columns(params, prefix, &mut workspace.checks[count..])?;
    let mut saved = [AffinePoint::IDENTITY; MAX_COLUMNS];
    decode(suffix, &mut saved[..params.columns() - 2])?;
    if !reconstruct(params, &workspace.checks[count..], &saved) {
        return Ok(false);
    }
    super::grouping::relation_grouped(
        items,
        params,
        &workspace.terms[..count],
        &transcript,
        prefix,
        workspace.checks,
        &mut workspace.msm,
        window,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use k256::ProjectivePoint;
    use std::{vec, vec::Vec};

    fn encoded(params: Params, columns: &[Term]) -> Vec<u8> {
        let mut out = vec![0; params.proof_bytes()];
        for (i, p) in columns[..params.columns()].iter().enumerate() {
            encode_affine(i, &p.point, params, &mut out);
        }
        out
    }

    #[test]
    fn identities_cancellations_and_canonical_suffix_are_exact() {
        for b in [8, 12, 16, 19, 20, 24, 26, 32] {
            let params = Params::new(b, 128).unwrap();
            let mut columns = [Term::ZERO; MAX_COLUMNS];
            let mut suffix = vec![0; proof_bytes(params) - params.proof_bytes()];
            for case in 0..4 {
                columns.fill(Term::ZERO);
                if case == 1 || case == 2 {
                    let power = if case == 1 {
                        usize::from(b)
                    } else {
                        usize::from(b) * (params.columns() - 1)
                    };
                    let mut g = ProjectivePoint::GENERATOR;
                    for _ in 0..power {
                        g = g.double();
                    }
                    columns[0].point = (-g).to_affine();
                    columns[if case == 1 { 1 } else { params.columns() - 1 }].point =
                        AffinePoint::GENERATOR;
                } else if case == 3 {
                    columns[0].point = AffinePoint::GENERATOR;
                }
                extend(params, &encoded(params, &columns), &mut suffix).unwrap();
                let mut saved = [AffinePoint::IDENTITY; MAX_COLUMNS];
                decode(&suffix, &mut saved[..params.columns() - 2]).unwrap();
                assert_eq!(reconstruct(params, &columns, &saved), case != 3);
                if case == 0 {
                    let mut bad = suffix.clone();
                    bad[0] = 1;
                    assert!(decode(&bad, &mut saved[..params.columns() - 2]).is_err());
                    if (params.columns() - 2) % 8 != 0 {
                        let mut bad = suffix.clone();
                        *bad.last_mut().unwrap() |= 128;
                        assert!(decode(&bad, &mut saved[..params.columns() - 2]).is_err());
                    }
                }
            }
        }
    }

    #[test]
    fn checkpoint_bitmap_spare_bits_are_canonical_for_every_supported_width() {
        for b in 8..=32 {
            let params = Params::new(b, 128).unwrap();
            let count = params.columns() - 2;
            let points = vec![AffinePoint::IDENTITY; count];
            let mut suffix = vec![0; proof_bytes(params) - params.proof_bytes()];
            encode(&points, &mut suffix);
            let mut decoded = vec![AffinePoint::GENERATOR; count];
            decode(&suffix, &mut decoded).unwrap();
            assert_eq!(points, decoded);
            if count % 8 != 0 {
                for bit in count % 8..8 {
                    let mut bad = suffix.clone();
                    *bad.last_mut().unwrap() |= 1 << bit;
                    assert!(decode(&bad, &mut decoded).is_err());
                }
            }
        }
    }
}
