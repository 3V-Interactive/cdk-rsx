use super::{Fixed, Int, Nat};
use crate::{Registry, Schema, WireType};
use ic_wire::typescript::{GenerationError, SchemaContext, SchemaLimits, ValidatedRegistry, Wire};
use serde_json::json;
use std::collections::BTreeMap;

const PRINCIPAL: &str = "cdkRsxPrincipal";
const NAT: &str = "cdkRsxNat";
const INT: &str = "cdkRsxInt";

impl<T: WireType> Wire for Fixed<T> {
    fn schema(_: &mut SchemaContext) -> Result<Schema, GenerationError> {
        let mut registry = Registry::default();
        let root = T::wire_type(&mut registry);
        fixed_schema(root, &registry.types, &mut 65_536, 0)
    }
}

impl<T: WireType> WireType for Fixed<T> {
    fn wire_type(registry: &mut Registry) -> Schema {
        T::wire_type(registry)
    }
}

impl Wire for Nat {
    fn schema(_: &mut SchemaContext) -> Result<Schema, GenerationError> {
        Ok(json!({"k":"bytes", "check":NAT}))
    }
}

impl Wire for Int {
    fn schema(_: &mut SchemaContext) -> Result<Schema, GenerationError> {
        Ok(int_schema())
    }
}

fn int_schema() -> Schema {
    json!({"k":"tuple", "items":[{"k":"bool"},{"k":"bytes"}], "fixed":true, "check":INT})
}

fn fixed_schema(
    mut node: Schema,
    types: &BTreeMap<String, Schema>,
    remaining: &mut usize,
    depth: usize,
) -> Result<Schema, GenerationError> {
    if depth > 128 {
        return Err(GenerationError::Complexity);
    }
    *remaining = remaining
        .checked_sub(1)
        .ok_or(GenerationError::Complexity)?;
    match node["k"].as_str() {
        Some("ref") => {
            let schema = node["name"]
                .as_str()
                .and_then(|name| types.get(name))
                .ok_or(GenerationError::Schema)?;
            return fixed_schema(schema.clone(), types, remaining, depth + 1);
        }
        Some("principal") => return Ok(json!({"k":"bytes", "max":29, "check":PRINCIPAL})),
        Some("nat") => return Ok(json!({"k":"bytes", "check":NAT})),
        Some("int") => return Ok(int_schema()),
        Some("packed-i16") => {
            node["k"] = json!("packed");
            node["word"] = json!("i16");
        }
        Some("record" | "tuple") => node["fixed"] = json!(true),
        Some("extension-record" | "extension-tuple" | "open-variant" | "recover") => {
            return Err(GenerationError::Schema);
        }
        _ => {}
    }
    match &mut node {
        Schema::Object(fields) => {
            for value in fields.values_mut() {
                *value = fixed_schema(std::mem::take(value), types, remaining, depth + 1)?;
            }
        }
        Schema::Array(items) => {
            for value in items {
                *value = fixed_schema(std::mem::take(value), types, remaining, depth + 1)?;
            }
        }
        _ => {}
    }
    Ok(node)
}

/// Import the exact upstream projection into the SDK's logical schema registry.
/// The domain tags describe SDK values before the client lowers them to bytes.
pub fn schema_for<T: Wire>(registry: &mut Registry) -> Schema {
    registry.define::<T>(|_| {
        let schema = ValidatedRegistry::from_type::<T>("Value", SchemaLimits::default())
            .and_then(|graph| graph.metadata_json())
            .expect("valid evolving Wire schema");
        let mut values: BTreeMap<String, Schema> =
            serde_json::from_str(&schema).expect("upstream Wire schema metadata is valid JSON");
        let mut value = values.remove("Value").expect("evolving Wire schema root");
        restore_domain(&mut value);
        value
    })
}

fn restore_domain(node: &mut Schema) {
    let domain = match node["check"].as_str() {
        Some(PRINCIPAL) => Some("principal"),
        Some(NAT) => Some("nat"),
        Some(INT) => Some("int"),
        _ => None,
    };
    if let Some(domain) = domain {
        *node = json!({"k":domain});
        return;
    }
    match node {
        Schema::Object(fields) => fields.values_mut().for_each(restore_domain),
        Schema::Array(items) => items.iter_mut().for_each(restore_domain),
        _ => {}
    }
}
