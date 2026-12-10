use serde::{Deserialize, Serialize};

pub const MAX_ITEMS: usize = 128;
pub const MAX_REQUEST: usize = 64 * 1024;
pub const LIMITS: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: MAX_REQUEST,
    allocation: 1024 * 1024,
    nodes: 8192,
    depth: 16,
};
pub const UNAUTHORIZED: u8 = 1;
pub const BUDGET: u8 = 2;
pub const MALFORMED: u8 = 3;
pub const DOMAIN: u8 = 4;
pub const OVERFLOW: u8 = 5;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, cdk_rsx::WireType)]
pub struct Address {
    pub postal_code: u32,
    pub city: String,
    pub street: String,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, cdk_rsx::WireType)]
pub struct FixedItem {
    pub sku: u64,
    pub quantity: u32,
    pub unit_price: u64,
    pub taxable: bool,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, cdk_rsx::WireType)]
pub struct Line {
    pub sku: u64,
    pub quantity: u32,
    pub unit_price: u64,
    pub taxable: bool,
    pub label: String,
    #[serde(with = "serde_bytes")]
    pub note: Vec<u8>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, cdk_rsx::WireType)]
pub struct FixedOrder {
    pub request_id: u64,
    pub max_total: u64,
    pub selected: u32,
    pub address: Address,
    pub items: Vec<FixedItem>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, cdk_rsx::WireType)]
pub struct VariableOrder {
    pub request_id: u64,
    pub max_total: u64,
    pub selected: u32,
    pub address: Address,
    pub items: Vec<Line>,
}
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, cdk_rsx::WireType)]
pub struct Snapshot {
    pub revision: u64,
    pub units: u64,
    pub total: u64,
    pub digest: u64,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, cdk_rsx::WireType)]
pub struct Report {
    pub accepted: bool,
    pub code: u8,
    pub request_id: u64,
    pub count: u32,
    pub total: u64,
    pub selected_sku: u64,
    pub digest: u64,
    pub revision: u64,
    pub body_instructions: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Tally {
    pub count: u32,
    pub units: u64,
    pub total: u64,
    pub selected_sku: u64,
    pub digest: u64,
    budget: u64,
}
impl Tally {
    pub fn new(
        budget: u64,
        count: usize,
        selected: u32,
        selected_sku: u64,
        postal_code: u32,
        city: &[u8],
        street: &[u8],
    ) -> Result<Self, u8> {
        if budget == 0 {
            return Err(BUDGET);
        }
        if count > MAX_ITEMS
            || (count == 0 && selected != 0)
            || (count != 0 && selected as usize >= count)
            || postal_code == 0
            || postal_code > 999_999
            || city.is_empty()
            || city.len() > 64
            || street.is_empty()
            || street.len() > 96
        {
            return Err(DOMAIN);
        }
        let mut value = Self {
            count: 0,
            units: 0,
            total: 0,
            selected_sku,
            digest: 0xcbf2_9ce4_8422_2325,
            budget,
        };
        value.bytes(&postal_code.to_le_bytes());
        value.field(city);
        value.field(street);
        Ok(value)
    }
    fn bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.digest = (self.digest ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
        }
    }
    fn field(&mut self, bytes: &[u8]) {
        self.bytes(&(bytes.len() as u32).to_le_bytes());
        self.bytes(bytes);
    }
    pub fn item(
        &mut self,
        sku: u64,
        quantity: u32,
        unit_price: u64,
        taxable: bool,
        label: &[u8],
        note: &[u8],
    ) -> Result<(), u8> {
        if sku == 0 || quantity == 0 || quantity > 1000 || label.len() > 64 || note.len() > 64 {
            return Err(DOMAIN);
        }
        let line = u64::from(quantity)
            .checked_mul(unit_price)
            .ok_or(OVERFLOW)?;
        let tax = if taxable { line / 20 } else { 0 };
        self.total = self
            .total
            .checked_add(line)
            .and_then(|n| n.checked_add(tax))
            .ok_or(OVERFLOW)?;
        if self.total > self.budget {
            return Err(BUDGET);
        }
        self.units = self
            .units
            .checked_add(u64::from(quantity))
            .ok_or(OVERFLOW)?;
        self.count += 1;
        self.bytes(&sku.to_le_bytes());
        self.bytes(&quantity.to_le_bytes());
        self.bytes(&unit_price.to_le_bytes());
        self.bytes(&[u8::from(taxable)]);
        self.field(label);
        self.field(note);
        Ok(())
    }
}
pub fn validate_fixed(request: &FixedOrder) -> Result<Tally, u8> {
    if request.max_total == 0 {
        return Err(BUDGET);
    }
    let selected = request
        .items
        .get(request.selected as usize)
        .map(|v| v.sku)
        .unwrap_or(0);
    let mut result = Tally::new(
        request.max_total,
        request.items.len(),
        request.selected,
        selected,
        request.address.postal_code,
        request.address.city.as_bytes(),
        request.address.street.as_bytes(),
    )?;
    for item in &request.items {
        result.item(
            item.sku,
            item.quantity,
            item.unit_price,
            item.taxable,
            &[],
            &[],
        )?;
    }
    Ok(result)
}
pub fn validate_variable(request: &VariableOrder) -> Result<Tally, u8> {
    if request.max_total == 0 {
        return Err(BUDGET);
    }
    let selected = request
        .items
        .get(request.selected as usize)
        .map(|v| v.sku)
        .unwrap_or(0);
    let mut result = Tally::new(
        request.max_total,
        request.items.len(),
        request.selected,
        selected,
        request.address.postal_code,
        request.address.city.as_bytes(),
        request.address.street.as_bytes(),
    )?;
    for item in &request.items {
        if item.label.is_empty() {
            return Err(DOMAIN);
        }
        result.item(
            item.sku,
            item.quantity,
            item.unit_price,
            item.taxable,
            item.label.as_bytes(),
            &item.note,
        )?;
    }
    Ok(result)
}
pub fn address() -> Address {
    Address {
        postal_code: 8001,
        city: "Zürich".into(),
        street: "42 Rust Road".into(),
    }
}
pub fn fixed_order(count: usize, id: u64, reject: bool) -> FixedOrder {
    FixedOrder {
        request_id: id,
        max_total: if reject { 0 } else { u64::MAX },
        selected: (count / 2) as u32,
        address: address(),
        items: (0..count)
            .map(|i| FixedItem {
                sku: 1000 + i as u64,
                quantity: 1 + i as u32 % 5,
                unit_price: 100 + i as u64 * 7,
                taxable: i % 2 == 0,
            })
            .collect(),
    }
}
pub fn variable_order(count: usize, id: u64, reject: bool) -> VariableOrder {
    let fixed = fixed_order(count, id, reject);
    VariableOrder {
        request_id: id,
        max_total: fixed.max_total,
        selected: fixed.selected,
        address: fixed.address,
        items: fixed
            .items
            .into_iter()
            .enumerate()
            .map(|(i, item)| Line {
                sku: item.sku,
                quantity: item.quantity,
                unit_price: item.unit_price,
                taxable: item.taxable,
                label: format!("item-{i}-λ"),
                note: (0..i % 17).map(|j| (i * 31 + j * 17) as u8).collect(),
            })
            .collect(),
    }
}
