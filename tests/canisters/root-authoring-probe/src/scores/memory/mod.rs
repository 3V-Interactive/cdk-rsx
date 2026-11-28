pub mod v1;
pub(crate) fn new<'s>(
    scope: &cdk_rsx_store::Scope<'s>,
) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, v1::Memory>> {
    scope.create(
        &v1::KEY,
        v1::Data {
            values: cdk_rsx_collections::nyxus::Map::new(),
            last_score_key: v1::LastScoreKey::Unset,
        },
    )
}
