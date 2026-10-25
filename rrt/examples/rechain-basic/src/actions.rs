//! Canonical block actions shared with the native lifecycle verifier.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum Action {
    Add(cdk_rsx::wire::Nat),
    Create {
        id: cdk_rsx::wire::Nat,
        name: String,
    },
}
