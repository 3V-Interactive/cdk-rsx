use cdk_rsx_ashroot::{Foreign, I0, I1, Restrict, Text, Unique, backend::Nyxus};
const POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
cdk_rsx_ashroot::record! { pub struct Zone { pub district: u64 } }
cdk_rsx_ashroot::record! { pub struct Closure { pub road: Text<96>, pub zone: u64 } }
cdk_rsx_ashroot::projection! { pub ByRoad for Closures[I1] -> Text<96> {
    dependencies: [POLICY], project: |row| Ok(Some(row.road)),
}}
cdk_rsx_ashroot::projection! { pub ByZone for Closures[I0] -> u64 {
    dependencies: [POLICY], project: |row| Ok(Some(row.zone)),
}}
// SAFETY: a zone is an immutable scalar record with its policy captured here.
cdk_rsx_ashroot::table! { unsafe pub Zones {
    key: u64, row: Zone, backend: Nyxus, position: I0,
    indexes: cdk_rsx_ashroot::list![], policy: POLICY,
}}
// SAFETY: closure fields have no mutable aliases. Their deterministic projections
// are covered by POLICY. Check the zone before testing road uniqueness.
cdk_rsx_ashroot::table! { unsafe pub Closures {
    key: u64, row: Closure, backend: Nyxus, position: I1,
    indexes: cdk_rsx_ashroot::list![Foreign<ByZone, Zones, Restrict>, Unique<ByRoad>], policy: POLICY,
}}
cdk_rsx_ashroot::database! { pub Tables { key: u64, tables: [Zones, Closures], policy: POLICY } }

// The parent can attach the directory, but only the directory can open its tables.
cdk_rsx_store::module_memory! {
    owner = crate::notices::directory, data = (), dependencies = [];
    pub struct Memory;
    pub struct Children {
        pub(in crate::notices::directory) tables: cdk_rsx_ashroot::Memory<Tables>,
    }
}
