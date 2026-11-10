use serde::{Deserialize, Serialize};

pub const MAX_BODY: usize = 1048576;
pub const MAX_REQUEST: usize = 2 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "wire", derive(cdk_rsx::WireType))]
pub struct Upload {
    pub request_id: u64,
    pub user_id: u64,
    #[serde(with = "serde_bytes")]
    pub body: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, cdk_rsx::WireType)]
pub struct Ack {
    pub accepted: bool,
    pub request_id: u64,
    pub len: u64,
}

impl Ack {
    pub fn rejected(id: u64) -> Self {
        Self {
            accepted: false,
            request_id: id,
            len: 0,
        }
    }
    pub fn stored(id: u64, len: usize) -> Self {
        Self {
            accepted: true,
            request_id: id,
            len: len as u64,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, cdk_rsx::WireType)]
pub struct ReadReq {
    pub request_id: u64,
    pub start: u32,
    pub len: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, cdk_rsx::WireType)]
pub struct ReadOut {
    pub found: bool,
    pub total: u64,
    #[serde(with = "serde_bytes")]
    pub data: Vec<u8>,
}

impl ReadOut {
    pub fn missing() -> Self {
        Self {
            found: false,
            total: 0,
            data: Vec::new(),
        }
    }
}
