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
pub fn export<A: WireType>(package: &str) -> Result<String, String> {
    export_interface(package, Some(A::wire_type))
}
pub fn export_service(package: &str) -> Result<String, String> {
    export_interface(package, None)
}
fn valid(limits: Limits) -> Result<(), String> {
    if limits.bytes == 0
        || limits.allocation < limits.bytes
        || limits.nodes == 0
        || limits.depth == 0
    {
        return Err("invalid Wire endpoint limits".into());
    }
    Ok(())
}
fn export_interface(
    package: &str,
    constructor: Option<fn(&mut Registry) -> Schema>,
) -> Result<String, String> {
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
        output.push(json!({"name":m.name,"mode":m.mode,"request":request,"response":response,
            "requestBytes":m.request_limits.bytes,"responseBytes":m.response_limits.bytes,
            "requestAllocation":m.request_limits.allocation,"responseAllocation":m.response_limits.allocation,
            "requestNodes":m.request_limits.nodes,"responseNodes":m.response_limits.nodes,
            "requestDepth":m.request_limits.depth,"responseDepth":m.response_limits.depth}));
    }
    let constructor=constructor.map(|f|json!({"request":f(&mut registry),"requestBytes":crate::wire::DEFAULT_LIMITS.bytes,
        "requestAllocation":crate::wire::DEFAULT_LIMITS.allocation,"requestNodes":crate::wire::DEFAULT_LIMITS.nodes,
        "requestDepth":crate::wire::DEFAULT_LIMITS.depth}));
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
