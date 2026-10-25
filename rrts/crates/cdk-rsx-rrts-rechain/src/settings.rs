#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub record: bool,
    pub max_payload_bytes: u32,
    pub max_local_records: u64,
    pub max_local_bytes: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            record: true,
            max_payload_bytes: 1_000_000,
            max_local_records: 1_000_000,
            max_local_bytes: 1_000_000_000,
        }
    }
}

pub struct ChainConfig<'a> {
    pub id: u8,
    pub name: &'a str,
    pub description: &'a str,
    pub limits: Limits,
}
