use cdk_rsx_store::codec::{BoundedInt, BoundedNat, BoundedString, BoundedVec, to_bytes};
use cdk_rsx_store::{Codec, Error, ResourceId};

#[test]
fn variable_vector_is_canonical_bounded_and_validates_before_allocation() {
    type Words = BoundedVec<BoundedString<8>, 3>;
    let mut words = Words::new(vec![BoundedString::new("a").unwrap()]).unwrap();
    words.push(BoundedString::new("🦀").unwrap()).unwrap();
    let encoded = to_bytes(&words).unwrap();
    assert_eq!(
        encoded,
        [2, 0, 0, 0, 1, 0, 0, 0, b'a', 4, 0, 0, 0, 240, 159, 166, 128]
    );
    assert_eq!(Words::decode(&encoded).unwrap(), words);
    for end in 0..encoded.len() {
        assert!(Words::decode(&encoded[..end]).is_err());
    }
    let mut trailing = encoded;
    trailing.push(0);
    assert!(Words::decode(&trailing).is_err());
    assert!(Words::decode(&u32::MAX.to_le_bytes()).is_err());
    assert!(BoundedVec::<(), 20>::decode(&[20, 0, 0, 0]).is_err());
    words.push(BoundedString::new("last").unwrap()).unwrap();
    assert_eq!(
        words.push(BoundedString::new("extra").unwrap()),
        Err(Error::Capacity)
    );
    assert!(Words::new(vec![BoundedString::new("").unwrap(); 4]).is_err());
    assert_eq!(BoundedVec::<(), 0>::decode(&[0; 4]).unwrap().len(), 0);
    assert_eq!(
        to_bytes(&BoundedVec::<(), 3>::new(vec![(); 3]).unwrap()).unwrap(),
        [3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    assert_ne!(Words::SCHEMA, BoundedVec::<BoundedString<8>, 4>::SCHEMA);
    assert_ne!(Words::SCHEMA, BoundedVec::<BoundedString<9>, 3>::SCHEMA);
}

#[test]
fn vector_visits_every_reference_occurrence_and_restores_prefix_on_failure() {
    let mut raw = [0x21; 32];
    raw[16..24].copy_from_slice(&7u64.to_le_bytes());
    raw[24..32].copy_from_slice(&99u64.to_le_bytes());
    let id = ResourceId::decode(&raw).unwrap();
    let vector = BoundedVec::<_, 4>::new(vec![id, id]).unwrap();
    let mut seen = Vec::new();
    vector.visit_references(&mut |id| seen.push(id));
    assert_eq!(seen, [id, id]);
    assert_eq!(
        BoundedVec::<ResourceId, 4>::decode(&to_bytes(&vector).unwrap()).unwrap(),
        vector
    );
    struct Broken;
    impl Codec for Broken {
        const SCHEMA: u64 = 7;
        const MAX_SIZE: usize = 1;
        fn encode(&self, out: &mut Vec<u8>) -> cdk_rsx_store::Result<()> {
            out.push(1);
            Err(Error::Codec("broken"))
        }
        fn decode(_: &[u8]) -> cdk_rsx_store::Result<Self> {
            Err(Error::Codec("broken"))
        }
    }
    let vector = BoundedVec::<_, 1>::new(vec![Broken]).unwrap();
    let mut out = vec![9, 8, 7];
    assert!(vector.encode(&mut out).is_err());
    assert_eq!(out, [9, 8, 7]);
}

#[test]
fn wide_naturals_preserve_256_bit_values_and_reject_noncanonical_encodings() {
    type Nat = BoundedNat<32>;
    let maximum = Nat::from_le_bytes(&[255; 32]).unwrap();
    assert_eq!(to_bytes(&maximum).unwrap(), [255; 32]);
    assert_eq!(Nat::decode(&[255; 32]).unwrap(), maximum);
    assert_eq!(maximum.to_u128(), Err(Error::Overflow));
    assert!(maximum.checked_add(&Nat::from_u128(1).unwrap()).is_none());
    assert_eq!(maximum.checked_sub(&maximum).unwrap(), Nat::zero());
    assert!(
        Nat::zero()
            .checked_sub(&Nat::from_u128(1).unwrap())
            .is_none()
    );
    assert_eq!(Nat::from_le_bytes(&[1, 0, 0]).unwrap().as_le_bytes(), [1]);
    assert!(Nat::decode(&[1, 0]).is_err());
    assert!(Nat::decode(&[0]).is_err());
    assert!(Nat::decode(&[1; 33]).is_err());
    assert_eq!(to_bytes(&Nat::zero()).unwrap(), []);
    let a = Nat::from_u128(255).unwrap();
    let b = Nat::from_u128(256).unwrap();
    assert!(a < b);
    assert_eq!(a.checked_add(&Nat::from_u128(1).unwrap()).unwrap(), b);
    assert_ne!(Nat::SCHEMA, BoundedNat::<33>::SCHEMA);
}

#[test]
fn wide_arithmetic_propagates_carry_and_borrow_across_all_limbs() {
    type Nat = BoundedNat<32>;
    let one = Nat::from_u128(1).unwrap();
    let lower = Nat::from_le_bytes(&[255; 31]).unwrap();
    let mut upper_bytes = [0; 32];
    upper_bytes[31] = 1;
    let upper = Nat::from_le_bytes(&upper_bytes).unwrap();
    assert_eq!(lower.checked_add(&one).unwrap(), upper);
    assert_eq!(upper.checked_sub(&one).unwrap(), lower);
    assert_eq!(upper.checked_sub(&lower).unwrap(), one);
    let max = Nat::from_le_bytes(&[255; 32]).unwrap();
    let mut twice_lower = [255; 32];
    twice_lower[0] = 254;
    twice_lower[31] = 1;
    assert_eq!(
        lower.checked_add(&lower).unwrap().as_le_bytes(),
        twice_lower
    );
    assert!(max.checked_add(&one).is_none());
    let neg = BoundedInt::from_parts(true, upper);
    let pos = BoundedInt::from_parts(false, lower);
    assert_eq!(neg.checked_add(&pos).unwrap().to_i128().unwrap(), -1);
}

#[test]
fn bounded_numeric_arithmetic_matches_fixed_integer_domain_exhaustively() {
    for a in 0..=255u128 {
        for b in 0..=255u128 {
            let na = BoundedNat::<1>::from_u128(a).unwrap();
            let nb = BoundedNat::<1>::from_u128(b).unwrap();
            assert_eq!(
                na.checked_add(&nb).map(|n| n.to_u128().unwrap()),
                (a + b <= 255).then_some(a + b)
            );
            assert_eq!(
                na.checked_sub(&nb).map(|n| n.to_u128().unwrap()),
                a.checked_sub(b)
            );
        }
    }
    for a in -255..=255i128 {
        for b in -255..=255i128 {
            let ia = BoundedInt::<1>::from_i128(a).unwrap();
            let ib = BoundedInt::<1>::from_i128(b).unwrap();
            assert_eq!(
                ia.checked_add(&ib).map(|n| n.to_i128().unwrap()),
                ((a + b).unsigned_abs() <= 255).then_some(a + b)
            );
            assert_eq!(
                ia.checked_sub(&ib).map(|n| n.to_i128().unwrap()),
                ((a - b).unsigned_abs() <= 255).then_some(a - b)
            );
            assert_eq!(ia.cmp(&ib), a.cmp(&b));
        }
    }
}

#[test]
fn signed_magnitude_has_one_zero_and_checked_machine_conversion() {
    type Int = BoundedInt<32>;
    for number in [i128::MIN, -1, 0, 1, i128::MAX] {
        let value = Int::from_i128(number).unwrap();
        assert_eq!(value.to_i128().unwrap(), number);
        assert_eq!(Int::decode(&to_bytes(&value).unwrap()).unwrap(), value);
    }
    let huge = Int::from_parts(true, BoundedNat::from_le_bytes(&[255; 32]).unwrap());
    let positive = huge.negated();
    assert!(huge < Int::default() && positive > Int::default());
    assert_eq!(huge.to_i128(), Err(Error::Overflow));
    assert_eq!(huge.checked_add(&positive).unwrap(), Int::default());
    for invalid in [&[][..], &[1][..], &[2][..], &[0, 0][..], &[1, 1, 0][..]] {
        assert!(Int::decode(invalid).is_err());
    }
    assert_eq!(
        to_bytes(&Int::from_parts(true, BoundedNat::zero())).unwrap(),
        [0]
    );
    assert_eq!(to_bytes(&Int::from_i128(-256).unwrap()).unwrap(), [1, 0, 1]);
    assert_ne!(Int::SCHEMA, BoundedNat::<32>::SCHEMA);
}

#[cfg(feature = "principal")]
#[test]
fn actual_principal_type_uses_validated_fixed_canonical_encoding() {
    use cdk_rsx_store::FixedCodec;
    use cdk_rsx_store::codec::Principal;
    assert_eq!(Principal::SIZE, 30);
    for principal in [
        Principal::management_canister(),
        Principal::anonymous(),
        Principal::from_slice(&[255; 29]),
    ] {
        let bytes = to_bytes(&principal).unwrap();
        assert_eq!(bytes.len(), 30);
        assert_eq!(bytes[0] as usize, principal.as_slice().len());
        assert_eq!(Principal::decode(&bytes).unwrap(), principal);
        for end in 0..bytes.len() {
            assert!(Principal::decode(&bytes[..end]).is_err());
        }
    }
    let mut bad = [0; 30];
    bad[0] = 30;
    assert!(Principal::decode(&bad).is_err());
    bad[0] = 1;
    bad[29] = 1;
    assert!(Principal::decode(&bad).is_err());
    let list = [Principal::anonymous(), Principal::management_canister()];
    assert_eq!(
        <[Principal; 2]>::decode(&to_bytes(&list).unwrap()).unwrap(),
        list
    );
}

#[cfg(feature = "derive")]
#[test]
fn reference_depth_is_static_conservative_and_opaque_contracts_stay_dynamic() {
    use cdk_rsx_store::Persistent;
    use cdk_rsx_store::collections::{cell::Cell, map::Map};
    #[derive(Persistent)]
    struct Plain {
        name: BoundedString<20>,
        count: BoundedNat<32>,
    }
    #[derive(Persistent)]
    struct Nested {
        numbers: BoundedVec<Cell<u64>, 8>,
        records: Map<u64, Cell<Plain>>,
    }
    #[derive(Persistent)]
    enum Either {
        Plain(Plain),
        Nested(Nested),
    }
    #[derive(Persistent)]
    struct Opaque {
        resource: Option<ResourceId>,
        known: Nested,
    }
    assert_eq!(Plain::REFERENCE_DEPTH, Some(0));
    assert_eq!(Nested::REFERENCE_DEPTH, Some(2));
    assert_eq!(Either::REFERENCE_DEPTH, Some(2));
    assert_eq!(Opaque::REFERENCE_DEPTH, None);
    assert_eq!(BoundedVec::<ResourceId, 0>::REFERENCE_DEPTH, Some(0));
    assert_eq!(<[ResourceId; 0]>::REFERENCE_DEPTH, Some(0));
    assert_eq!(<(Cell<u64>, Option<Cell<u64>>)>::REFERENCE_DEPTH, Some(1));
}
