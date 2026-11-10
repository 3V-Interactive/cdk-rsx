use crate::model;
#[cfg(target_family = "wasm")]
use crate::{authorized, finish, instructions};

#[cdk_rsx::tripwire::message]
pub struct Address {
    postal_code: u32,
    city: Text<64>,
    street: Text<96>,
}
#[cdk_rsx::tripwire::message]
pub struct FixedItem {
    sku: u64,
    quantity: u32,
    unit_price: u64,
    taxable: bool,
}
#[cdk_rsx::tripwire::message]
pub struct Line {
    sku: u64,
    quantity: u32,
    unit_price: u64,
    taxable: bool,
    label: Text<64>,
    note: Bytes<64>,
}
#[cdk_rsx::tripwire::message]
pub struct FixedOrder {
    request_id: u64,
    max_total: u64,
    selected: u32,
    address: Nested<Address>,
    items: List<FixedItem, 128>,
}
#[cdk_rsx::tripwire::message]
pub struct VariableOrder {
    request_id: u64,
    max_total: u64,
    selected: u32,
    address: Nested<Address>,
    items: List<Line, 128>,
}
#[cdk_rsx::tripwire::message]
pub struct Report {
    accepted: bool,
    code: u8,
    request_id: u64,
    count: u32,
    total: u64,
    selected_sku: u64,
    digest: u64,
    revision: u64,
    body_instructions: u64,
}

fn response(value: model::Report) -> [u8; Report::FIXED_LEN] {
    let mut bytes = [0; Report::FIXED_LEN];
    ReportArgs {
        accepted: value.accepted,
        code: value.code,
        request_id: value.request_id,
        count: value.count,
        total: value.total,
        selected_sku: value.selected_sku,
        digest: value.digest,
        revision: value.revision,
        body_instructions: value.body_instructions,
    }
    .encode_into(&mut bytes)
    .expect("compiled order reply");
    bytes
}

pub fn validate_fixed(request: FixedOrder<'_>) -> Result<model::Tally, u8> {
    if request.max_total() == 0 {
        return Err(model::BUDGET);
    }
    let address = request.address().map_err(|_| model::MALFORMED)?;
    let mut city_storage = [0; 64];
    let mut street_storage = [0; 96];
    let city = address
        .city()
        .map_err(|_| model::MALFORMED)?
        .read_into(&mut city_storage)
        .map_err(|_| model::MALFORMED)?;
    let street = address
        .street()
        .map_err(|_| model::MALFORMED)?
        .read_into(&mut street_storage)
        .map_err(|_| model::MALFORMED)?;
    let items = request.items().map_err(|_| model::MALFORMED)?;
    let selected = items
        .get(request.selected() as usize)
        .map_err(|_| model::MALFORMED)?
        .map(|item| item.sku())
        .unwrap_or(0);
    let mut tally = model::Tally::new(
        request.max_total(),
        items.len(),
        request.selected(),
        selected,
        address.postal_code(),
        city.as_bytes(),
        street.as_bytes(),
    )?;
    for item in items.iter() {
        let item = item.map_err(|_| model::MALFORMED)?;
        tally.item(
            item.sku(),
            item.quantity(),
            item.unit_price(),
            item.taxable().map_err(|_| model::MALFORMED)?,
            &[],
            &[],
        )?;
    }
    Ok(tally)
}
pub fn validate_variable(request: VariableOrder<'_>) -> Result<model::Tally, u8> {
    if request.max_total() == 0 {
        return Err(model::BUDGET);
    }
    let address = request.address().map_err(|_| model::MALFORMED)?;
    let mut city_storage = [0; 64];
    let mut street_storage = [0; 96];
    let city = address
        .city()
        .map_err(|_| model::MALFORMED)?
        .read_into(&mut city_storage)
        .map_err(|_| model::MALFORMED)?;
    let street = address
        .street()
        .map_err(|_| model::MALFORMED)?
        .read_into(&mut street_storage)
        .map_err(|_| model::MALFORMED)?;
    let items = request.items().map_err(|_| model::MALFORMED)?;
    let selected = items
        .get(request.selected() as usize)
        .map_err(|_| model::MALFORMED)?
        .map(|item| item.sku())
        .unwrap_or(0);
    let mut tally = model::Tally::new(
        request.max_total(),
        items.len(),
        request.selected(),
        selected,
        address.postal_code(),
        city.as_bytes(),
        street.as_bytes(),
    )?;
    for item in items.iter() {
        let item = item.map_err(|_| model::MALFORMED)?;
        let mut label_storage = [0; 64];
        let mut note_storage = [0; 64];
        let label = item
            .label()
            .map_err(|_| model::MALFORMED)?
            .read_into(&mut label_storage)
            .map_err(|_| model::MALFORMED)?;
        if label.is_empty() {
            return Err(model::DOMAIN);
        }
        let note = item
            .note()
            .map_err(|_| model::MALFORMED)?
            .read_into(&mut note_storage)
            .map_err(|_| model::MALFORMED)?;
        tally.item(
            item.sku(),
            item.quantity(),
            item.unit_price(),
            item.taxable().map_err(|_| model::MALFORMED)?,
            label.as_bytes(),
            note,
        )?;
    }
    Ok(tally)
}

#[cdk_rsx::update(tripwire, max_arg_bytes = model::MAX_REQUEST)]
fn order_fixed(request: FixedOrder<'_>) -> [u8; Report::FIXED_LEN] {
    let began = instructions();
    let id = request.request_id();
    let value = if authorized() {
        validate_fixed(request)
    } else {
        Err(model::UNAUTHORIZED)
    };
    response(finish(id, value, began))
}
#[cdk_rsx::update(tripwire, max_arg_bytes = model::MAX_REQUEST)]
fn order_variable(request: VariableOrder<'_>) -> [u8; Report::FIXED_LEN] {
    let began = instructions();
    let id = request.request_id();
    let value = if authorized() {
        validate_variable(request)
    } else {
        Err(model::UNAUTHORIZED)
    };
    response(finish(id, value, began))
}

#[cfg(not(target_family = "wasm"))]
pub fn encode_fixed(request: &model::FixedOrder) -> cdk_rsx::tripwire::Encoded {
    let items: Vec<_> = request
        .items
        .iter()
        .map(|item| FixedItemArgs {
            sku: item.sku,
            quantity: item.quantity,
            unit_price: item.unit_price,
            taxable: item.taxable,
        })
        .collect();
    FixedOrderArgs {
        request_id: request.request_id,
        max_total: request.max_total,
        selected: request.selected,
        address: AddressArgs {
            postal_code: request.address.postal_code,
            city: &request.address.city,
            street: &request.address.street,
        },
        items: &items,
    }
    .encode()
    .expect("bounded typed fixed order")
}
#[cfg(not(target_family = "wasm"))]
pub fn encode_variable(request: &model::VariableOrder) -> cdk_rsx::tripwire::Encoded {
    let items: Vec<_> = request
        .items
        .iter()
        .map(|item| LineArgs {
            sku: item.sku,
            quantity: item.quantity,
            unit_price: item.unit_price,
            taxable: item.taxable,
            label: &item.label,
            note: &item.note,
        })
        .collect();
    VariableOrderArgs {
        request_id: request.request_id,
        max_total: request.max_total,
        selected: request.selected,
        address: AddressArgs {
            postal_code: request.address.postal_code,
            city: &request.address.city,
            street: &request.address.street,
        },
        items: &items,
    }
    .encode()
    .expect("bounded typed variable order")
}

/// Child views borrow the original Source, never a temporary parent view.
/// They also cannot leave the source's synchronous callback:
/// ```compile_fail
/// use tripwire_nested_lists::tripwire::FixedOrder;
/// let bytes = vec![0; 64];
/// let escaped = FixedOrder::with_slice(&bytes, 65536, |order| order.address().unwrap()).unwrap();
/// let _ = escaped.postal_code();
/// ```
pub fn child_lifetime_contract() {}

#[cfg(test)]
mod tests;
