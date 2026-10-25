//! Workflow-owned immutable heap payloads; exact remote requests belong to Takt tasks.
use cdk_rsx::Principal;
use hrrt_common::PayloadSize;
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Request {
    pub caller: Principal,
    pub run: u64,
    pub job: u64,
    pub left: Principal,
    pub right: Principal,
    pub child: Principal,
    pub units: u64,
    pub wake_at: u64,
    pub created_at: u64,
    pub expires_at: u64,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub topic: Vec<u8>,
    pub blocks: Vec<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Rejected,
    Unavailable,
    Transport,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    Request(Request),
}

// The new child protocol owns exactly the fresh request fields. It cannot
// import a prepared operation; existing engine tasks retain their own identities.
#[derive(serde::Deserialize)]
struct WireRequest {
    caller: Principal,
    run: u64,
    job: u64,
    left: Principal,
    right: Principal,
    child: Principal,
    units: u64,
    wake_at: u64,
    created_at: u64,
    expires_at: u64,
    #[serde(with = "cdk_rsx::wire::bytes")]
    topic: Vec<u8>,
    blocks: Vec<u64>,
}
impl<'de> serde::Deserialize<'de> for Request {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> core::result::Result<Self, D::Error> {
        let r = WireRequest::deserialize(deserializer)?;
        if r.topic.len() > 256 || r.blocks.len() > 32 {
            return Err(serde::de::Error::custom(
                "scheduled request exceeds payload bound",
            ));
        }
        Ok(Self {
            caller: r.caller,
            run: r.run,
            job: r.job,
            left: r.left,
            right: r.right,
            child: r.child,
            units: r.units,
            wake_at: r.wake_at,
            created_at: r.created_at,
            expires_at: r.expires_at,
            topic: r.topic,
            blocks: r.blocks,
        })
    }
}

// Logical admission sizes preserve the source record/variant framing without encoding.
impl PayloadSize for Request {
    fn payload_bytes(&self) -> usize {
        108usize
            .saturating_add(30)
            .saturating_add(8)
            .saturating_add(8)
            .saturating_add(30)
            .saturating_add(30)
            .saturating_add(30)
            .saturating_add(8)
            .saturating_add(8)
            .saturating_add(8)
            .saturating_add(8)
            .saturating_add(self.topic.len())
            .saturating_add(4usize.saturating_add(self.blocks.len().saturating_mul(12)))
    }
}
impl PayloadSize for Error {
    const FIXED_BYTES: Option<usize> = Some(16);
    fn payload_bytes(&self) -> usize {
        16
    }
}
impl PayloadSize for Progress {
    fn payload_bytes(&self) -> usize {
        match self {
            Self::Request(v) => 16usize.saturating_add(v.payload_bytes()),
        }
    }
}
