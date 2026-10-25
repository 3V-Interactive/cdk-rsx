//! Identical scalar business rules, transport types and initial values for every control.
use candid::{CandidType, Deserialize};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub enum Rejection {
    InvalidRequest,
    MissingAccount,
    MissingStock,
    InsufficientBalance,
    OutOfStock,
    Overflow,
}
#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub enum Decision {
    Applied(u64),
    Duplicate(u64),
    Rejected(Rejection),
}
#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub struct Preview {
    pub balance: Option<u64>,
    pub stock: Vec<Option<u64>>,
    pub price: u64,
    pub receipt: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub struct Inspection {
    pub balances: Vec<Option<u64>>,
    pub stock: Vec<Option<u64>>,
    pub receipts: Vec<Option<u64>>,
    pub counts: [u64; 3],
}

/// An owning service's scalar table operations; persistence failures remain separate from business rejection.
pub trait ReadTables {
    type Error;
    fn balance(&self, id: u64) -> Result<Option<u64>, Self::Error>;
    fn stock(&self, id: u64) -> Result<Option<u64>, Self::Error>;
    fn receipt(&self, id: u64) -> Result<Option<u64>, Self::Error>;
}
pub trait Tables: ReadTables {
    fn set_balance(&self, id: u64, value: u64) -> Result<(), Self::Error>;
    fn set_stock(&self, id: u64, value: u64) -> Result<(), Self::Error>;
    fn set_receipt(&self, id: u64, value: u64) -> Result<(), Self::Error>;
}
pub fn balance(id: u64) -> u64 {
    1_000_000 + id % 1000
}
pub fn stock(id: u64) -> u64 {
    1000 + id % 100
}
pub fn receipt(id: u64) -> u64 {
    id.wrapping_mul(17).wrapping_add(23)
}
pub fn price(sku: u64) -> u64 {
    10 + sku % 90
}
pub fn receipt_count(accounts: u64) -> u64 {
    (accounts / 10).max(10)
}
pub fn population(size: u64) -> Vec<u64> {
    let mut keys: Vec<_> = (0..size).map(|i| 2 * i).collect();
    let mut state = 0x243f6a8885a308d3u64;
    for i in (1..keys.len()).rev() {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        keys.swap(i, (state % (i as u64 + 1)) as usize);
    }
    keys
}
pub fn transfer<T: Tables>(
    db: &T,
    from: u64,
    to: u64,
    amount: u64,
    id: u64,
) -> Result<Decision, T::Error> {
    if let Some(saved) = db.receipt(id)? {
        return Ok(Decision::Duplicate(saved));
    }
    if from == to || amount == 0 {
        return Ok(Decision::Rejected(Rejection::InvalidRequest));
    }
    let (Some(a), Some(b)) = (db.balance(from)?, db.balance(to)?) else {
        return Ok(Decision::Rejected(Rejection::MissingAccount));
    };
    let Some(a) = a.checked_sub(amount) else {
        return Ok(Decision::Rejected(Rejection::InsufficientBalance));
    };
    let Some(b) = b.checked_add(amount) else {
        return Ok(Decision::Rejected(Rejection::Overflow));
    };
    let saved = a ^ b.rotate_left(17) ^ amount.rotate_left(37) ^ id;
    db.set_balance(from, a)?;
    db.set_balance(to, b)?;
    db.set_receipt(id, saved)?;
    Ok(Decision::Applied(saved))
}
pub fn checkout<T: Tables>(
    db: &T,
    buyer: u64,
    skus: &[u64],
    id: u64,
) -> Result<Decision, T::Error> {
    if let Some(saved) = db.receipt(id)? {
        return Ok(Decision::Duplicate(saved));
    }
    if skus.is_empty()
        || skus.len() > 8
        || skus.iter().enumerate().any(|(i, k)| skus[..i].contains(k))
    {
        return Ok(Decision::Rejected(Rejection::InvalidRequest));
    }
    let Some(balance) = db.balance(buyer)? else {
        return Ok(Decision::Rejected(Rejection::MissingAccount));
    };
    let mut remaining = [0; 8];
    let mut total = 0;
    for (i, &sku) in skus.iter().enumerate() {
        let Some(count) = db.stock(sku)? else {
            return Ok(Decision::Rejected(Rejection::MissingStock));
        };
        let Some(next) = count.checked_sub(1) else {
            return Ok(Decision::Rejected(Rejection::OutOfStock));
        };
        remaining[i] = next;
        total += price(sku);
    }
    let Some(balance) = balance.checked_sub(total) else {
        return Ok(Decision::Rejected(Rejection::InsufficientBalance));
    };
    let saved = balance ^ total.rotate_left(17) ^ id;
    for (i, &sku) in skus.iter().enumerate() {
        db.set_stock(sku, remaining[i])?;
    }
    db.set_balance(buyer, balance)?;
    db.set_receipt(id, saved)?;
    Ok(Decision::Applied(saved))
}
pub fn preview<T: ReadTables>(
    db: &T,
    buyer: u64,
    skus: &[u64],
    id: u64,
) -> Result<Preview, T::Error> {
    assert!(skus.len() <= 8);
    Ok(Preview {
        balance: db.balance(buyer)?,
        stock: skus
            .iter()
            .map(|k| db.stock(*k))
            .collect::<Result<_, _>>()?,
        price: skus.iter().map(|k| price(*k)).sum(),
        receipt: db.receipt(id)?,
    })
}
