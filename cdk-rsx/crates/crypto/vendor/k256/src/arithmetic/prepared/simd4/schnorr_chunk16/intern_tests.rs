use super::*;
use crate::{ProjectivePoint, Scalar};
use elliptic_curve::group::Group;

fn equation(public: AffinePoint, index: usize, valid: bool) -> PublicSchnorrSimdEquation {
    let s = Scalar::from(index as u64 + 17);
    let challenge = Scalar::from(index as u64 + 3);
    let sum = ProjectivePoint::GENERATOR * s - ProjectivePoint::from(public) * challenge;
    PublicSchnorrSimdEquation {
        public,
        s,
        challenge,
        nonce: if valid {
            sum
        } else {
            sum + ProjectivePoint::GENERATOR
        }
        .to_affine(),
    }
}

fn oracle(equation: &PublicSchnorrSimdEquation) -> bool {
    !bool::from(equation.public.is_identity())
        && !bool::from(equation.nonce.is_identity())
        && ProjectivePoint::GENERATOR * equation.s
            - ProjectivePoint::from(equation.public) * equation.challenge
            == ProjectivePoint::from(equation.nonce)
}

fn check(
    equations: &[PublicSchnorrSimdEquation],
    unique: usize,
    workspace: &mut PublicSchnorrChunkWorkspace,
) {
    let mut reference = PublicSchnorrChunkWorkspace::default();
    let mut actual = [true; 19];
    let mut control = [true; 19];
    assert!(workspace.verify_fresh_g12(equations, &mut actual));
    assert!(reference.verify_fresh_g12_reference(equations, &mut control));
    assert_eq!(actual, control);
    for (i, equation) in equations.iter().enumerate() {
        assert_eq!(actual[i], oracle(equation));
    }
    assert!(actual[equations.len()..].iter().all(|value| *value));
    if !equations.is_empty() {
        assert!(workspace.tables.table(unique - 1).is_some());
        assert!(workspace.tables.table(unique).is_none());
        assert!(reference.tables.table(equations.len() - 1).is_some());
    }
}

#[test]
fn repeated_tables_preserve_independent_verdicts_and_arbitrary_key_parities() {
    let mut workspace = PublicSchnorrChunkWorkspace::default();
    let g = AffinePoint::GENERATOR;
    let same: [PublicSchnorrSimdEquation; 16] =
        core::array::from_fn(|i| equation(g, i, i % 5 != 0));
    check(&same, 1, &mut workspace);
    let opposite: [PublicSchnorrSimdEquation; 16] = core::array::from_fn(|i| {
        let point = match i % 4 {
            0 => g,
            1 => -g,
            2 => -(-g),
            _ => -(-(-g)),
        };
        equation(point, i + 1, i % 7 != 0)
    });
    check(&opposite, 2, &mut workspace);
    let identities: [PublicSchnorrSimdEquation; 16] = core::array::from_fn(|i| {
        equation(if i % 3 == 0 { AffinePoint::IDENTITY } else { g }, i, true)
    });
    // Identity uses the existing G placeholder and still rejects independently.
    check(&identities, 1, &mut workspace);
}

#[test]
fn interning_resets_for_every_call_and_preserves_tails_and_capacity_atomicity() {
    let mut workspace = PublicSchnorrChunkWorkspace::default();
    for count in [16, 4, 15, 1, 12, 3, 16, 8, 2, 0] {
        let equations: [PublicSchnorrSimdEquation; 16] = core::array::from_fn(|i| {
            let key = if count % 2 == 0 {
                i / 4 + count + 1
            } else {
                i + count + 1
            };
            let point = (ProjectivePoint::GENERATOR * Scalar::from(key as u64)).to_affine();
            equation(point, i + count, i % 5 != 2)
        });
        let unique = if count % 2 == 0 {
            count.div_ceil(4)
        } else {
            count
        };
        check(&equations[..count], unique, &mut workspace);
    }
    let equations = [equation(AffinePoint::GENERATOR, 1, true); 17];
    let mut output = [true; 17];
    assert!(!workspace.verify_fresh_g12(&equations, &mut output));
    assert_eq!(output, [true; 17]);
    assert!(!workspace.verify_fresh_g12(&equations[..16], &mut output[..15]));
    assert_eq!(output, [true; 17]);
}

#[test]
fn fingerprint_collisions_never_merge_distinct_validated_points() {
    let mut first = [AffinePoint::IDENTITY; 32];
    let mut occupied = [false; 32];
    let mut collision = None;
    for i in 1..=33u64 {
        let point = (ProjectivePoint::GENERATOR * Scalar::from(i)).to_affine();
        let point = AffinePoint::new(point.x.normalize(), point.y.normalize());
        let slot = PublicKeyId::new(&point).slot();
        if occupied[slot] {
            collision = Some((first[slot], point));
            break;
        }
        first[slot] = point;
        occupied[slot] = true;
    }
    let (a, b) = collision.unwrap();
    assert_ne!(a, b);
    let equations: [PublicSchnorrSimdEquation; 16] =
        core::array::from_fn(|i| equation(if i % 2 == 0 { a } else { b }, i, i != 7));
    check(&equations, 2, &mut PublicSchnorrChunkWorkspace::default());
}
