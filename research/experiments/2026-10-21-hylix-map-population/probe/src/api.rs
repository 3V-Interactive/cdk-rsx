#[derive(
    cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType,
    Debug, PartialEq, Eq,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Mutation {
    pub removed: Vec<Option<(u64, u64)>>,
    pub lengths: [u64; 3],
}
