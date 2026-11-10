//! Fresh, explicit Tripwire record-header contract; no Wire bytes are nested.
use super::*;
use cdk_rsx::tripwire::Bytes;
use cdk_rsx_reactor::tripwire_codec::{self as codec, MAX_MESSAGE};

#[cdk_rsx::tripwire::message]
struct RecordHeaderMessage {
    format: u16,
    source: [u8; 30],
    genesis: [u8; 32],
    chain: u8,
    index: u64,
    has_parent: bool,
    parent: [u8; 32],
    committed_at_ns: u64,
    schema_id: [u8; 32],
    record_hook_id: [u8; 32],
    read_hook_id: [u8; 32],
    commitment: u8,
    blinding_epoch: u64,
    read_policy: Bytes<4096>,
}
fn args(value: &RecordHeader) -> RecordHeaderMessageArgs<'_> {
    let c = &value.context;
    RecordHeaderMessageArgs {
        format: value.format,
        source: codec::principal(c.source),
        genesis: c.genesis,
        chain: c.chain,
        index: c.index,
        has_parent: c.phash.is_some(),
        parent: c.phash.unwrap_or([0; 32]),
        committed_at_ns: c.committed_at_ns,
        schema_id: c.contract.schema_id,
        record_hook_id: c.contract.record_hook_id,
        read_hook_id: c.contract.read_hook_id,
        commitment: match c.contract.commitment {
            CommitmentMode::Public => 0,
            CommitmentMode::Blinded => 1,
        },
        blinding_epoch: c.blinding_epoch,
        read_policy: &value.read_policy,
    }
}
pub fn encode_header(value: &RecordHeader) -> Result<Vec<u8>, String> {
    args(value).encode().map_err(|error| error.to_string())
}
pub fn decode_header(input: &[u8]) -> Result<RecordHeader, String> {
    RecordHeaderMessage::with_slice(
        input,
        MAX_MESSAGE,
        |v| -> cdk_rsx_reactor::Result<RecordHeader> {
            let commitment = match v.commitment() {
                0 => CommitmentMode::Public,
                1 => CommitmentMode::Blinded,
                _ => return Err(cdk_rsx_reactor::Error::Codec("record commitment")),
            };
            Ok(RecordHeader {
                format: v.format(),
                context: RecordContext {
                    source: codec::read_principal(v.source())?,
                    genesis: v.genesis(),
                    chain: v.chain(),
                    index: v.index(),
                    phash: if v.has_parent()? {
                        Some(v.parent())
                    } else {
                        None
                    },
                    committed_at_ns: v.committed_at_ns(),
                    contract: RecordContract {
                        schema_id: v.schema_id(),
                        record_hook_id: v.record_hook_id(),
                        read_hook_id: v.read_hook_id(),
                        commitment,
                    },
                    blinding_epoch: v.blinding_epoch(),
                },
                read_policy: codec::bytes(v.read_policy()?)?,
            })
        },
    )
    .map_err(|error| error.to_string())?
    .map_err(|error| error.to_string())
}
pub fn with_header<R>(value: &RecordHeader, consume: impl FnOnce(&[u8]) -> R) -> R {
    let args = args(value);
    // Ordinary Heavy16 public headers have no read policy. They hash directly
    // from fixed stack storage; custom policies retain bounded fallible output.
    let mut scratch = [0; 512];
    if args.encoded_len().expect("bounded record header") <= scratch.len() {
        consume(
            args.encode_into(&mut scratch)
                .expect("bounded record header"),
        )
    } else {
        consume(&args.encode().expect("bounded record header"))
    }
}
#[cfg(not(target_family = "wasm"))]
pub fn header_layout() -> (&'static str, [u8; 16]) {
    (RecordHeaderMessage::DESCRIPTOR, RecordHeaderMessage::SCHEMA)
}
