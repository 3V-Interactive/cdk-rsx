//! The probe converter must consume the current, still unpublished source.
use super::memory::v1 as Old;
use cdk_rsx_store::{
    ModuleRef, Result, Upgrade,
    hylix::{self, binding},
};

pub(in crate::counter) fn dirty_source(
    upgrade: &Upgrade<'_>,
    source: ModuleRef<Old::Memory>,
) -> Result<u64> {
    let memory = binding::Memory::bind(source, &Old::KEY);
    let view = memory.view(upgrade.scope());
    let original = *view.field(Old::Data::FIELDS.value).read()?;
    *view.field(Old::Data::FIELDS.value).write()? =
        original.checked_add(7).expect("qualification scalar");
    assert_eq!(view.read()?.value, original + 7);
    Ok(original)
}

pub(in crate::counter) fn consume_source(
    source: hylix::Record<Old::Data>,
    original: u64,
) -> Result<u64> {
    let source = source.into_value()?;
    assert_eq!(
        source.value,
        original + 7,
        "conversion must consume the current buffered source"
    );
    // Preserve the probe's intended V1-to-V2 result after exercising the dirty
    // source path; this is qualification rather than a new domain migration.
    Ok(original)
}
