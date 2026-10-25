//! Fixed canonical encoding for the Candid ecosystem's actual Principal type.
use super::hash_schema_name;
use crate::{Codec, Error, FixedCodec, Result};
use ic_principal::Principal;

impl Codec for Principal {
    const SCHEMA: u64 = hash_schema_name("icrustmem.v1.ic-principal.length-padded-29");
    const MAX_SIZE: usize = 30;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let bytes = self.as_slice();
        out.push(bytes.len() as u8);
        out.extend_from_slice(bytes);
        out.resize(out.len() + 29 - bytes.len(), 0);
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::MAX_SIZE {
            return Err(Error::Codec("wrong principal length"));
        }
        let length = bytes[0] as usize;
        if length > 29 || bytes[1 + length..].iter().any(|byte| *byte != 0) {
            return Err(Error::Codec("invalid principal length or nonzero padding"));
        }
        // Principal's binary domain is every byte string of length <= 29.
        // Validation above makes the upstream const constructor nonpanicking.
        Ok(Principal::from_slice(&bytes[1..1 + length]))
    }
}
impl FixedCodec for Principal {
    const SIZE: usize = 30;
}
