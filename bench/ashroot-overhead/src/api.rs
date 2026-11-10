//! One bounded Wire protocol for every measured implementation.
use core::ops::Bound;

pub mod op {
    pub const EMPTY: u16 = 0;
    pub const READ: u16 = 1;
    pub const DB_WITH_ROW: u16 = 2;
    pub const TABLE_WITH_ROW: u16 = 3;
    pub const DB_CONTAINS: u16 = 4;
    pub const TABLE_CONTAINS: u16 = 5;
    pub const LEN: u16 = 6;
    pub const IS_EMPTY: u16 = 7;
    pub const SCAN_KEYS: u16 = 8;
    pub const ROWS: u16 = 9;
    pub const VISIT_ROWS: u16 = 10;
    pub const LOOKUP: u16 = 11;
    pub const INDEX_ROWS: u16 = 12;
    pub const INDEX_VIEW: u16 = 13;
    pub const QUERY_VIEW: u16 = 14;
    pub const INDEX_LEN: u16 = 15;
    pub const INDEX_IS_EMPTY: u16 = 16;
    pub const INDEX_FIRST: u16 = 17;
    pub const INDEX_SCAN: u16 = 18;
    pub const INDEX_ENTRIES: u16 = 19;
    pub const INSERT: u16 = 20;
    pub const REPLACE: u16 = 21;
    pub const UPSERT: u16 = 22;
    pub const UPDATE_WITH: u16 = 23;
    pub const INSERT_MANY: u16 = 24;
    pub const REPLACE_MANY: u16 = 25;
    pub const UPSERT_MANY: u16 = 26;
    pub const ATOMIC: u16 = 27;
    pub const ATOMIC_TRAP: u16 = 28;
    pub const REMOVE: u16 = 29;
    pub const REMOVE_EFFECTS: u16 = 30;
    pub const REMOVE_MANY: u16 = 31;
    pub const CLEAR_TABLE: u16 = 32;
    pub const CLEAR_ALL: u16 = 33;
    pub const BIND: u16 = 34;
    pub const MINIMA_ROOT: u16 = 35;
    pub const CREATE: u16 = 36;
    pub const PLANNER: u16 = 37;
    pub const PLAN_ACCESSORS: u16 = 38;
    pub const TEXT: u16 = 39;
    pub const KEY_CODEC: u16 = 40;
    pub const RESOURCE: u16 = 41;
    pub const ROWS_HINT: u16 = 42;
    pub const LOOKUP_HINT: u16 = 43;
    pub const ENTRIES_HINT: u16 = 44;
    pub const PRIMITIVE_PRIMARY: u16 = 100;
    pub const PRIMITIVE_INDEX: u16 = 101;
    pub const PRIMITIVE_COMPOSED: u16 = 102;
    pub const PRIMITIVE_VALIDATE: u16 = 103;
    pub const PRIMITIVE_PROJECT: u16 = 104;
    pub const PRIMITIVE_UNIQUE_MAP: u16 = 105;
    pub const PRIMITIVE_UNIQUE_SET: u16 = 106;
    pub const PRIMITIVE_SORTED_BUILD: u16 = 107;
    pub const PRIMITIVE_GROUPED_READ: u16 = 108;
}

pub mod table {
    pub const ZERO: u8 = 0;
    pub const ONE: u8 = 1;
    pub const FOUR: u8 = 2;
    pub const UNIQUE: u8 = 3;
    pub const SPARSE: u8 = 4;
    pub const PARENTS: u8 = 5;
    pub const CASCADE: u8 = 6;
    pub const RESTRICT: u8 = 7;
    pub const NULLABLE: u8 = 8;
    pub const CYCLE: u8 = 9;
    pub const COMPOSITE: u8 = 10;
    pub const CUSTOM: u8 = 11;
    pub const OWNED: u8 = 12;
    pub const MIG_REINDEX: u8 = 20;
    pub const MIG_RECODE: u8 = 21;
    pub const MIG_CONSUME: u8 = 22;
    pub const MIG_REMOVED: u8 = 23;
    pub const MIG_CHILD: u8 = 24;
    pub const MIG_NEW: u8 = 25;
    pub const MIG_SEED: u8 = 26;
}

#[cdk_rsx::dto]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub age: u64,
    pub name: String,
    pub country: u64,
    pub score: u64,
    pub owner: u64,
    pub car: u64,
    pub has_owner: bool,
    pub has_car: bool,
    pub enabled: bool,
    pub bonus: u64,
}

impl Row {
    pub fn seeded(id: u64) -> Self {
        Self {
            age: id.wrapping_mul(37) % 101,
            name: format!("user-{id:016x}"),
            country: id.wrapping_mul(17) % 13,
            score: id.wrapping_mul(43) % 1009,
            enabled: id % 3 != 0,
            ..Self::default()
        }
    }
}

#[cdk_rsx::dto]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Key {
    pub a: u64,
    pub b: u64,
    pub text: String,
}

#[cdk_rsx::dto]
#[derive(Clone, Debug, Default)]
pub struct Bounds {
    /// 0 unbounded, 1 included, 2 excluded. Fixture validation rejects others.
    pub lower_kind: u8,
    pub lower: Key,
    pub upper_kind: u8,
    pub upper: Key,
}
impl Bounds {
    pub fn map<K>(
        &self,
        mut key: impl FnMut(&Key) -> cdk_rsx_ashroot::Result<K>,
    ) -> cdk_rsx_ashroot::Result<(Bound<K>, Bound<K>)> {
        fn one<K>(kind: u8, key: impl FnOnce() -> cdk_rsx_ashroot::Result<K>) -> cdk_rsx_ashroot::Result<Bound<K>> {
            Ok(match kind {
                0 => Bound::Unbounded,
                1 => Bound::Included(key()?),
                2 => Bound::Excluded(key()?),
                _ => return Err(cdk_rsx_ashroot::Error::InvalidKey),
            })
        }
        Ok((
            one(self.lower_kind, || key(&self.lower))?,
            one(self.upper_kind, || key(&self.upper))?,
        ))
    }
}

#[cdk_rsx::dto]
#[derive(Clone, Copy, Debug)]
pub struct WorkLimits {
    pub rows: u32,
    pub edges: u32,
    pub bytes: u64,
}
impl Default for WorkLimits {
    fn default() -> Self {
        Self {
            rows: 1_000_000,
            edges: 4_000_000,
            bytes: 256 << 20,
        }
    }
}
impl WorkLimits {
    pub fn get(self) -> cdk_rsx_ashroot::Limits {
        cdk_rsx_ashroot::Limits {
            rows: self.rows as usize,
            edges: self.edges as usize,
            bytes: self.bytes as usize,
        }
    }
}

#[cdk_rsx::dto]
#[derive(Clone, Debug, Default)]
pub struct Request {
    pub op: u16,
    pub table: u8,
    pub index: u8,
    pub key: u64,
    pub row: Row,
    pub keys: Vec<u64>,
    pub rows: Vec<(u64, Row)>,
    pub bounds: Bounds,
    pub after: Option<(Key, u64)>,
    /// Returned items (after the optional filter).
    pub limit: u32,
    /// Examined candidates, or successful batch-prefix admission.
    pub visits: u32,
    /// 0 score-only; 1 full row; 2 copy/read owning body; 3 retain even scores.
    pub filter: u8,
    /// 0 no failure; otherwise refuse at this one-based mapper/factory visit.
    pub fail_at: u32,
    pub limits: WorkLimits,
    pub payload: Vec<u8>,
}

#[cdk_rsx::dto]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub code: u8,
    pub detail: u64,
    pub changed: u64,
    pub inserted: u64,
    pub replaced: u64,
    pub deleted: u64,
    pub nullified: u64,
    pub visited: u64,
    pub returned: u64,
    pub consumed: u64,
    pub digest: u64,
    pub failed_key: Option<u64>,
    pub hint_low: u64,
    pub hint_high: Option<u64>,
    pub api_instructions: u64,
    pub frame_instructions: u64,
}
impl Outcome {
    pub fn failure(error: cdk_rsx_ashroot::Error) -> Self {
        use cdk_rsx_ashroot::Error::*;
        let (code, detail) = match error {
            DuplicatePrimary => (1, 0),
            MissingRow => (2, 0),
            Unique { index } => (3, index as u64),
            MissingParent { table } => (4, table as u64),
            Restricted { table } => (5, table as u64),
            Limit => (6, 0),
            InvalidKey => (7, 0),
            Resource => (8, 0),
            Corrupt => (9, 0),
            Store(_) => (10, 0),
        };
        Self {
            code,
            detail,
            ..Self::default()
        }
    }
    pub fn unsupported() -> Self {
        Self {
            code: 250,
            ..Self::default()
        }
    }
    pub fn mix(&mut self, value: u64) {
        self.digest = self.digest.rotate_left(9).wrapping_mul(0x9e3779b185ebca87) ^ value;
    }
    /// Canonical observations are shared by both implementations. Reads never
    /// increase changed; every examined lookup ID includes a missing result.
    pub fn row(&mut self, id: u64, row: Option<&crate::model::Row>, kind: u8) -> bool {
        self.visited += 1;
        if kind == 3 && row.is_some_and(|r| r.score % 2 != 0) {
            return false;
        }
        self.returned += 1;
        self.mix(id);
        self.mix(row.is_some() as u64);
        if let Some(row) = row {
            row.digest(self, if kind == 0 { 0 } else { 1 });
        }
        true
    }
    pub fn entry(&mut self, key: &Key, id: u64) {
        self.entry_parts(key.a, key.b, &key.text, id);
    }
    pub fn entry_parts(&mut self, a: u64, b: u64, text: &str, id: u64) {
        self.visited += 1;
        self.returned += 1;
        self.mix(a);
        self.mix(b);
        self.mix(text.len() as u64);
        for b in text.bytes() {
            self.mix(b as u64)
        }
        self.mix(id);
    }
    pub fn row_versioned(
        &mut self,
        id: u64,
        row: Option<&crate::model::VersionedRow>,
        kind: u8,
    ) -> bool {
        let accepted = self.row(id, row.map(|r| &r.base), kind);
        if accepted && kind != 0 {
            if let Some(row) = row {
                self.mix(row.bonus)
            }
        }
        accepted
    }
    pub fn scalar(value: u64) -> Self {
        let mut out = Self {
            returned: 1,
            ..Self::default()
        };
        out.mix(value);
        out
    }
    pub fn key(&mut self, id: u64) {
        self.visited += 1;
        self.returned += 1;
        self.mix(id)
    }
}

#[cdk_rsx::dto]
#[derive(Clone, Copy, Debug, Default, cdk_rsx_engine_nyxus::NyxusData)]
pub struct Config {
    pub migration_mode: u8,
    pub migration_rows: u32,
    /// Bit0 missing final FK, bit1 trap after conversion, bit2 ordinary mapper refusal.
    pub fault: u8,
}

#[cdk_rsx::dto]
#[derive(Debug)]
pub struct Info {
    pub role: String,
    pub engine: String,
    pub version: u16,
    pub tables: Vec<u8>,
}

#[cdk_rsx::dto]
#[derive(Debug)]
pub struct Snapshot {
    pub tables: Vec<(u8, Vec<(u64, Row)>)>,
    pub indexes: Vec<(u8, u8, Vec<(Key, u64)>)>,
    pub truncated: bool,
}

pub fn table_ids() -> Vec<u8> {
    let mut ids = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 20, 21, 22, 24];
    if cfg!(feature = "v2") {
        ids.extend([25, 26])
    } else {
        ids.push(23)
    }
    if !cfg!(feature = "minima") {
        ids.push(12)
    }
    ids.sort_unstable();
    ids
}
/// Oracle inspection metadata, independent of private physical table positions.
pub fn ordered_indexes(table: u8) -> u8 {
    match table {
        0 | 11 | 25 | 26 | 240 | 242 | 243 | 244 | 245 => 0,
        1 | 4 | 5 | 7 | 23 | 24 => 1,
        3 | 6 | 9 => 2,
        8 => 3,
        2 | 12 | 21 | 22 | 241 | 246 => 4,
        10 => 1,
        20 => {
            if cfg!(feature = "v2") {
                3
            } else {
                1
            }
        }
        _ => 0,
    }
}

pub fn counter() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::performance_counter(0)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}
