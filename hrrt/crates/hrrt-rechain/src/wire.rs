//! Motoko-compatible public counter DTOs. Internal offsets remain bounded u64;
//! transport counters use Wire nat and keep source field/variant names.
use crate::{
    Runtime,
    block::Block,
    certification::{Publisher, Tip as PublishedTip},
};
use cdk_rsx::{Principal, wire::Nat};
use hrrt_common::Result;
use serde::Deserialize;
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct TransactionRange {
    pub start: Nat,
    pub length: Nat,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct ServiceBlock {
    pub id: Nat,
    pub block: Block,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum ChainError {
    UnknownChain(u8),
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
        version: Nat::from(2u8),
        payload_encoding: "ic-wire".into(),
        payload_profile: "native-0.4".into(),
        block_hash: "sha256-parent-payload-v2".into(),
    }
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum Tip {
    Empty,
    Unrecorded,
    Tip { index: Nat, hash: Vec<u8> },
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct CertifiedTip {
    pub chain: u8,
    pub tip: Tip,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct DataCertificate {
    pub certificate: Vec<u8>,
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
impl Runtime {
    pub fn wire_get_blocks(
        &self,
        requests: &[TransactionRange],
        selected: Option<u8>,
    ) -> Result<GetBlocksResponse> {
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
        Ok(match self.get_blocks(chain, &ranges)? {
            Err(_) => Err(ChainError::UnknownChain(chain)),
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
        let policy = limits.archive;
        Self {
            record_transactions: limits.record,
            max_transaction_bytes: limits.max_payload_bytes.into(),
            max_local_records: limits.max_local_records.into(),
            max_local_payload_bytes: limits.max_local_bytes.into(),
            archive_enabled: policy.is_some(),
            max_active_records: policy.map_or(0, |p| p.after_records).into(),
            settle_to_records: policy.map_or(0, |p| p.settle_records).into(),
            max_records_to_archive: policy.map_or(0, |p| p.batch_records).into(),
            max_active_bytes: policy.and_then(|p| p.after_bytes).map(Into::into),
            settle_to_bytes: policy.and_then(|p| p.after_bytes.map(|_| p.settle_bytes.into())),
            archive_delay_seconds: policy.map_or(0, |p| p.delay_nanos / 1_000_000_000).into(),
            archive_after_seconds: policy
                .and_then(|p| p.after_nanos)
                .map(|n| (n / 1_000_000_000).into()),
            archive_delay_nanos: policy.map_or(0, |p| p.delay_nanos).into(),
            archive_after_nanos: policy.and_then(|p| p.after_nanos).map(Into::into),
        }
    }
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct ChainMetadata {
    pub id: u8,
    pub name: String,
    pub description: String,
    pub settings: ChainSettings,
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
impl Runtime {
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
            .chains
            .iter()
            .enumerate()
            .filter_map(|(id, c)| {
                c.as_ref().map(|c| ChainMetadata {
                    id: id as u8,
                    name: c.name.clone(),
                    description: c.description.clone(),
                    settings: c.limits.into(),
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
