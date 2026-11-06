//! Array construction is proved, rather than assumed as a whole-clear effect.
use super::*;
use creusot_std::prelude::*;
#[ensures(forall<i> 0 <= i && i < NODE_BYTES@ ==> result@[i] == 0u8)]
pub(crate) fn zero_node() -> [u8; NODE_BYTES] { [0; NODE_BYTES] }
