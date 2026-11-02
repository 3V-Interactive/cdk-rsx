pub mod v1;
#[cfg(feature = "v2")]
pub mod v2;
#[cfg(feature = "v3")]
pub mod v3;
#[cfg(not(feature = "v2"))]
pub use v1 as current;
#[cfg(all(feature = "v2", not(feature = "v3")))]
pub use v2 as current;
#[cfg(feature = "v3")]
pub use v3 as current;

#[cfg(feature = "v2")]
pub(super) fn upgrade(
    source: cdk_rsx_store::Actor<v1::Memory>,
    resources: &ashroot::backend::Resources,
) -> ashroot::Result<cdk_rsx_store::Actor<v2::Memory>> {
    let actor = source.upgrade(
        &v1::KEY,
        &v2::KEY,
        |_, ()| Ok(()),
        |upgrade, old, new| {
            let source = old
                .fleet
                .take(upgrade.scope())?
                .ok_or(cdk_rsx_store::Error::NotInstalled)?;
            let limits = ashroot::Limits {
                rows: 16_384,
                edges: 65_536,
                bytes: 8 << 20,
            };
            #[cfg(not(feature = "v2-engine"))]
            let maps = ashroot::mappers!(
                ashroot::migration::from::<crate::schema::v1::People, _>(
                    ashroot::migration::Reindex
                ),
                ashroot::migration::from::<crate::schema::v1::Cars, _>(ashroot::migration::Reindex),
                ashroot::migration::from::<crate::schema::v1::Passes, _>(
                    ashroot::migration::Reindex
                ),
                ashroot::migration::from::<crate::schema::v1::Locks, _>(
                    ashroot::migration::Reindex
                )
            );
            #[cfg(feature = "v2-engine")]
            let maps = ashroot::mappers!(
                ashroot::migration::from::<crate::schema::v1::People, _>(
                    ashroot::migration::Recode(to_people)
                ),
                ashroot::migration::from::<crate::schema::v1::Cars, _>(ashroot::migration::Recode(
                    to_cars
                )),
                ashroot::migration::from::<crate::schema::v1::Passes, _>(
                    ashroot::migration::Recode(to_passes)
                ),
                ashroot::migration::from::<crate::schema::v1::Locks, _>(
                    ashroot::migration::Reindex
                ),
            );
            let target = ashroot::migration::migrate::<
                crate::schema::v1::Fleet,
                crate::schema::v2::Fleet,
                _,
            >(upgrade, source, resources, maps, limits);
            new.fleet.attach(upgrade.scope(), target)?;
            Ok(())
        },
    )?;
    Ok(actor)
}

#[cfg(feature = "v2-engine")]
fn to_people(
    row: &crate::api::Row,
    sink: &mut ashroot::migration::Sink<'_, '_, crate::schema::v2::People>,
) -> ashroot::Result<()> {
    use cdk_rsx_collections::hylix::ownership;
    ownership::scope(|owners| {
        sink.store(crate::api::Row::from_owned_fields(
            owners,
            crate::api::RowFields {
                a: owners.plain(row.a),
                b: owners.plain(row.b),
                score: owners.plain(row.score),
                name: owners.plain(row.name),
            },
        ))
    })
}
#[cfg(feature = "v2-engine")]
fn to_cars(
    row: &crate::api::Row,
    sink: &mut ashroot::migration::Sink<'_, '_, crate::schema::v2::Cars>,
) -> ashroot::Result<()> {
    sink.store(*row)
}
#[cfg(feature = "v2-engine")]
fn to_passes(
    row: &crate::api::Row,
    sink: &mut ashroot::migration::Sink<'_, '_, crate::schema::v2::Passes>,
) -> ashroot::Result<()> {
    sink.store(*row)
}

#[cfg(feature = "v3")]
macro_rules! upgrade_v3 {
    ($name:ident,$source:ident) => {
        pub(super) fn $name(
            source: cdk_rsx_store::Actor<$source::Memory>,
            resources: &ashroot::backend::Resources,
        ) -> ashroot::Result<cdk_rsx_store::Actor<v3::Memory>> {
            Ok(source.upgrade(
                &$source::KEY,
                &v3::KEY,
                |_, ()| Ok(()),
                |upgrade, old, new| {
                    let source = old
                        .fleet
                        .take(upgrade.scope())?
                        .ok_or(cdk_rsx_store::Error::NotInstalled)?;
                    #[cfg(feature = "mixed")]
                    let maps = ashroot::mappers!(
                        ashroot::migration::from::<crate::schema::$source::Passes, _>(
                            ashroot::migration::Recode(v3_pass)
                        ),
                        ashroot::migration::from::<crate::schema::$source::People, _>(
                            ashroot::migration::Recode(v3_person)
                        ),
                        ashroot::migration::New,
                        ashroot::migration::from::<crate::schema::$source::Cars, _>(
                            ashroot::migration::Recode(v3_car)
                        ),
                        ashroot::migration::New
                    );
                    #[cfg(not(feature = "mixed"))]
                    let maps = ashroot::mappers!(
                        ashroot::migration::from::<crate::schema::$source::Passes, _>(
                            ashroot::migration::Reindex
                        ),
                        ashroot::migration::from::<crate::schema::$source::People, _>(
                            ashroot::migration::Reindex
                        ),
                        ashroot::migration::New,
                        ashroot::migration::from::<crate::schema::$source::Cars, _>(
                            ashroot::migration::Recode(v3_car)
                        ),
                        ashroot::migration::New
                    );
                    let target = ashroot::migration::migrate::<
                        crate::schema::$source::Fleet,
                        crate::schema::v3::Fleet,
                        _,
                    >(
                        upgrade,
                        source,
                        resources,
                        maps,
                        ashroot::Limits {
                            rows: 2_000_000,
                            edges: 10_000_000,
                            bytes: 256 << 20,
                        },
                    );
                    new.fleet.attach(upgrade.scope(), target)?;
                    Ok(())
                },
            )?)
        }
    };
}
#[cfg(feature = "v3")]
upgrade_v3!(upgrade_v1_v3, v1);
#[cfg(feature = "v3")]
upgrade_v3!(upgrade_v2_v3, v2);
#[cfg(all(feature = "v3", feature = "mixed"))]
fn v3_person(
    row: &crate::api::Row,
    sink: &mut ashroot::migration::Sink<'_, '_, crate::schema::v3::People>,
) -> ashroot::Result<()> {
    cdk_rsx_collections::hylix::ownership::scope(|owners| {
        sink.store(crate::api::Row::from_owned_fields(
            owners,
            crate::api::RowFields {
                a: owners.plain(row.a),
                b: owners.plain(row.b),
                score: owners.plain(row.score),
                name: owners.plain(row.name),
            },
        ))
    })
}
#[cfg(all(feature = "v3", feature = "mixed"))]
fn v3_pass(
    row: &crate::api::Row,
    sink: &mut ashroot::migration::Sink<'_, '_, crate::schema::v3::Passes>,
) -> ashroot::Result<()> {
    sink.store(*row)
}
#[cfg(feature = "v3")]
fn v3_car(
    row: &crate::api::Row,
    sink: &mut ashroot::migration::Sink<'_, '_, crate::schema::v3::Cars>,
) -> ashroot::Result<()> {
    let row = crate::schema::v3::CarRow {
        has_owner: true,
        owner: if cfg!(feature = "v3-missing-parent") {
            u64::MAX
        } else {
            row.a
        },
        score: row.score,
        name: row.name,
    };
    #[cfg(feature = "v3-hylix-car")]
    {
        cdk_rsx_collections::hylix::ownership::scope(|o| sink.store(row.into_stable(o)))
    }
    #[cfg(not(feature = "v3-hylix-car"))]
    {
        sink.store(row)
    }
}
