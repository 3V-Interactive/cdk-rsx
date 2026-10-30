//! Native fixture recipes and deliberately invalid inputs, never guest readers.
use crate::{model, tripwire::*};
use serde::Serialize;

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
fn u32_at(bytes: &[u8], at: usize) -> usize {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
}
fn put(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}
#[derive(Serialize)]
pub struct BadPacket {
    pub name: &'static str,
    pub method: &'static str,
    pub hex: String,
    pub expected_code: Option<u8>,
}
pub fn malformed_packets() -> Vec<BadPacket> {
    let fixed = encode_fixed(&model::fixed_order(3, 9001, false));
    let variable = encode_variable(&model::variable_order(3, 9002, false));
    let mut result = Vec::new();
    let mut add = |name, method, bytes: Vec<u8>, code| {
        result.push(BadPacket {
            name,
            method,
            hex: hex(&bytes),
            expected_code: code,
        })
    };
    let address_start = FixedOrder::FIXED_LEN;
    let address_len = u32_at(&fixed, 20);
    let fixed_list = address_start + address_len;
    let variable_list = VariableOrder::FIXED_LEN + u32_at(&variable, 20);
    add(
        "outer-truncated",
        "order_fixed",
        fixed[..FixedOrder::FIXED_LEN - 1].to_vec(),
        None,
    );
    let mut bytes = fixed.clone();
    put(&mut bytes, 20, u32::MAX);
    add("outer-end-out-of-bounds", "order_fixed", bytes, None);
    let mut bytes = fixed.clone();
    bytes.drain(address_start + 3..address_start + address_len);
    put(&mut bytes, 20, 3);
    add(
        "nested-header-truncated",
        "order_fixed",
        bytes,
        Some(model::MALFORMED),
    );
    let mut bytes = fixed.clone();
    put(&mut bytes, address_start + 4, u32::MAX);
    add(
        "nested-end-out-of-bounds",
        "order_fixed",
        bytes,
        Some(model::MALFORMED),
    );
    let mut bytes = fixed.clone();
    bytes[address_start + Address::FIXED_LEN] = 255;
    add(
        "nested-city-bad-utf8",
        "order_fixed",
        bytes,
        Some(model::MALFORMED),
    );
    for (method, original, list) in [
        ("order_fixed", &fixed, fixed_list),
        ("order_variable", &variable, variable_list),
    ] {
        let mut bytes = original.clone();
        put(&mut bytes, list, 129);
        add(
            if method == "order_fixed" {
                "fixed-count-over-cap"
            } else {
                "variable-count-over-cap"
            },
            method,
            bytes,
            Some(model::MALFORMED),
        );
    }
    add(
        "fixed-stride-truncated",
        "order_fixed",
        fixed[..fixed.len() - 1].to_vec(),
        Some(model::MALFORMED),
    );
    let mut bytes = variable.clone();
    let first_end = u32_at(&variable, variable_list + 4) as u32;
    put(&mut bytes, variable_list + 8, first_end - 1);
    add(
        "list-ends-backward",
        "order_variable",
        bytes,
        Some(model::MALFORMED),
    );
    let mut bytes = variable.clone();
    put(&mut bytes, variable_list + 4, u32::MAX);
    add(
        "list-end-out-of-bounds",
        "order_variable",
        bytes,
        Some(model::MALFORMED),
    );
    let payload_start = variable_list + 4 + 2 * 4;
    let last_start = payload_start + u32_at(&variable, variable_list + 8);
    add(
        "last-child-truncated",
        "order_variable",
        variable[..last_start + Line::FIXED_LEN - 1].to_vec(),
        Some(model::MALFORMED),
    );
    let mut bytes = variable.clone();
    bytes[last_start + 20] = 2;
    add(
        "last-child-bad-bool",
        "order_variable",
        bytes,
        Some(model::MALFORMED),
    );
    let mut bytes = variable.clone();
    bytes[last_start + Line::FIXED_LEN] = 255;
    add(
        "last-child-label-bad-utf8",
        "order_variable",
        bytes,
        Some(model::MALFORMED),
    );
    let mut request = model::variable_order(3, 9003, false);
    request.items[2].quantity = 0;
    add(
        "last-item-domain-rejection",
        "order_variable",
        encode_variable(&request),
        Some(model::DOMAIN),
    );
    let mut request = model::fixed_order(3, 9004, false);
    request.items[2].unit_price = u64::MAX;
    add(
        "last-item-total-overflow",
        "order_fixed",
        encode_fixed(&request),
        Some(model::OVERFLOW),
    );
    let mut request = model::fixed_order(3, 9005, false);
    request.selected = u32::MAX;
    add(
        "selected-out-of-range",
        "order_fixed",
        encode_fixed(&request),
        Some(model::DOMAIN),
    );
    let mut bytes = variable.clone();
    bytes[8..16].fill(0);
    bytes[VariableOrder::FIXED_LEN..].fill(255);
    add(
        "budget-rejects-without-selecting-malformed-children",
        "order_variable",
        bytes,
        Some(model::BUDGET),
    );
    result
}
pub fn manifest() -> serde_json::Value {
    let mut schemas = serde_json::Map::new();
    let mut collect = |schema: [u8; 16], descriptor: &'static str| {
        let key = hex(&schema);
        if schemas.contains_key(&key) {
            return false;
        }
        schemas.insert(
            key,
            serde_json::json!({"schema":schema,"descriptor":descriptor}),
        );
        true
    };
    FixedOrder::visit_schemas(&mut collect);
    VariableOrder::visit_schemas(&mut collect);
    Report::visit_schemas(&mut collect);
    let mut cases = Vec::new();
    let mut id = 1u64;
    for count in [0, 1, 8, 32, 128] {
        for reject in [false, true] {
            for repetition in 0..8 {
                let fixed = model::fixed_order(count, id, reject);
                let mut input = serde_json::to_value(&fixed).unwrap();
                input["max_total"] = serde_json::json!(fixed.max_total.to_string());
                cases.push(serde_json::json!({"name":format!("fixed-{count}-{}-r{repetition}",if reject {"reject"} else {"full"}),
                "method":"order_fixed","kind":"fixed","count":count,"reject":reject,"repetition":repetition,"input":input,
                "tripwire_hex":hex(&encode_fixed(&fixed)),"wire_hex":hex(&cdk_rsx::wire::encode(&(fixed.clone(),),model::LIMITS).unwrap())}));
                id += 1;
                let variable = model::variable_order(count, id, reject);
                let mut input = serde_json::to_value(&variable).unwrap();
                input["max_total"] = serde_json::json!(variable.max_total.to_string());
                cases.push(serde_json::json!({"name":format!("variable-{count}-{}-r{repetition}",if reject {"reject"} else {"full"}),
                "method":"order_variable","kind":"variable","count":count,"reject":reject,"repetition":repetition,"input":input,
                "tripwire_hex":hex(&encode_variable(&variable)),"wire_hex":hex(&cdk_rsx::wire::encode(&(variable.clone(),),model::LIMITS).unwrap())}));
                id += 1;
            }
        }
    }
    let warmup = model::fixed_order(1, 70_000, false);
    let mut input = serde_json::to_value(&warmup).unwrap();
    input["max_total"] = serde_json::json!(warmup.max_total.to_string());
    serde_json::json!({"format":"tripwire-nested-lists-fixtures-v1","cases":cases,"malformed":malformed_packets(),
    "warmup":{"name":"warmup","method":"order_fixed","kind":"fixed","count":1,"reject":false,"input":input,
        "tripwire_hex":hex(&encode_fixed(&warmup)),"wire_hex":hex(&cdk_rsx::wire::encode(&(warmup,),model::LIMITS).unwrap())},
    "response":{"descriptor":Report::DESCRIPTOR,"schema":Report::SCHEMA},
    "schemas":schemas})
}
