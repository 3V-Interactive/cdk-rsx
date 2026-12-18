#[derive(
    cdk_rsx_engine_hylix::Codec,
    cdk_rsx_engine_hylix::HylixValue,
    cdk_rsx_collections::hylix::OwnedRecord,
)]
pub(in crate::records) struct Row {
    pub(in crate::records) value: u64,
    pub(in crate::records) nested: cdk_rsx_collections::hylix::Blob,
    pub(in crate::records) added: u64,
}
#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
pub struct Data {
    pub(in crate::records) entries: cdk_rsx_collections::hylix::Map<u64, Row>,
    pub(in crate::records) blob: cdk_rsx_collections::hylix::Blob,
    pub(in crate::records) revision: u64,
    pub(in crate::records) migration: u64,
    // Test observations only. A Block identifies a generation without owning it.
    pub(in crate::records) obsolete_generations:
        cdk_rsx_collections::hylix::Vec<cdk_rsx_engine_hylix::Block>,
}
#[cdk_rsx_store::memory(owner = crate::records, hylix)]
pub struct Memory;

pub(crate) fn upgrade<'s>(
    upgrade: &cdk_rsx_store::Upgrade<'s>,
    source: cdk_rsx_store::Detached<'s, super::v1::Memory>,
) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, Memory>> {
    upgrade.convert(
        source,
        &super::v1::KEY,
        &KEY,
        |_, old| {
            let mut old = old.into_value()?;
            let generations = crate::records::obsolete_blocks(&old);
            assert_eq!(crate::records::count_generations(&generations)?.stale, 0);
            let mut entries = cdk_rsx_collections::hylix::Map::new();
            cdk_rsx_collections::hylix::ownership::scope(|owners| {
                cdk_rsx_collections::hylix::transform::values(
                    owners,
                    owners.take(&mut old.entries),
                    |row| {
                        let super::v1::RowFields {
                            value,
                            nested,
                            obsolete,
                        } = super::v1::Row::split_owned(row);
                        drop(obsolete); // Explicitly removed field; its allocation retires.
                        let value = value.into_plain();
                        Row::from_owned_fields(
                            owners,
                            RowFields {
                                value: owners.plain(value),
                                nested,
                                added: owners.plain(value + 5000),
                            },
                        )
                    },
                )
                .replace(&mut entries);
            });
            cdk_rsx_store::hylix::Record::new(Data {
                entries,
                blob: old.blob,
                revision: old.revision,
                migration: 2,
                obsolete_generations: cdk_rsx_collections::hylix::Vec::from_transient(generations),
            })
        },
        |_, (), ()| Ok(()),
    )
}
