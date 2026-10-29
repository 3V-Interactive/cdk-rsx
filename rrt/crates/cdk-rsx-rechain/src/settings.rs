use crate::block::{Block, ReadBlock, ReadContext, ReadDecision, RecordHeader};
pub const MAX_HOOK_DATA_BYTES: usize = 65_536;
pub const MAX_READ_POLICY_BYTES: usize = 4_096;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize,
)]
pub enum CommitmentMode {
    Public,
    Blinded,
}
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize,
)]
pub struct RecordContract {
    pub schema_id: [u8; 32],
    pub record_hook_id: [u8; 32],
    pub read_hook_id: [u8; 32],
    pub commitment: CommitmentMode,
}
impl RecordContract {
    /// Reserved identity-record/public-read contract. Custom hooks declare their own identities.
    pub const IDENTITY: Self = Self {
        schema_id: [1; 32],
        record_hook_id: [2; 32],
        read_hook_id: [3; 32],
        commitment: CommitmentMode::Public,
    };
}
pub type ReadHook = fn(&RecordHeader, &[u8], &ReadContext) -> Result<ReadDecision, String>;
#[derive(Clone, Copy)]
pub struct ChainReadConfig {
    pub id: u8,
    pub contract: RecordContract,
    pub read: ReadHook,
}
impl ChainReadConfig {
    pub fn of<C: crate::Chain>() -> Self {
        Self {
            id: C::ID,
            contract: C::CONTRACT,
            read: C::read,
        }
    }
    pub fn read_block(&self, block: &Block, context: &ReadContext) -> Result<ReadBlock, String> {
        block.validate()?;
        self.read_parts(&block.header, &block.payload, &block.opening, context)
    }
    /// Restricted/redacted reads never allocate a copy of the original body.
    pub fn read_parts(
        &self,
        header: &RecordHeader,
        payload: &[u8],
        opening: &[u8; 32],
        context: &ReadContext,
    ) -> Result<ReadBlock, String> {
        if header.context.chain != self.id || header.context.contract != self.contract {
            return Err("record read contract mismatch".into());
        }
        crate::block::validate_parts(header, payload, opening)?;
        let decision = (self.read)(header, payload, context)?;
        if let ReadDecision::Redacted(bytes) = &decision {
            if bytes.len() > 1_000_000 {
                return Err("redacted record exceeds read bound".into());
            }
        }
        Ok(crate::block::read_parts(header, payload, opening, decision))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub record: bool,
    pub max_payload_bytes: u32,
    pub max_local_records: u64,
    pub max_local_bytes: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            record: true,
            max_payload_bytes: 1_000_000,
            max_local_records: 1_000_000,
            max_local_bytes: 1_000_000_000,
        }
    }
}
pub struct ChainConfig<'a> {
    pub id: u8,
    pub name: &'a str,
    pub description: &'a str,
    pub limits: Limits,
    pub source: cdk_rsx::Principal,
    pub genesis: [u8; 32],
    pub contract: RecordContract,
    pub hook_data: Vec<u8>,
    pub read: ReadHook,
}
impl ChainConfig<'_> {
    pub fn with_domain(mut self, source: cdk_rsx::Principal, genesis: [u8; 32]) -> Self {
        self.source = source;
        self.genesis = genesis;
        self
    }
    pub fn with_hook_data(mut self, hook_data: Vec<u8>) -> Self {
        self.hook_data = hook_data;
        self
    }
    pub fn read_config(&self) -> ChainReadConfig {
        ChainReadConfig {
            id: self.id,
            contract: self.contract,
            read: self.read,
        }
    }
}
