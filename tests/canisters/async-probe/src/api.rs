#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    cdk_rsx::serde::Serialize,
    cdk_rsx::serde::Deserialize,
    cdk_rsx::WireType,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Stats {
    pub started: u64,
    pub completed: u64,
    pub rejected: u64,
    pub value: u64,
}
