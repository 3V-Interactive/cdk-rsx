//! Generated request and response schemas for the Tripwire benchmark image.

#[cdk_rsx::tripwire::message]
pub struct ScalarReq {
    value: u64,
}

#[cdk_rsx::tripwire::message]
pub struct TransferReq {
    from: u64,
    to: u64,
    amount: u64,
    nonce: u64,
}

#[cdk_rsx::tripwire::message]
pub struct HashReq {
    nonce: u64,
    digest: [u8; 32],
}

#[cdk_rsx::tripwire::message]
pub struct ShortTextReq {
    value: Text<64>,
}

#[cdk_rsx::tripwire::message]
pub struct LongTextReq {
    value: Text<8192>,
}

#[cdk_rsx::tripwire::message]
pub struct BlobReq {
    user_id: u64,
    nonce: u64,
    data: Bytes<1048576>,
}

#[cdk_rsx::tripwire::message]
pub struct TripleReq {
    nonce: u64,
    first: Bytes<262144>,
    middle: Bytes<262144>,
    last: Bytes<262144>,
}

#[cdk_rsx::tripwire::message]
pub struct ProfileReq {
    user_id: u64,
    flags: u8,
    name: Text<64>,
    bio: Text<8192>,
    avatar: Bytes<262144>,
}

#[cdk_rsx::tripwire::message]
pub struct Row {
    id: u64,
    amount: u64,
    sequence: u64,
    flags: u64,
}

#[cdk_rsx::tripwire::message]
pub struct RowsReq {
    nonce: u64,
    rows: List<Row, 4096>,
}

#[cdk_rsx::tripwire::message]
pub struct ScalarReply {
    value: u64,
}

#[cdk_rsx::tripwire::message]
pub struct AckReply {
    accepted: bool,
    id: u64,
    total: u64,
}

#[cdk_rsx::tripwire::message]
pub struct HashReply {
    digest: [u8; 32],
}

#[cdk_rsx::tripwire::message]
pub struct ShortTextReply {
    value: Text<64>,
}

#[cdk_rsx::tripwire::message]
pub struct StatsReply {
    len: u64,
    checksum: u64,
    extra: u64,
}

#[cdk_rsx::tripwire::message]
pub struct ProfileReply {
    user_id: u64,
    flags: u8,
    name: Text<64>,
    bio_len: u64,
    checksum: u64,
}

#[cdk_rsx::tripwire::message]
pub struct BlobReply {
    data: Bytes<1048576>,
}

#[cdk_rsx::tripwire::message]
pub struct TextReply {
    value: Text<4096>,
}

/// Export the actual generated schema identities and descriptors for host tools.
/// This native helper is absent from the canister's public method surface.
#[cfg(not(target_family = "wasm"))]
pub fn layout_manifest() -> serde_json::Value {
    let mut schemas = serde_json::Map::new();
    let mut collect = |schema: [u8; 16], descriptor: &'static str| {
        let key: String = schema.iter().map(|byte| format!("{byte:02x}")).collect();
        if schemas.contains_key(&key) {
            return false;
        }
        schemas.insert(
            key,
            serde_json::json!({"schema":schema,"descriptor":descriptor}),
        );
        true
    };
    RowsReq::visit_schemas(&mut collect);
    macro_rules! case {
        ($method:literal, $request:ident, $response:ident) => {
            serde_json::json!({
                "method": $method,
                "request": { "schema": $request::SCHEMA, "descriptor": $request::DESCRIPTOR },
                "response": { "schema": $response::SCHEMA, "descriptor": $response::DESCRIPTOR },
            })
        };
    }
    serde_json::json!({
        "format": "tripwire-20-layout-v1",
        "schemas": schemas,
        "cases": [
            case!("case01", ScalarReq, ScalarReply),
            case!("case02", TransferReq, AckReply),
            case!("case03", HashReq, HashReply),
            case!("case04", ShortTextReq, ShortTextReply),
            case!("case05", LongTextReq, StatsReply),
            case!("case06", BlobReq, StatsReply),
            case!("case07", BlobReq, StatsReply),
            case!("case08", BlobReq, AckReply),
            case!("case09", BlobReq, StatsReply),
            case!("case10", TripleReq, StatsReply),
            case!("case11", ProfileReq, ProfileReply),
            case!("case12", ProfileReq, AckReply),
            case!("case13", RowsReq, StatsReply),
            case!("case14", RowsReq, AckReply),
            case!("case15", ScalarReq, BlobReply),
            case!("case16", ScalarReq, TextReply),
            case!("case17", ScalarReq, BlobReply),
            case!("case18", ScalarReq, BlobReply),
            case!("case19", BlobReq, BlobReply),
            case!("case20", BlobReq, BlobReply),
        ],
    })
}
