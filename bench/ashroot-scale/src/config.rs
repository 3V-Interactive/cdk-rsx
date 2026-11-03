//! Compile-time fixture axes; these are not Ashroot library limits.
#[cfg(not(any(feature = "tables0", feature = "tables1", feature = "tables10", feature = "tables25", feature = "tables50", feature = "tables100")))]
compile_error!("select one tables0/tables1/tables10/tables25/tables50/tables100 feature");
#[cfg(not(any(feature = "indexes0", feature = "indexes4", feature = "indexes8")))]
compile_error!("select one indexes0/indexes4/indexes8 feature");
#[cfg(all(feature = "hylix", feature = "minima"))]
compile_error!("select at most one stable engine");
#[cfg(feature = "tables0")] pub const TABLES: usize = 0;
#[cfg(feature = "tables1")] pub const TABLES: usize = 1;
#[cfg(feature = "tables10")] pub const TABLES: usize = 10;
#[cfg(feature = "tables25")] pub const TABLES: usize = 25;
#[cfg(feature = "tables50")] pub const TABLES: usize = 50;
#[cfg(feature = "tables100")] pub const TABLES: usize = 100;
#[cfg(feature = "indexes0")] pub const INDEXES: usize = 0;
#[cfg(feature = "indexes4")] pub const INDEXES: usize = 4;
#[cfg(feature = "indexes8")] pub const INDEXES: usize = 8;
pub const RELATIONS: bool = cfg!(feature = "relations");
pub const REPEATED: bool = cfg!(feature = "repeated");
#[cfg(all(feature="api10",feature="api100"))]
compile_error!("select at most one api10/api100 feature");
pub const EXTRA_METHODS:u16=if cfg!(feature="api100"){100}else if cfg!(feature="api10"){10}else{0};
pub const PUBLIC_METHODS:u16=7+EXTRA_METHODS;
pub const NAMED_DTOS:u16=8+2*EXTRA_METHODS;
pub const VERSION: u8 = if cfg!(feature = "v2") { 2 } else { 1 };
pub const MAX_BATCH: u16 = 128;
pub const MAX_PAGE: u16 = 100;
pub const POLICY: [u8; 32] = {
    let mut bytes = [0u8; 32];
    bytes[0] = TABLES as u8;
    bytes[1] = INDEXES as u8;
    bytes[2] = RELATIONS as u8;
    bytes[3] = REPEATED as u8;
    // Version is owned by the explicit memory generations, not shared rows.
    cdk_rsx_memory_abi::semantic_contract("ashroot-scale-config-v1", &[], &[bytes])
};
pub const fn target(table: usize) -> Option<(usize, u8)> {
    if !RELATIONS { return None; }
    let parent = table - table % 4;
    match table % 4 {
        0 if table + 1 < TABLES => Some((table + 1, 1)),
        1 => Some((parent, 1)),
        2 => Some((parent, if VERSION == 2 { 1 } else { 2 })),
        3 => Some((parent, 3)),
        _ => None,
    }
}
pub const fn relation_count() -> usize {
    let mut i = 0; let mut count = 0;
    while i < TABLES { if target(i).is_some() { count += 1; } i += 1; }
    count
}
