//! SDK domain metadata and client declarations over the published IC Wire codec.
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub use ic_wire::typescript::{BulkLintReport, GenerationError};
/// SDK value projection; all byte serialization/parsing delegates upstream.
pub const RUNTIME: &str = include_str!("runtime.ts");
/// The exact dependency's codec source, compiled beside the SDK adapter.
pub const UPSTREAM_RUNTIME: &str = ic_wire::typescript::RUNTIME;

const WORK: usize = 65536;

fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str, GenerationError> {
    value[key].as_str().ok_or(GenerationError::Schema)
}
fn visit(work: &mut usize, depth: usize) -> Result<(), GenerationError> {
    if depth > 64 || *work == 0 {
        return Err(GenerationError::Complexity);
    }
    *work -= 1;
    Ok(())
}
fn lower(value: &Value, work: &mut usize, depth: usize) -> Result<Value, GenerationError> {
    visit(work, depth)?;
    let kind = text(value, "k")?;
    let mut result = match kind {
        "principal" => json!({"k":"bytes","max":29}),
        "nat" => json!({"k":"bytes"}),
        "int" => json!({"k":"tuple","items":[{"k":"bool"},{"k":"bytes"}]}),
        _ => json!({"k":kind}),
    };
    for key in ["bits", "min", "max", "word", "check"] {
        if let Some(item) = value.get(key) {
            if !item.is_string() && !item.is_number() {
                return Err(GenerationError::Schema);
            }
            result[key] = item.clone();
        }
    }
    match kind {
        "ref" => result["name"] = json!(text(value, "name")?),
        "newtype" | "list" | "array" | "option" => {
            result["item"] = lower(&value["item"], work, depth + 1)?
        }
        "result" => {
            result["ok"] = lower(&value["ok"], work, depth + 1)?;
            result["err"] = lower(&value["err"], work, depth + 1)?;
        }
        "tuple" => {
            result["items"] = Value::Array(
                value["items"]
                    .as_array()
                    .ok_or(GenerationError::Schema)?
                    .iter()
                    .map(|item| lower(item, work, depth + 1))
                    .collect::<Result<_, _>>()?,
            )
        }
        "record" | "enum" => {
            let key = if kind == "record" {
                "fields"
            } else {
                "variants"
            };
            result[key] = Value::Array(value[key].as_array().ok_or(GenerationError::Schema)?.iter().map(|field| {
                let mut output = json!({"name":text(field,"name")?,"value":lower(&field["value"],work,depth+1)?});
                if kind == "enum" { output["id"] = json!(field["id"].as_u64().ok_or(GenerationError::Schema)?); }
                Ok(output)
            }).collect::<Result<_, GenerationError>>()?);
        }
        _ => {}
    }
    Ok(result)
}
fn lower_types(
    types: &BTreeMap<String, Value>,
    work: &mut usize,
) -> Result<BTreeMap<String, Value>, GenerationError> {
    types
        .iter()
        .map(|(name, node)| Ok((name.clone(), lower(node, work, 0)?)))
        .collect()
}
/// Validate SDK schemas after lowering only their scalar domain representation.
pub fn validate_payload_schema(
    types: &BTreeMap<String, Value>,
    schema: &Value,
) -> Result<(), GenerationError> {
    let mut work = WORK;
    let types = lower_types(types, &mut work)?;
    ic_wire::typescript::validate_payload_schema(&types, &lower(schema, &mut work, 0)?)
}

fn render(value: &Value, work: &mut usize, depth: usize) -> Result<String, GenerationError> {
    visit(work, depth)?;
    let mut child = |node| render(node, work, depth + 1);
    Ok(match text(value, "k")? {
        "unit" => "null".into(),
        "bool" => "boolean".into(),
        "text" => "string".into(),
        "nat" | "int" => "bigint".into(),
        "principal" | "bytes" => "globalThis.Uint8Array".into(),
        "u" | "i" => if value["bits"].as_u64().ok_or(GenerationError::Schema)? > 32 {
            "bigint"
        } else {
            "number"
        }
        .into(),
        "float" => "number".into(),
        "ref" => text(value, "name")?.into(),
        "newtype" => child(&value["item"])?,
        "list" | "array" => format!("globalThis.ReadonlyArray<{}>", child(&value["item"])?),
        "option" => format!("null | {{ readonly some: {} }}", child(&value["item"])?),
        "result" => format!(
            "{{ readonly ok: {} }} | {{ readonly err: {} }}",
            child(&value["ok"])?,
            child(&value["err"])?
        ),
        "tuple" => format!(
            "readonly [{}]",
            value["items"]
                .as_array()
                .ok_or(GenerationError::Schema)?
                .iter()
                .map(&mut child)
                .collect::<Result<Vec<_>, _>>()?
                .join(", ")
        ),
        "record" | "enum" => {
            let variants = value["k"] == "enum";
            let fields = value[if variants { "variants" } else { "fields" }]
                .as_array()
                .ok_or(GenerationError::Schema)?;
            let entries = fields
                .iter()
                .map(|field| {
                    let name = json!(text(field, "name")?);
                    let ty = child(&field["value"])?;
                    Ok(if variants {
                        format!("{{ readonly tag: {name}; readonly value: {ty} }}")
                    } else {
                        format!("readonly {name}: {ty}")
                    })
                })
                .collect::<Result<Vec<_>, GenerationError>>()?;
            if variants {
                entries.join(" | ")
            } else {
                format!("{{ {} }}", entries.join("; "))
            }
        }
        "packed-i16" => "globalThis.Int16Array".into(),
        "packed" => format!(
            "globalThis.{}",
            match text(value, "word")? {
                "i8" => "Int8Array",
                "i16" => "Int16Array",
                "u16" => "Uint16Array",
                "i32" => "Int32Array",
                "u32" => "Uint32Array",
                "i64" => "BigInt64Array",
                "u64" => "BigUint64Array",
                "hash32" => "Uint8Array",
                _ => return Err(GenerationError::Schema),
            }
        ),
        _ => return Err(GenerationError::Schema),
    })
}
fn source(
    types: &BTreeMap<String, Value>,
    runtime_module: &str,
    factory: &str,
) -> Result<(String, usize), GenerationError> {
    let mut output = format!(
        "// Generated SDK client declarations; codec implementation is upstream IC Wire.\nimport {{ {factory} as $createCodec }} from {};\n",
        json!(runtime_module)
    );
    let mut work = WORK;
    for (name, node) in types {
        output.push_str(&format!(
            "export type {name} = {};\n",
            render(node, &mut work, 0)?
        ));
    }
    // JSON.parse preserves own-property aliases such as __proto__.
    output.push_str(&format!(
        "const $types = JSON.parse({});\n",
        json!(serde_json::to_string(types).map_err(|_| GenerationError::Schema)?)
    ));
    Ok((output, work))
}

/// Generate paired public method codecs; payloads never acquire an IW envelope.
/// Upstream validates structural schemas/budgets and emits all bulk diagnostics.
pub fn generate_method_registry(
    types: &BTreeMap<String, Value>,
    methods: &[Value],
    runtime_module: &str,
    acknowledgements: &BTreeMap<String, String>,
    diagnostics: impl FnOnce(BulkLintReport),
) -> Result<String, GenerationError> {
    let mut work = WORK;
    let lowered = lower_types(types, &mut work)?;
    let mut names: BTreeMap<_, _> = types
        .keys()
        .map(|name| (name.clone(), json!({"k":"unit"})))
        .collect();
    let mut used: BTreeSet<_> = types.keys().cloned().collect();
    let mut payloads = Vec::new();
    for method in methods {
        let name = text(method, "name")?;
        if names.insert(name.into(), json!({"k":"unit"})).is_some()
            || !matches!(text(method, "mode")?, "query" | "update")
        {
            return Err(GenerationError::Schema);
        }
        for side in ["request", "response"] {
            let mut index = payloads.len();
            let label = loop {
                let label = format!("SdkPayload{index}");
                if used.insert(label.clone()) {
                    break label;
                }
                index += 1;
            };
            payloads.push(json!({"name":label,"schema":lower(&method[side],&mut work,0)?,
                "bytes":method[format!("{side}Bytes")],"nodes":method[format!("{side}Nodes")],"depth":method[format!("{side}Depth")]}));
        }
    }
    ic_wire::typescript::validate_payload_schema(&names, &json!({"k":"unit"}))?;
    ic_wire::typescript::generate_payload_registry(
        &lowered,
        &payloads,
        runtime_module,
        acknowledgements,
        diagnostics,
    )?;
    let (mut output, mut work) = source(types, runtime_module, "createMethodCodec")?;
    for method in methods {
        let name = text(method, "name")?;
        let request = render(&method["request"], &mut work, 0)?;
        let response = render(&method["response"], &mut work, 0)?;
        output.push_str(&format!("export const {name} = (() => {{ const codec = $createCodec({method}, $types); return {{ methodName: {}, mode: {} as const, encodeRequest: (value: {request}): globalThis.Uint8Array => codec.encodeRequest(value), decodeRequest: (bytes: globalThis.Uint8Array): {request} => codec.decodeRequest(bytes) as {request}, encodeResponse: (value: {response}): globalThis.Uint8Array => codec.encodeResponse(value), decodeResponse: (bytes: globalThis.Uint8Array): {response} => codec.decodeResponse(bytes) as {response} }}; }})();\n",json!(name),method["mode"]));
    }
    Ok(output)
}

/// Generate standalone payload codecs with upstream's payload metadata shape.
pub fn generate_payload_registry(
    types: &BTreeMap<String, Value>,
    payloads: &[Value],
    runtime_module: &str,
    acknowledgements: &BTreeMap<String, String>,
    diagnostics: impl FnOnce(BulkLintReport),
) -> Result<String, GenerationError> {
    let mut work = WORK;
    let lowered = lower_types(types, &mut work)?;
    let mut lowered_payloads = Vec::new();
    for payload in payloads {
        lowered_payloads.push(
            json!({"name":text(payload,"name")?,"schema":lower(&payload["schema"],&mut work,0)?,
            "bytes":payload["bytes"],"nodes":payload["nodes"],"depth":payload["depth"]}),
        );
    }
    ic_wire::typescript::generate_payload_registry(
        &lowered,
        &lowered_payloads,
        runtime_module,
        acknowledgements,
        diagnostics,
    )?;
    let (mut output, mut work) = source(types, runtime_module, "createPayloadCodec")?;
    for payload in payloads {
        let name = text(payload, "name")?;
        let ty = render(&payload["schema"], &mut work, 0)?;
        output.push_str(&format!("export const {name} = (() => {{ const codec = $createCodec({payload}, $types); return {{ encode: (value: {ty}): globalThis.Uint8Array => codec.encode(value), decode: (bytes: globalThis.Uint8Array): {ty} => codec.decode(bytes) as {ty} }}; }})();\n"));
    }
    Ok(output)
}
