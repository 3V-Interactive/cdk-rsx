//! Native build-time Wire interface descriptions. No registry is linked into Wasm.
use crate::wire::{Limits, Registry, Schema, WireType};
#[doc(hidden)]
pub use inventory;
use serde_json::json;
#[doc(hidden)]
pub struct Method {
    pub package: &'static str,
    pub name: &'static str,
    pub mode: &'static str,
    pub request_limits: Limits,
    pub response_limits: Limits,
    pub signature: fn(&mut Registry) -> (Schema, Schema),
}
inventory::collect!(Method);

/// Metadata for the sparse tuple which frames an evolved request or reply.
#[doc(hidden)]
pub fn evolution_tuple(items: Vec<Schema>) -> Schema {
    json!({"k":"extension-tuple","items":items,"extensions":[],"projected":true})
}
/// Explicit build-time export for a binary payload outside a typed method
/// signature, such as the body of a standard IC HTTP gateway response.
/// Register only under `cfg(not(target_family = "wasm"))`, like `Method`.
pub struct PayloadType {
    pub package: &'static str,
    pub name: &'static str,
    pub schema: fn(&mut Registry) -> Schema,
}
inventory::collect!(PayloadType);
pub fn export<A: WireType>(package: &str, request_limits: Limits) -> Result<String, String> {
    export_interface(package, Some((A::wire_type, request_limits)))
}
pub fn export_service(package: &str) -> Result<String, String> {
    export_interface(package, None)
}
fn valid(limits: Limits) -> Result<(), String> {
    if limits.bytes == 0 {
        return Err("invalid Wire endpoint limits".into());
    }
    Ok(())
}
fn export_interface(
    package: &str,
    constructor: Option<(fn(&mut Registry) -> Schema, Limits)>,
) -> Result<String, String> {
    if let Some((_, limits)) = constructor {
        valid(limits)?;
    }
    let mut registry = Registry::default();
    let mut methods: Vec<_> = inventory::iter::<Method>
        .into_iter()
        .filter(|m| m.package == package)
        .collect();
    methods.sort_unstable_by_key(|m| m.name);
    for [a, b] in methods.array_windows::<2>() {
        if a.name == b.name {
            return Err(format!("duplicate Wire method: {}", a.name));
        }
    }
    let mut output = Vec::new();
    for m in methods {
        valid(m.request_limits)?;
        valid(m.response_limits)?;
        let (request, response) = (m.signature)(&mut registry);
        let metadata = json!({"name":m.name,"mode":m.mode,"request":request,"response":response,
            "requestBytes":m.request_limits.bytes,"responseBytes":m.response_limits.bytes});
        output.push(metadata);
    }
    let mut constructor = constructor.map(|(f, limits)| {
        json!({"request":evolution_tuple(vec![f(&mut registry)]),"requestBytes":limits.bytes})
    });
    let mut payloads: Vec<_> = inventory::iter::<PayloadType>
        .into_iter()
        .filter(|payload| payload.package == package)
        .collect();
    payloads.sort_unstable_by_key(|payload| payload.name);
    for [a, b] in payloads.array_windows::<2>() {
        if a.name == b.name {
            return Err(format!("duplicate Wire payload type: {}", a.name));
        }
    }
    // Collect every generated definition before publishing payload aliases, so a
    // later payload cannot overwrite an alias with the same generated TypeN name.
    let mut aliases = Vec::with_capacity(payloads.len());
    for payload in payloads {
        let established = registry.types.clone();
        let schema = (payload.schema)(&mut registry);
        if let Some((name, _)) = established
            .iter()
            .find(|(name, schema)| registry.types.get(*name) != Some(*schema))
        {
            return Err(format!(
                "Wire payload type modifies registered definition: {} ({name})",
                payload.name
            ));
        }
        aliases.push((payload.name, schema));
    }
    for (name, schema) in aliases {
        if registry.types.insert(name.into(), schema).is_some() {
            return Err(format!(
                "Wire payload type conflicts with registered type: {name}"
            ));
        }
    }
    let roots = output
        .iter_mut()
        .flat_map(|method| {
            method
                .as_object_mut()
                .unwrap()
                .iter_mut()
                .filter_map(|(key, schema)| {
                    matches!(key.as_str(), "request" | "response").then_some(schema)
                })
        })
        .chain(constructor.iter_mut().map(|value| &mut value["request"]));
    registry.deduplicate(roots);
    // Validate method identifiers before upstream schema generation so reserved
    // JS/TS keywords (such as `delete`) report the offending method name clearly.
    for method in &output {
        if let Some(name) = method["name"].as_str() {
            cdk_rsx_wire::typescript::validate_method_name(name)
                .map_err(|reason| format!("Wire interface: {reason}"))?;
            if registry.types.contains_key(name) {
                return Err(format!(
                    "Wire interface: method '{name}' conflicts with a registered Wire type name; rename the exported method or type"
                ));
            }
        }
    }
    // Validate schema references, supported shapes and client identifiers at build time.
    cdk_rsx_wire::typescript::generate_method_registry(
        &registry.types,
        &output,
        "./wire-runtime.mjs",
        &Default::default(),
        |report| eprint!("{report}"),
    )
    .map_err(|e| format!("Wire interface: {e:?}"))?;
    if let Some(value) = &constructor {
        cdk_rsx_wire::typescript::validate_payload_schema(&registry.types, &value["request"])
            .map_err(|e| format!("Wire constructor: {e:?}"))?;
    }
    serde_json::to_string_pretty(&json!({"format":"cdk-rsx-wire-v1","encoding":"postcard","constructor":constructor,"types":registry.types,"methods":output})).map_err(|e|e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[allow(dead_code)]
    struct PublicSnapshot {
        revision: u64,
        rows: Vec<u32>,
    }
    #[allow(dead_code)]
    struct Constructor {
        enabled: bool,
    }
    impl WireType for PublicSnapshot {
        fn wire_type(r: &mut Registry) -> Schema {
            r.define::<Self>(|r| {
                json!({"k":"record","fields":[
                    {"name":"revision","value":u64::wire_type(r)},
                    {"name":"rows","value":Vec::<u32>::wire_type(r)}
                ]})
            })
        }
    }
    impl WireType for Constructor {
        fn wire_type(r: &mut Registry) -> Schema {
            r.define::<Self>(|r| {
                json!({"k":"record","fields":[
                    {"name":"enabled","value":bool::wire_type(r)}
                ]})
            })
        }
    }
    struct EquivalentSnapshot;
    impl WireType for EquivalentSnapshot {
        fn wire_type(r: &mut Registry) -> Schema {
            r.define::<Self>(|r| {
                json!({"k":"record","fields":[
                    {"name":"revision","value":u64::wire_type(r)},
                    {"name":"rows","value":Vec::<u32>::wire_type(r)}
                ]})
            })
        }
    }
    inventory::submit! {
        Method { package: "deduplicated-snapshots", name: "state", mode: "query", request_limits: crate::wire::DEFAULT_LIMITS,
            response_limits: crate::wire::DEFAULT_LIMITS, signature: |r| (evolution_tuple(vec![EquivalentSnapshot::wire_type(r)]), evolution_tuple(vec![PublicSnapshot::wire_type(r)])) }
    }
    inventory::submit! {
        PayloadType { package: "deduplicated-snapshots", name: "Snapshot", schema: PublicSnapshot::wire_type }
    }
    #[derive(WireType)]
    struct UnitA;
    #[derive(WireType)]
    struct UnitB;
    inventory::submit! {
        Method { package: "payload-generated-alias-collision", name: "state", mode: "query", request_limits: crate::wire::DEFAULT_LIMITS,
            response_limits: crate::wire::DEFAULT_LIMITS, signature: |r| (evolution_tuple(vec![]), evolution_tuple(vec![UnitA::wire_type(r)])) }
    }
    inventory::submit! {
        PayloadType { package: "payload-generated-alias-collision", name: "Type1", schema: <()>::wire_type }
    }
    inventory::submit! {
        PayloadType { package: "payload-generated-alias-collision", name: "Z", schema: UnitB::wire_type }
    }
    inventory::submit! {
        PayloadType { package: "payload-only", name: "PublicSnapshot", schema: PublicSnapshot::wire_type }
    }
    inventory::submit! {
        PayloadType { package: "payload-coexists", name: "PublicSnapshot", schema: PublicSnapshot::wire_type }
    }
    inventory::submit! {
        Method { package: "payload-coexists", name: "state", mode: "query", request_limits: crate::wire::DEFAULT_LIMITS,
            response_limits: crate::wire::DEFAULT_LIMITS, signature: |r| (evolution_tuple(vec![]), evolution_tuple(vec![PublicSnapshot::wire_type(r)])) }
    }
    inventory::submit! { PayloadType { package: "payload-duplicate", name: "Snapshot", schema: u32::wire_type } }
    inventory::submit! { PayloadType { package: "payload-duplicate", name: "Snapshot", schema: u64::wire_type } }
    inventory::submit! { PayloadType { package: "payload-conflict", name: "Type0", schema: PublicSnapshot::wire_type } }
    inventory::submit! { PayloadType { package: "payload-invalid-name", name: "not-a-type", schema: u64::wire_type } }
    inventory::submit! { PayloadType { package: "payload-keyword", name: "as", schema: u32::wire_type } }
    inventory::submit! { PayloadType { package: "payload-invalid-schema", name: "Missing", schema: |_| json!({"k":"ref","name":"NotRegistered"}) } }
    inventory::submit! {
        Method { package: "payload-definition-conflict", name: "state", mode: "query", request_limits: crate::wire::DEFAULT_LIMITS,
            response_limits: crate::wire::DEFAULT_LIMITS, signature: |r| (evolution_tuple(vec![]), evolution_tuple(vec![PublicSnapshot::wire_type(r)])) }
    }
    inventory::submit! {
        PayloadType { package: "payload-definition-conflict", name: "OtherSnapshot", schema: |r| {
            r.types.insert("Type0".into(), json!({"k":"bool"})); u64::wire_type(r)
        } }
    }

    #[test]
    fn explicit_payload_name_cannot_collide_with_a_later_generated_equal_definition() {
        let error = export_service("payload-generated-alias-collision").unwrap_err();
        assert_eq!(
            error,
            "Wire payload type conflicts with registered type: Type1"
        );
    }
    #[test]
    fn distinct_rust_types_share_exact_metadata_in_methods_constructor_and_named_payload() {
        let value: Schema = serde_json::from_str(
            &export::<PublicSnapshot>("deduplicated-snapshots", crate::wire::DEFAULT_LIMITS)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(value["types"].as_object().unwrap().len(), 2);
        let canonical = json!({"k":"ref","name":"Type0"});
        assert_eq!(value["methods"][0]["request"]["items"][0], canonical);
        assert_eq!(value["methods"][0]["response"]["items"][0], canonical);
        assert_eq!(value["constructor"]["request"]["items"][0], canonical);
        assert_eq!(value["types"]["Snapshot"], canonical);
    }
    #[test]
    fn standalone_payload_exports_a_named_schema_without_creating_an_endpoint() {
        let value: Schema = serde_json::from_str(&export_service("payload-only").unwrap()).unwrap();
        assert_eq!(value["methods"], json!([]));
        assert_eq!(value["constructor"], json!(null));
        let name = value["types"]["PublicSnapshot"]["name"].as_str().unwrap();
        assert_eq!(value["types"][name]["k"], "record");
        let foreign: Schema =
            serde_json::from_str(&export_service("unregistered-package").unwrap()).unwrap();
        assert_eq!(foreign["types"], json!({}));
    }
    #[test]
    fn standalone_payload_reuses_method_schema_and_coexists_with_constructor() {
        let value: Schema = serde_json::from_str(
            &export::<Constructor>("payload-coexists", crate::wire::DEFAULT_LIMITS).unwrap(),
        )
        .unwrap();
        assert_eq!(value["methods"].as_array().unwrap().len(), 1);
        assert_eq!(
            value["methods"][0]["response"]["items"][0],
            value["types"]["PublicSnapshot"]
        );
        assert_eq!(value["constructor"]["request"]["items"][0]["k"], "ref");
        let service: Schema =
            serde_json::from_str(&export_service("payload-coexists").unwrap()).unwrap();
        assert_eq!(
            service["methods"][0]["response"],
            value["methods"][0]["response"]
        );
    }
    #[test]
    fn duplicate_or_conflicting_payload_exports_are_rejected() {
        assert!(
            export_service("payload-duplicate")
                .unwrap_err()
                .contains("duplicate Wire payload type")
        );
        assert!(
            export_service("payload-conflict")
                .unwrap_err()
                .contains("conflicts with registered type")
        );
        assert!(
            export_service("payload-definition-conflict")
                .unwrap_err()
                .contains("modifies registered definition")
        );
    }
    #[test]
    fn payload_names_and_references_use_the_existing_schema_validation() {
        assert!(
            export_service("payload-invalid-name")
                .unwrap_err()
                .starts_with("Wire interface:")
        );
        assert!(
            export_service("payload-invalid-schema")
                .unwrap_err()
                .starts_with("Wire interface:")
        );
    }
    inventory::submit! {
        Method { package: "method-reserved-keyword", name: "delete", mode: "update", request_limits: crate::wire::DEFAULT_LIMITS,
            response_limits: crate::wire::DEFAULT_LIMITS, signature: |_| (evolution_tuple(vec![]), evolution_tuple(vec![json!({"k":"unit"})])) }
    }
    #[test]
    fn standalone_payload_rejects_typescript_alias_keyword_during_export() {
        assert!(
            export_service("payload-keyword")
                .unwrap_err()
                .starts_with("Wire interface:")
        );
    }
    #[test]
    fn reserved_keyword_method_name_reports_actionable_diagnostic() {
        let error = export_service("method-reserved-keyword").unwrap_err();
        assert!(error.starts_with("Wire interface:"), "{error}");
        assert!(error.contains("method 'delete'"), "{error}");
        assert!(
            error.contains("reserved JavaScript/TypeScript identifier"),
            "{error}"
        );
    }
}
