use super::{ECONOMIC, Envelope, TRANSFER};

#[derive(ic_wire::Wire)]
pub struct Transfer {
    pub amount: u64,
}

impl Transfer {
    pub fn new(amount: u64) -> Self {
        Self { amount }
    }
}

pub(super) fn project(record: &Envelope) -> Result<Option<u64>, String> {
    match (record.group, record.kind) {
        (ECONOMIC, TRANSFER) => Ok(Some(record.decode::<Transfer>()?.amount)),
        _ => Ok(None),
    }
}
