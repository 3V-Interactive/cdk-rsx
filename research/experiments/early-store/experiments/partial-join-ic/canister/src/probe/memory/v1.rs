use cdk_rsx_store::{Native, Persistent, codec::BoundedBytes};
#[derive(Clone, Debug, PartialEq, Eq, Persistent, Native)]
pub struct Payload {
    pub fixed: [u64; 128],
    pub bytes: BoundedBytes<65536>,
}
