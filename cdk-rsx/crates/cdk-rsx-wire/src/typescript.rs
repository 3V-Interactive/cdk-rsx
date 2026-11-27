//! SDK domain metadata and client declarations over the IC Wire codec.
use ic_wire::typescript::{SchemaLimits, ValidatedRegistry};
use serde_json::{Value, json};
use std::collections::BTreeMap;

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
fn lower(
    value: &Value,
    types: &BTreeMap<String, Value>,
    work: &mut usize,
    depth: usize,
) -> Result<Value, GenerationError> {
    visit(work, depth)?;
    let kind = text(value, "k")?;
    let mut result = match kind {
        "principal" => json!({"k":"bytes","max":29}),
        "nat" => json!({"k":"bytes"}),
        "int" => json!({"k":"tuple","items":[{"k":"bool"},{"k":"bytes"}]}),
        "packed-i16" => json!({"k":"packed","word":"i16","max":value["max"]}),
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
        "ref" => {
            let name = text(value, "name")?;
            // Generated payload roots are private and cannot satisfy a reference.
            if !types.contains_key(name) {
                return Err(GenerationError::Schema);
            }
            result["name"] = json!(name);
        }
        "newtype" | "list" | "array" | "option" => {
            result["item"] = lower(&value["item"], types, work, depth + 1)?
        }
        "result" => {
            result["ok"] = lower(&value["ok"], types, work, depth + 1)?;
            result["err"] = lower(&value["err"], types, work, depth + 1)?;
        }
        "tuple" => {
            result["items"] = Value::Array(
                value["items"]
                    .as_array()
                    .ok_or(GenerationError::Schema)?
                    .iter()
                    .map(|item| lower(item, types, work, depth + 1))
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
                let mut output = json!({"name":text(field,"name")?,"value":lower(&field["value"],types,work,depth+1)?});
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
        .map(|(name, node)| Ok((name.clone(), lower(node, types, work, 0)?)))
        .collect()
}
/// Validate SDK schemas after lowering only their scalar domain representation.
pub fn validate_payload_schema(
    types: &BTreeMap<String, Value>,
    schema: &Value,
) -> Result<(), GenerationError> {
    let mut work = WORK;
    let mut lowered = lower_types(types, &mut work)?;
    let mut next = 0;
    let label = payload_label(&lowered, &mut next);
    lowered.insert(label, lower(schema, types, &mut work, 0)?);
    ValidatedRegistry::from_metadata(&lowered, SchemaLimits::default()).map(|_| ())
}

fn payload_label(types: &BTreeMap<String, Value>, next: &mut usize) -> String {
    loop {
        let label = format!("SdkPayload{next}");
        *next += 1;
        if !types.contains_key(&label) {
            return label;
        }
    }
}

fn admit_payload_limits(
    bytes: &Value,
    nodes: &Value,
    depth: &Value,
) -> Result<(), GenerationError> {
    for value in [bytes, nodes, depth] {
        if !value.as_u64().is_some_and(|limit| limit < (1 << 53)) {
            return Err(GenerationError::Complexity);
        }
    }
    if nodes.as_u64() == Some(0) || depth.as_u64() == Some(0) {
        return Err(GenerationError::Schema);
    }
    Ok(())
}

fn lint(
    registry: &ValidatedRegistry,
    labels: impl IntoIterator<Item = String>,
    prefix: &str,
    acknowledgements: &BTreeMap<String, String>,
) -> Result<BulkLintReport, GenerationError> {
    let roots = labels
        .into_iter()
        .map(|label| (label.clone(), label))
        .collect();
    let rebased = acknowledgements
        .iter()
        .map(|(original, reason)| {
            let path = original
                .strip_prefix(prefix)
                .filter(|path| path.starts_with('/') && !path.starts_with("/~2"));
            // ~2 cannot occur in a JSON pointer produced by Wire. Preserve
            // stale acknowledgement checks for paths outside this prefix.
            (
                path.map_or_else(|| format!("/~2{original}"), str::to_owned),
                reason.clone(),
            )
        })
        .collect();
    let mut report = registry.lint_bulk_roots(&roots, &rebased)?;
    for warning in &mut report.warnings {
        warning.path.insert_str(0, prefix);
    }
    for path in &mut report.stale_acknowledgements {
        if path.starts_with("/~2") {
            path.drain(..3);
        } else {
            path.insert_str(0, prefix);
        }
    }
    report.stale_acknowledgements.sort();
    Ok(report)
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
    if runtime_module.is_empty() || runtime_module.contains('\0') {
        return Err(GenerationError::Schema);
    }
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
    let mut lowered = lower_types(types, &mut work)?;
    for method in methods {
        let name = text(method, "name")?;
        if name == "globalThis"
            || lowered.insert(name.into(), json!({"k":"unit"})).is_some()
            || !matches!(text(method, "mode")?, "query" | "update")
        {
            return Err(GenerationError::Schema);
        }
    }
    let mut labels = Vec::new();
    let mut next = 0;
    for method in methods {
        for side in ["request", "response"] {
            admit_payload_limits(
                &method[format!("{side}Bytes")],
                &method[format!("{side}Nodes")],
                &method[format!("{side}Depth")],
            )?;
            let label = payload_label(&lowered, &mut next);
            lowered.insert(label.clone(), lower(&method[side], types, &mut work, 0)?);
            labels.push(label);
        }
    }
    let registry = ValidatedRegistry::from_metadata(&lowered, SchemaLimits::default())?;
    let (mut output, mut work) = source(types, runtime_module, "createMethodCodec")?;
    for method in methods {
        let name = text(method, "name")?;
        let request = render(&method["request"], &mut work, 0)?;
        let response = render(&method["response"], &mut work, 0)?;
        output.push_str(&format!("export const {name} = (() => {{ const codec = $createCodec({method}, $types); return {{ methodName: {}, mode: {} as const, encodeRequest: (value: {request}): globalThis.Uint8Array => codec.encodeRequest(value), decodeRequest: (bytes: globalThis.Uint8Array): {request} => codec.decodeRequest(bytes) as {request}, encodeResponse: (value: {response}): globalThis.Uint8Array => codec.encodeResponse(value), decodeResponse: (bytes: globalThis.Uint8Array): {response} => codec.decodeResponse(bytes) as {response} }}; }})();\n",json!(name),method["mode"]));
    }
    if methods.is_empty() {
        diagnostics(lint(
            &registry,
            types.keys().cloned(),
            "/types",
            acknowledgements,
        )?);
    } else {
        diagnostics(lint(&registry, labels, "/payloads", acknowledgements)?);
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
    let mut lowered = lower_types(types, &mut work)?;
    let mut labels = Vec::new();
    for payload in payloads {
        let name = text(payload, "name")?;
        if name == "globalThis" || lowered.contains_key(name) {
            return Err(GenerationError::Schema);
        }
        admit_payload_limits(&payload["bytes"], &payload["nodes"], &payload["depth"])?;
        lowered.insert(name.into(), lower(&payload["schema"], types, &mut work, 0)?);
        labels.push(name.to_owned());
    }
    let registry = ValidatedRegistry::from_metadata(&lowered, SchemaLimits::default())?;
    let (mut output, mut work) = source(types, runtime_module, "createPayloadCodec")?;
    for payload in payloads {
        let name = text(payload, "name")?;
        let ty = render(&payload["schema"], &mut work, 0)?;
        output.push_str(&format!("export const {name} = (() => {{ const codec = $createCodec({payload}, $types); return {{ encode: (value: {ty}): globalThis.Uint8Array => codec.encode(value), decode: (bytes: globalThis.Uint8Array): {ty} => codec.decode(bytes) as {ty} }}; }})();\n"));
    }
    if payloads.is_empty() {
        diagnostics(lint(
            &registry,
            types.keys().cloned(),
            "/types",
            acknowledgements,
        )?);
    } else {
        diagnostics(lint(&registry, labels, "/payloads", acknowledgements)?);
    }
    Ok(output)
}
