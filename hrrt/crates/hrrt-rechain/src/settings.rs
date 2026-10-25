#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Retention {
    pub after_records: u64,
    pub settle_records: u64,
    pub after_bytes: Option<u64>,
    pub settle_bytes: u64,
    pub after_nanos: Option<u64>,
    pub delay_nanos: u64,
    pub batch_records: u16,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub record: bool,
    pub max_payload_bytes: u32,
    pub max_local_records: u64,
    pub max_local_bytes: u64,
    pub archive: Option<Retention>,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            record: true,
            max_payload_bytes: 1_000_000,
            max_local_records: 1_000_000,
            max_local_bytes: 1_000_000_000,
            archive: None,
        }
    }
}

pub struct ChainConfig<'a> {
    pub id: u8,
    pub name: &'a str,
    pub description: &'a str,
    pub limits: Limits,
}
