//! Reusable authorization guards for typed canister endpoints.

/// Permit only a controller of this canister. Guards run before argument decoding.
/// Use `#[cdk_rsx::update(guard = "cdk_rsx::guards::controller")]` on a method.
pub fn controller() -> Result<(), String> {
    if crate::api::is_controller(&crate::api::msg_caller()) {
        Ok(())
    } else {
        Err("controller required".into())
    }
}
