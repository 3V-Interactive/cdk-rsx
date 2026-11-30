use super::{AUXILIARY, ECONOMIC, Envelope, TRANSFER, encode};

const FEE: u8 = 2;
const NOTE: u8 = 3;

#[derive(ic_wire::Wire)]
pub struct Transfer {
    pub amount: u64,
    #[wire(id = 1)]
    pub memo: Option<u32>,
}

impl Transfer {
    pub fn new(amount: u64) -> Self {
        Self { amount, memo: None }
    }
}

#[derive(ic_wire::Wire)]
struct Value {
    amount: u64,
}

pub fn note(amount: u64) -> Result<Envelope, String> {
    encode(AUXILIARY, NOTE, &Value { amount })
}

pub fn fee(amount: u64) -> Result<Envelope, String> {
    encode(ECONOMIC, FEE, &Value { amount })
}

pub fn invalid_transfer() -> Envelope {
    Envelope {
        group: ECONOMIC,
        kind: TRANSFER,
        body: vec![0xff],
    }
}

pub(super) fn project(record: &Envelope) -> Result<Option<u64>, String> {
    match (record.group, record.kind) {
        (ECONOMIC, TRANSFER) => Ok(Some(record.decode::<Transfer>()?.amount)),
        (AUXILIARY, NOTE) | (ECONOMIC, FEE) => Ok(Some(record.decode::<Value>()?.amount)),
        _ => Ok(None),
    }
}
