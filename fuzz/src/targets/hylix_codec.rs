//! Stable codecs at their validating boundary, over arbitrary bytes.
//!
//! The whole input is sliced at each type's exact SIZE from a rotating start, so a
//! short input covers many types. A wrong length must be refused without a panic.
//! An accepted value must re-encode to a fixed point: encode(decode(x)) decodes,
//! and encoding it again gives identical bytes. Carrier decodes touch no storage.
use cdk_rsx_collections::hylix::{Blob, Map, Queue, Set, Shared, SharedCell, String as HString, Vec as HVec};
use cdk_rsx_engine_hylix::{Block, Codec, encode};
use ic_principal::Principal;

fn exact<T: Codec>(data: &[u8], start: usize) {
    let mut bytes = vec![0; T::SIZE];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = data.get(start + i).copied().unwrap_or(0);
    }
    if let Ok(value) = T::decode(&bytes) {
        let once = encode(&value);
        assert_eq!(once.len(), T::SIZE);
        let again = T::decode(&once).expect("an encoded value must decode");
        assert_eq!(encode(&again), once, "codec has no fixed point");
    }
    let mut long = bytes.clone();
    long.push(0);
    assert!(T::decode(&long).is_err(), "over-long encoding admitted");
    if let Some(short) = bytes.get(..T::SIZE.wrapping_sub(1)) {
        assert!(T::decode(short).is_err(), "short encoding admitted");
    }
}
pub fn run(data: &[u8]) {
    for start in (0..data.len().max(1)).step_by(3).take(32) {
        exact::<bool>(data, start);
        exact::<u8>(data, start);
        exact::<u64>(data, start);
        exact::<Option<u64>>(data, start);
        exact::<Option<bool>>(data, start);
        exact::<Option<Option<u8>>>(data, start);
        exact::<[bool; 3]>(data, start);
        exact::<(u8, bool, Option<u32>)>(data, start);
        exact::<Principal>(data, start);
        exact::<Block>(data, start);
        exact::<Blob>(data, start);
        exact::<HString>(data, start);
        exact::<Queue<u64>>(data, start);
        exact::<Queue<()>>(data, start);
        exact::<HVec<u64>>(data, start);
        exact::<Map<u64, u64>>(data, start);
        exact::<Set<u64>>(data, start);
        exact::<Shared<Blob>>(data, start);
        exact::<SharedCell<u64>>(data, start);
    }
}
