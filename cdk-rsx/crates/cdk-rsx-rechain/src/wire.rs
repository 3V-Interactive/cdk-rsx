//! Motoko-compatible public counter DTOs. Internal offsets remain bounded u64;
//! transport counters use Wire nat and keep source field/variant names.
use crate::{
    View,
    block::{ReadBlock, ReadContext},
    certification::{Publisher, Tip as PublishedTip},
};
use cdk_rsx::{Principal, wire::Nat};
use cdk_rsx_reactor::Result;
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct TransactionRange {
    pub start: Nat,
    pub length: Nat,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct ServiceBlock {
    pub id: Nat,
    pub block: ReadBlock,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum ChainError {
    UnknownChain(u8),
    ReadRejected(String),
}
pub type GetBlocksResponse = core::result::Result<GetBlocksResult, ChainError>;
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct GetBlocksFn {
    pub principal: Principal,
    pub method: String,
}
impl GetBlocksFn {
    pub fn new(principal: Principal, method: String) -> Self {
        Self { principal, method }
    }
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct ArchivedBlocks {
    pub chain: u8,
    pub args: Vec<TransactionRange>,
    pub callback: GetBlocksFn,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct GetBlocksResult {
    pub chain: u8,
    pub log_length: Nat,
    pub blocks: Vec<ServiceBlock>,
    pub archived_blocks: Vec<ArchivedBlocks>,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Format {
    pub version: Nat,
    pub payload_encoding: String,
    pub payload_profile: String,
    pub block_hash: String,
}
pub fn format() -> Format {
    Format {
        version: Nat::from(3u8),
        payload_encoding: if cfg!(feature = "tripwire-workload") {
            "tripwire"
        } else {
            "ic-wire"
        }
        .into(),
        payload_profile: if cfg!(feature = "tripwire-workload") {
            "fixed-header-v1"
        } else {
            "sparse-1"
        }
        .into(),
        block_hash: crate::block::HASH_FORMAT.into(),
    }
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum Tip {
    Empty,
    Unrecorded,
    Tip {
        index: Nat,
        #[serde(with = "cdk_rsx::wire::bytes")]
        hash: Vec<u8>,
    },
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct CertifiedTip {
    pub chain: u8,
    pub tip: Tip,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct DataCertificate {
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub certificate: Vec<u8>,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub hash_tree: Vec<u8>,
    pub tips: Vec<CertifiedTip>,
}
pub fn tip_certificate(
    publisher: &Publisher,
    certificate: Option<Vec<u8>>,
    selected: Option<u8>,
) -> core::result::Result<Option<DataCertificate>, ChainError> {
    let proof = publisher
        .proof(selected)
        .ok_or_else(|| ChainError::UnknownChain(selected.unwrap_or(0)))?;
    let Some(certificate) = certificate else {
        return Ok(None);
    };
    Ok(Some(DataCertificate {
        certificate,
        hash_tree: proof.hash_tree,
        tips: proof
            .tips
            .into_iter()
            .map(|(chain, tip)| CertifiedTip {
                chain,
                tip: match tip {
                    PublishedTip::Empty => Tip::Empty,
                    PublishedTip::Unrecorded => Tip::Unrecorded,
                    PublishedTip::Tip { index, hash } => Tip::Tip {
                        index: index.into(),
                        hash: hash.to_vec(),
                    },
                },
            })
            .collect(),
    }))
}
pub(crate) fn check_range_limit(len: usize) -> core::result::Result<(), ChainError> {
    if len > crate::MAX_BLOCK_REQUEST_RANGES {
        return Err(ChainError::ReadRejected(format!(
            "too many block ranges requested (max {})",
            crate::MAX_BLOCK_REQUEST_RANGES
        )));
    }
    Ok(())
}

impl<A: cdk_rsx_store::Access> View<'_, A> {
    /// Query locally retained blocks over the public Wire schema.
    ///
    /// Rejects requests containing more than [`crate::MAX_BLOCK_REQUEST_RANGES`]
    /// ranges with `Ok(Err(ChainError::ReadRejected(_)))` before converting
    /// ranges or scanning history.
    pub fn wire_get_blocks(
        &self,
        requests: &[TransactionRange],
        selected: Option<u8>,
        context: &ReadContext,
    ) -> Result<GetBlocksResponse> {
        if let Err(error) = check_range_limit(requests.len()) {
            return Ok(Err(error));
        }
        let chain = selected.unwrap_or(0);
        let ranges: Vec<_> = requests
            .iter()
            .filter_map(|r| {
                Some(crate::TransactionRange {
                    start: r.start.try_to_u64()?,
                    length: r.length.try_to_u64().unwrap_or(u64::MAX),
                })
            })
            .collect();
        Ok(match self.get_blocks(chain, &ranges, context)? {
            Err(crate::LibraryError::UnknownChain(id)) => Err(ChainError::UnknownChain(id)),
            Err(error) => Err(ChainError::ReadRejected(format!("{error:?}"))),
            Ok(r) => Ok(GetBlocksResult {
                chain,
                log_length: r.log_length.into(),
                blocks: r
                    .blocks
                    .into_iter()
                    .map(|b| ServiceBlock {
                        id: b.id.into(),
                        block: b.block,
                    })
                    .collect(),
                archived_blocks: vec![],
            }),
        })
    }
}

/// Physical page/cache quotas are deliberately not invented here: Store owns
/// physical allocation. This metadata describes the caps this port enforces.
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct ChainSettings {
    #[serde(rename = "recordTransactions")]
    pub record_transactions: bool,
    #[serde(rename = "maxTransactionBytes")]
    pub max_transaction_bytes: Nat,
    #[serde(rename = "maxLocalRecords")]
    pub max_local_records: Nat,
    #[serde(rename = "maxLocalPayloadBytes")]
    pub max_local_payload_bytes: Nat,
    #[serde(rename = "archiveEnabled")]
    pub archive_enabled: bool,
    #[serde(rename = "maxActiveRecords")]
    pub max_active_records: Nat,
    #[serde(rename = "settleToRecords")]
    pub settle_to_records: Nat,
    #[serde(rename = "maxRecordsToArchive")]
    pub max_records_to_archive: Nat,
    #[serde(rename = "maxActiveBytes")]
    pub max_active_bytes: Option<Nat>,
    #[serde(rename = "settleToBytes")]
    pub settle_to_bytes: Option<Nat>,
    #[serde(rename = "archiveDelaySeconds")]
    pub archive_delay_seconds: Nat,
    #[serde(rename = "archiveAfterSeconds")]
    pub archive_after_seconds: Option<Nat>,
    /// Exact RSX duration; the source-compatible seconds field rounds down.
    #[serde(rename = "archiveDelayNanos")]
    pub archive_delay_nanos: Nat,
    #[serde(rename = "archiveAfterNanos")]
    pub archive_after_nanos: Option<Nat>,
}
impl From<crate::Limits> for ChainSettings {
    fn from(limits: crate::Limits) -> Self {
        Self {
            record_transactions: limits.record,
            max_transaction_bytes: limits.max_payload_bytes.into(),
            max_local_records: limits.max_local_records.into(),
            max_local_payload_bytes: limits.max_local_bytes.into(),
            // The public chain descriptor describes local-only storage.
            archive_enabled: false,
            max_active_records: 0u8.into(),
            settle_to_records: 0u8.into(),
            max_records_to_archive: 0u8.into(),
            max_active_bytes: None,
            settle_to_bytes: None,
            archive_delay_seconds: 0u8.into(),
            archive_after_seconds: None,
            archive_delay_nanos: 0u8.into(),
            archive_after_nanos: None,
        }
    }
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct ChainMetadata {
    pub id: u8,
    pub name: String,
    pub description: String,
    pub settings: ChainSettings,
    pub source: Principal,
    pub genesis: [u8; 32],
    pub record_contract: crate::RecordContract,
    pub hook_data_hash: [u8; 32],
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct GetChainInfoArgs {
    pub from: Option<Principal>,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct ArchiveInfo {
    pub canister_id: Principal,
    pub start: Nat,
    pub end: Nat,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct ChainInfo {
    pub chain: ChainMetadata,
    pub chains: Vec<ChainMetadata>,
    pub format: Format,
    pub first_index: Nat,
    pub log_length: Nat,
    pub local_records: Nat,
    pub local_bytes: Nat,
    pub archives: Vec<ArchiveInfo>,
    pub next_archive: Option<Principal>,
}
impl<A: cdk_rsx_store::Access> View<'_, A> {
    pub fn wire_chain_info(
        &self,
        me: Principal,
        request: &GetChainInfoArgs,
        selected: Option<u8>,
    ) -> Result<core::result::Result<ChainInfo, ChainError>> {
        let id = selected.unwrap_or(0);
        let Some(stats) = self.stats(id)? else {
            return Ok(Err(ChainError::UnknownChain(id)));
        };
        let catalog: Vec<_> = self
            .runtime
            .chains
            .iter()
            .enumerate()
            .filter_map(|(id, c)| {
                c.as_ref().map(|c| ChainMetadata {
                    id: id as u8,
                    name: c.name.clone(),
                    description: c.description.clone(),
                    settings: c.limits.into(),
                    source: c.source,
                    genesis: c.genesis,
                    record_contract: c.contract,
                    hook_data_hash: *blake3::hash(&c.hook_data).as_bytes(),
                })
            })
            .collect();
        let chain = catalog.iter().find(|c| c.id == id).unwrap().clone();
        let archives = if request.from.is_none() && stats.local_records > 0 {
            vec![ArchiveInfo {
                canister_id: me,
                start: stats.first_index.into(),
                end: (stats.next_index - 1).into(),
            }]
        } else {
            vec![]
        };
        Ok(Ok(ChainInfo {
            chain,
            chains: catalog,
            format: format(),
            first_index: stats.first_index.into(),
            log_length: (if stats.recorded { stats.next_index } else { 0 }).into(),
            local_records: stats.local_records.into(),
            local_bytes: stats.local_bytes.into(),
            next_archive: archives.last().map(|a| a.canister_id),
            archives,
        }))
    }
}
