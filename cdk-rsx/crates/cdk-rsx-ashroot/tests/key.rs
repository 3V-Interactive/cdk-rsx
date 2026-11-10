use cdk_rsx_ashroot::Error;
use cdk_rsx_ashroot::key::{Desc, Key, PrimaryKey, Text};

fn roundtrip<K: Key + core::fmt::Debug>(key: K) -> Vec<u8> {
    let mut bytes = vec![0xa5; K::WIDTH];
    key.encode(&mut bytes);
    assert_eq!(K::decode(&bytes).unwrap(), key);
    let mut canonical = vec![0x5a; K::WIDTH];
    K::decode(&bytes).unwrap().encode(&mut canonical);
    assert_eq!(bytes, canonical);
    bytes
}

#[test]
fn scalar_domains_use_exact_width_and_preserve_extremes() {
    macro_rules! extremes {
        ($($ty:ty),+) => {$(
            assert_eq!(<$ty as Key>::WIDTH, core::mem::size_of::<$ty>());
            assert_eq!(roundtrip(<$ty>::MIN), <$ty>::MIN.to_le_bytes());
            assert_eq!(roundtrip(<$ty>::MAX), <$ty>::MAX.to_le_bytes());
            assert_eq!(<$ty as PrimaryKey>::MIN, <$ty>::MIN);
            assert_eq!(<$ty as PrimaryKey>::MAX, <$ty>::MAX);
            assert_eq!(<$ty as Key>::decode(&[]), Err(Error::InvalidKey));
        )+};
    }
    extremes!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128);
    assert!(roundtrip(()).is_empty());
    assert_eq!(<() as Key>::decode(&[0]), Err(Error::InvalidKey));
    assert_eq!(roundtrip(false), [0]);
    assert_eq!(roundtrip(true), [1]);
    assert_eq!(bool::decode(&[2]), Err(Error::InvalidKey));
    assert_eq!(bool::decode(&[0, 0]), Err(Error::InvalidKey));
}

#[test]
fn composite_keys_use_positional_widths_and_lexicographic_order() {
    type Pair = (i16, u64);
    type Triple = (bool, (), u32);
    type Four = (u8, i64, u128, bool);
    assert_eq!(Pair::WIDTH, 10);
    assert_eq!(Triple::WIDTH, 5);
    assert_eq!(Four::WIDTH, 26);
    let bytes = roundtrip((-19i16, u64::MAX));
    assert_eq!(&bytes[..2], &(-19i16).to_le_bytes());
    assert_eq!(&bytes[2..], &u64::MAX.to_le_bytes());
    assert_eq!(roundtrip((true, (), 7u32)), [1, 7, 0, 0, 0]);
    roundtrip((17u8, i64::MIN, u128::MAX, false));
    roundtrip(((i8::MIN, true), (u16::MAX, ())));
    assert_eq!(Pair::MIN, (i16::MIN, u64::MIN));
    assert_eq!(Pair::MAX, (i16::MAX, u64::MAX));
    assert!(Pair::MIN < (-1, u64::MAX));
    assert!((0i16, 9u64) < (1, 0));
    assert_eq!(Pair::decode(&bytes[..9]), Err(Error::InvalidKey));
    assert_eq!(Triple::decode(&[9, 0, 0, 0, 0]), Err(Error::InvalidKey));
}

#[test]
fn text_is_byte_bounded_and_orders_text_rather_than_length() {
    let empty = Text::<0>::new("").unwrap();
    assert!(empty.is_empty());
    assert_eq!(roundtrip(empty), [0, 0, 0, 0]);
    assert_eq!(Text::<0>::new("a"), Err(Error::InvalidKey));
    let utf8 = Text::<6>::new("é🦀").unwrap();
    assert_eq!(utf8.len(), 6);
    assert_eq!(utf8.as_str(), "é🦀");
    roundtrip(utf8);
    assert_eq!(Text::<5>::new("é🦀"), Err(Error::InvalidKey));
    let a = Text::<8>::new("aa").unwrap();
    let b = Text::<8>::new("b").unwrap();
    assert!(a < b);
    let nul = Text::<8>::new("aa\0").unwrap();
    assert!(a < nul);
    assert_ne!(roundtrip(a), roundtrip(nul));
    assert_eq!(Text::<8>::try_from("λ").unwrap().as_ref(), "λ");
}

#[test]
fn text_decode_rejects_invalid_utf8_length_and_nonzero_tail() {
    let valid = roundtrip(Text::<4>::new("é").unwrap());
    let mut padding = valid.clone();
    padding[7] = 1;
    assert_eq!(Text::<4>::decode(&padding), Err(Error::InvalidKey));
    let mut excessive = valid.clone();
    excessive[..4].copy_from_slice(&5u32.to_le_bytes());
    assert_eq!(Text::<4>::decode(&excessive), Err(Error::InvalidKey));
    let mut truncated_utf8 = valid.clone();
    truncated_utf8[..4].copy_from_slice(&1u32.to_le_bytes());
    truncated_utf8[5] = 0;
    assert_eq!(Text::<4>::decode(&truncated_utf8), Err(Error::InvalidKey));
    let mut invalid = valid.clone();
    invalid[4] = 0xff;
    assert_eq!(Text::<4>::decode(&invalid), Err(Error::InvalidKey));
    assert_eq!(Text::<4>::decode(&valid[..7]), Err(Error::InvalidKey));
}

#[test]
fn descending_reverses_comparison_and_actual_bounds_only() {
    assert!(Desc(12u64) < Desc(11u64));
    assert_eq!(Desc::<i64>::MIN, Desc(i64::MAX));
    assert_eq!(Desc::<i64>::MAX, Desc(i64::MIN));
    assert_eq!(roundtrip(Desc(i128::MIN)), i128::MIN.to_le_bytes());
    assert_eq!(roundtrip(Desc(17u64)), roundtrip(17u64));
    assert!(Desc(Text::<4>::new("z").unwrap()) < Desc(Text::<4>::new("a").unwrap()));
    assert!((7u8, Desc(2u16)) < (7, Desc(1)));
    assert_ne!(Desc::<u64>::POLICY, u64::POLICY);
    assert_ne!(Text::<3>::POLICY, Text::<4>::POLICY);
    assert_ne!(<(u16, u32)>::POLICY, <(u32, u16)>::POLICY);
}
