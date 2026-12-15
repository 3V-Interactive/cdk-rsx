//! Public query policy, separate from the retained Rechain owners.

use crate::{ReadContext, archive, wire};
use cdk_rsx_reactor::Result;
use cdk_rsx_store::Access;

/// Default number of submitted ranges allowed in a block request.
pub const DEFAULT_MAX_BLOCK_REQUEST_RANGES: u32 = 1_000;

/// Transient public query limits, independent of the retained record contract
/// and the endpoint's Wire decoding and reply budgets.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize,
)]
pub struct ReadLimits {
    /// Counts all submitted ranges, including empty and duplicate ones.
    /// Zero permits only empty requests.
    pub max_block_request_ranges: u32,
}

impl Default for ReadLimits {
    fn default() -> Self {
        Self {
            max_block_request_ranges: DEFAULT_MAX_BLOCK_REQUEST_RANGES,
        }
    }
}

impl ReadLimits {
    pub(crate) fn allows_ranges(self, count: usize) -> bool {
        count <= self.max_block_request_ranges as usize
    }

    pub(crate) fn check_wire(self, count: usize) -> core::result::Result<(), wire::ChainError> {
        if self.allows_ranges(count) {
            return Ok(());
        }
        Err(wire::ChainError::ReadRejected(format!(
            "too many block ranges requested (max {})",
            self.max_block_request_ranges
        )))
    }
}

impl<A: Access> archive::View<'_, A> {
    /// Apply the endpoint's public range cap before scanning archived blocks.
    /// The original `get_blocks` method retains its existing behavior.
    pub fn get_blocks_with_read_limits(
        &self,
        requests: &[wire::TransactionRange],
        chain: u8,
        context: &ReadContext,
        limits: ReadLimits,
    ) -> Result<wire::GetBlocksResponse> {
        if let Err(error) = limits.check_wire(requests.len()) {
            return Ok(Err(error));
        }
        self.get_blocks(requests, chain, context)
    }
}
