//! Exact owning writer and explicitly source-specialized Minima clear.
//! Erasure targets the specialization; production static/abort code stays unchanged.
use super::*;
use creusot_std::prelude::*;

impl Image<'_> {
    #[erasure(<Image<'_> as Memory>::write)]
    #[ensures(^(^self).bytes == ^self.bytes)]
    #[ensures((^self).bytes@.len() == self.bytes@.len())]
    #[ensures((result == Ok(())) == (offset@ <= self.bytes@.len() && offset@ + input@.len() <= self.bytes@.len()))]
    #[ensures(forall<i> 0 <= i && i < self.bytes@.len() ==> (^self).bytes@[i] ==
        if result == Ok(()) && offset@ <= i && i < offset@ + input@.len() { input@[i - offset@] }
        else { self.bytes@[i] })]
    pub fn write_checked(&mut self, offset: u64, input: &[u8]) -> Result<(), ()> {
        if offset > self.bytes.len() as u64 { return Err(()); }
        let start = offset as usize;
        if input.len() > self.bytes.len() - start { return Err(()); }
        self.bytes[start..start + input.len()].copy_from_slice(input);
        Ok(())
    }
}

impl Shared<Image<'_>> {
    #[erasure(Shared::<Image<'_>>::clear)]
    #[requires(physical@ * BLOCK_BYTES@ + BLOCK_BYTES@ <= memory.bytes@.len())]
    #[ensures(^(^memory).bytes == ^memory.bytes)]
    #[ensures((^memory).bytes@.len() == memory.bytes@.len())]
    #[ensures(forall<i> 0 <= i && i < memory.bytes@.len() ==> (^memory).bytes@[i] ==
        if physical@ * BLOCK_BYTES@ <= i && i < (physical@ + 1) * BLOCK_BYTES@ { 0u8 }
        else { memory.bytes@[i] })]
    pub fn clear_checked(memory: &mut Image<'_>, physical: u64) {
        let ZERO: [u8; NODE_BYTES] = zero_node();
        let before = snapshot!(memory.bytes);
        #[invariant(^memory.bytes == ^*before)]
        #[invariant(memory.bytes@.len() == before@.len())]
        #[invariant(forall<i> 0 <= i && i < memory.bytes@.len() ==> memory.bytes@[i] ==
            if physical@ * BLOCK_BYTES@ <= i && i < physical@ * BLOCK_BYTES@ + produced.len() * NODE_BYTES@ { 0u8 }
            else { before@[i] })]
        for node in 0..NODES_PER_BLOCK {
            memory
                .write_checked(physical * BLOCK_BYTES + node * NODE_BYTES as u64, &ZERO)
                .unwrap();
        }
    }
}
