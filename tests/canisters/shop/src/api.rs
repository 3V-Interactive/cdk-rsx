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
pub struct Item {
    pub price: u64,
    pub stock: u32,
}
