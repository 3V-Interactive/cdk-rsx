use super::{Fixed, Int, Nat};
use crate::{Registry, Schema, WireType};
use ic_wire::typescript::{
    GenerationError, SchemaContext, SchemaLimits, SchemaRegistry, ValidatedRegistry, Wire,
};
use serde_json::json;
use std::collections::BTreeMap;

const PRINCIPAL: &str = "cdkRsxPrincipal";
const NAT: &str = "cdkRsxNat";
const INT: &str = "cdkRsxInt";
const IEEE754: &str = "cdkRsxIeee754";

impl<T: WireType> Wire for Fixed<T> {
    fn schema(context: &mut SchemaContext) -> Result<Schema, GenerationError> {
        let mut registry = Registry::default();
        let root = T::wire_type(&mut registry);
        // A back edge to the root already has a name in the upstream graph,
        // even for a hand-written WireType using Registry::define.
        if root["k"] == "ref"
            && let Some(name) = root["name"].as_str()
        {
            registry
                .recursive
                .insert(name.into(), SchemaContext::describe::<Self>);
        }
        fixed_schema(root, &registry, context, &mut 65_536, 0)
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
    registry: &Registry,
    context: &mut SchemaContext,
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
            let name = node["name"].as_str().ok_or(GenerationError::Schema)?;
            if depth > 0
                && let Some(project) = registry.recursive.get(name)
            {
                return project(context);
            }
            let schema = registry.types.get(name).ok_or(GenerationError::Schema)?;
            return fixed_schema(schema.clone(), registry, context, remaining, depth + 1);
        }
        Some("principal") => return Ok(json!({"k":"bytes", "max":29, "check":PRINCIPAL})),
        Some("nat") => return Ok(json!({"k":"bytes", "check":NAT})),
        Some("int") => return Ok(int_schema()),
        Some("float") if node.get("allowNonFinite").is_some() => {
            if node["allowNonFinite"] != true
                || !matches!(node["bits"].as_u64(), Some(32 | 64))
                || ["min", "max", "check"]
                    .iter()
                    .any(|key| node.get(key).is_some())
            {
                return Err(GenerationError::Schema);
            }
            node.as_object_mut().unwrap().remove("allowNonFinite");
            node["check"] = json!(IEEE754);
        }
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
    let child = |value: &mut Schema| {
        *value = fixed_schema(
            std::mem::take(value),
            registry,
            context,
            remaining,
            depth + 1,
        )?;
        Ok(())
    };
    match &mut node {
        Schema::Object(fields) => fields.values_mut().try_for_each(child)?,
        Schema::Array(items) => items.iter_mut().try_for_each(child)?,
        _ => {}
    }
    Ok(node)
}

/// Import the exact upstream projection into the SDK's logical schema registry.
/// The domain tags describe SDK values before the client lowers them to bytes.
pub fn schema_for<T: Wire>(registry: &mut Registry) -> Schema {
    registry.define_evolving::<T>(|| {
        let schema = project::<T>()
            .and_then(|graph| graph.metadata_json())
            .expect("valid evolving Wire schema");
        let mut values: BTreeMap<String, Schema> =
            serde_json::from_str(&schema).expect("upstream Wire schema metadata is valid JSON");
        values.values_mut().for_each(restore_domain);
        values
    })
}

fn project<T: Wire>() -> Result<ValidatedRegistry, GenerationError> {
    let limits = SchemaLimits::default();
    // Keep inline metadata for ordinary payloads. Inline projection rejects
    // cycles; only the named collector can represent recursive references.
    match ValidatedRegistry::from_type::<T>("Value", limits) {
        Err(GenerationError::Schema) => {
            let mut registry = SchemaRegistry::new(limits)?;
            registry.register::<T>("Value")?;
            registry.finish()
        }
        result => result,
    }
}

fn restore_domain(node: &mut Schema) {
    let domain = match node["check"].as_str() {
        Some(PRINCIPAL) => Some("principal"),
        Some(NAT) => Some("nat"),
        Some(INT) => Some("int"),
        Some(IEEE754) if node["k"] == "float" => {
            node.as_object_mut().unwrap().remove("check");
            node["allowNonFinite"] = json!(true);
            return;
        }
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
