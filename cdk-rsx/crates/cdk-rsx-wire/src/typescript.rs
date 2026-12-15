//! SDK domain metadata and client declarations over the IC Wire codec.
use ic_wire::typescript::{SchemaLimits, ValidatedRegistry};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub use ic_wire::typescript::{BulkLintReport, GenerationError};
/// SDK value projection. Pair this adapter with [`codec_runtime`].
pub const RUNTIME: &str = include_str!("runtime.ts");
/// The pinned dependency's unmodified codec source.
pub const UPSTREAM_RUNTIME: &str = ic_wire::typescript::RUNTIME;

/// Emit IC Wire's codec with an explicit opt-in for Rust's plain f32/f64.
/// IC Wire 0.34.10 uses float for its finite-only wrappers. Keep the existing
/// scalar encoding and metering (an array of bytes would add nodes and depth).
/// Check each source anchor so a dependency change requires review.
pub fn codec_runtime() -> String {
    const FLOAT: &str = "{ k: 'float'; bits: number;";
    const FINITE: &str = "!Number.isFinite(value)";
    for (anchor, count) in [
        (FLOAT, 1),
        (FINITE, 2),
        ("typeof value !== 'number' || !Number.isFinite(value)", 1),
        ("if (!Number.isFinite(value) || s.min", 1),
    ] {
        assert_eq!(
            UPSTREAM_RUNTIME.matches(anchor).count(),
            count,
            "review IC Wire scalar float handling at {anchor:?}"
        );
    }
    let runtime = UPSTREAM_RUNTIME
        .replace(FLOAT, "{ k: 'float'; bits: number; allowNonFinite?: true;")
        .replace(
            FINITE,
            concat!(
                "(!Number.isFinite(value) && (!Object.hasOwn(s,'allowNonFinite') || ",
                "s.allowNonFinite !== true || s.min !== undefined || s.max !== undefined))"
            ),
        );
    format!("// CDK RSX adds allowNonFinite for plain Rust f32/f64.\n{runtime}")
}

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
    // Keep the flag on SDK metadata. The upstream registry accepts the
    // structural float width and has no opt-in for non-finite values.
    if let Some(flag) = value.get("allowNonFinite")
        && (kind != "float"
            || flag != true
            || value.get("min").is_some()
            || value.get("max").is_some())
    {
        return Err(GenerationError::Schema);
    }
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
    for key in ["fixed", "projected", "required", "nonzero"] {
        if let Some(item) = value.get(key) {
            result[key] = Value::Bool(item.as_bool().ok_or(GenerationError::Schema)?);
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
        "newtype" | "list" | "array" | "option" | "recover" => {
            result["item"] = lower(&value["item"], types, work, depth + 1)?
        }
        "result" => {
            result["ok"] = lower(&value["ok"], types, work, depth + 1)?;
            result["err"] = lower(&value["err"], types, work, depth + 1)?;
        }
        "tuple" | "extension-tuple" => {
            result["items"] = Value::Array(
                value["items"]
                    .as_array()
                    .ok_or(GenerationError::Schema)?
                    .iter()
                    .map(|item| lower(item, types, work, depth + 1))
                    .collect::<Result<_, _>>()?,
            )
        }
        "record" | "extension-record" => {
            result["fields"] = lower_members(&value["fields"], types, work, depth)?;
        }
        "enum" | "open-variant" => {
            result["variants"] = lower_members(&value["variants"], types, work, depth)?;
        }
        _ => {}
    }
    if matches!(kind, "extension-tuple" | "extension-record") {
        result["extensions"] = lower_members(&value["extensions"], types, work, depth)?;
    }
    Ok(result)
}

fn lower_members(
    members: &Value,
    types: &BTreeMap<String, Value>,
    work: &mut usize,
    depth: usize,
) -> Result<Value, GenerationError> {
    members
        .as_array()
        .ok_or(GenerationError::Schema)?
        .iter()
        .map(|field| {
            let mut output = json!({"name":text(field,"name")?,
                "value":lower(&field["value"], types, work, depth + 1)?});
            if let Some(id) = field.get("id") {
                output["id"] = json!(id.as_u64().ok_or(GenerationError::Schema)?);
            }
            if let Some(required) = field.get("required") {
                output["required"] = json!(required.as_bool().ok_or(GenerationError::Schema)?);
            }
            Ok(output)
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Value::Array)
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
    let limits = [bytes, nodes, depth];
    for value in limits {
        if !value.as_u64().is_some_and(|limit| limit < (1 << 53)) {
            return Err(GenerationError::Complexity);
        }
    }
    if limits.into_iter().any(|value| value.as_u64() == Some(0)) {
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
        "option" | "recover" => {
            format!("null | {{ readonly some: {} }}", child(&value["item"])?)
        }
        "result" => format!(
            "{{ readonly ok: {} }} | {{ readonly err: {} }}",
            child(&value["ok"])?,
            child(&value["err"])?
        ),
        "tuple" | "extension-tuple" => {
            let mut items = value["items"]
                .as_array()
                .ok_or(GenerationError::Schema)?
                .iter()
                .map(&mut child)
                .collect::<Result<Vec<_>, _>>()?;
            if value["k"] == "extension-tuple" {
                for entry in value["extensions"]
                    .as_array()
                    .ok_or(GenerationError::Schema)?
                {
                    let ty = child(&entry["value"])?;
                    items.push(format!("null | {{ readonly some: {ty} }}"));
                }
            }
            format!("readonly [{}]", items.join(", "))
        }
        "record" | "extension-record" | "enum" | "open-variant" => {
            let variants = matches!(text(value, "k")?, "enum" | "open-variant");
            let fields = value[if variants { "variants" } else { "fields" }]
                .as_array()
                .ok_or(GenerationError::Schema)?;
            let mut entries = fields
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
            if value["k"] == "extension-record" {
                for entry in value["extensions"]
                    .as_array()
                    .ok_or(GenerationError::Schema)?
                {
                    let name = json!(text(entry, "name")?);
                    let ty = child(&entry["value"])?;
                    let ty = if entry["required"] == true {
                        ty
                    } else {
                        format!("null | {{ readonly some: {ty} }}")
                    };
                    entries.push(format!("readonly {name}: {ty}"));
                }
            }
            if variants {
                if value["k"] == "open-variant" && value["required"] != true {
                    entries.push("null".into());
                }
                if entries.is_empty() {
                    return Ok("never".into());
                }
                entries.join(" | ")
            } else {
                format!("{{ {} }}", entries.join("; "))
            }
        }
        "packed-i16" => "globalThis.Int16Array".into(),
        "packed" if value["word"] == "bool" => "globalThis.ReadonlyArray<boolean>".into(),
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
                "hash16" | "hash32" => "Uint8Array",
                "finite-f32" => "Float32Array",
                "finite-f64" => "Float64Array",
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
        "// Generated SDK client declarations for IC Wire.\nimport {{ {factory} as $createCodec }} from {};\n",
        json!(runtime_module)
    );
    let mut work = WORK;
    for (name, node) in types {
        output.push_str(&format!(
            "export type {name} = {};\n",
            render(node, &mut work, 0)?
        ));
    }
    // JSON.parse preserves own-property aliases such as __proto__. A method
    // or payload named JSON must not shadow the parser during initialization.
    output.push_str(&format!(
        "const $types = globalThis.JSON.parse({});\n",
        json!(serde_json::to_string(types).map_err(|_| GenerationError::Schema)?)
    ));
    Ok((output, work))
}

fn method_response(method: &Value) -> Result<&Value, GenerationError> {
    let response = &method["response"];
    if method.get("evolution").is_none()
        && method["request"]["k"] == "extension-tuple"
        && response["k"] == "extension-tuple"
        && response["items"]
            .as_array()
            .is_some_and(|items| items.len() == 1)
        && response["extensions"].as_array().is_some_and(Vec::is_empty)
    {
        Ok(&response["items"][0])
    } else {
        Err(GenerationError::Schema)
    }
}

fn method_schema_registry(
    types: &BTreeMap<String, Value>,
    methods: &[Value],
    mut label: impl FnMut(&BTreeMap<String, Value>, &str, &str) -> String,
    mut prepare_root: impl FnMut(&mut Value),
) -> Result<(ValidatedRegistry, Vec<String>), GenerationError> {
    let mut work = WORK;
    let mut lowered = lower_types(types, &mut work)?;
    for method in methods {
        let name = text(method, "name")?;
        if name == "globalThis"
            || lowered.insert(name.into(), json!({"k":"unit"})).is_some()
            || !matches!(
                text(method, "mode")?,
                "query" | "composite_query" | "update"
            )
        {
            return Err(GenerationError::Schema);
        }
    }
    let mut labels = Vec::new();
    for method in methods {
        let name = text(method, "name")?;
        for side in ["request", "response"] {
            admit_payload_limits(
                &method[format!("{side}Bytes")],
                &method[format!("{side}Nodes")],
                &method[format!("{side}Depth")],
            )?;
            let label = label(&lowered, name, side);
            let mut root = lower(&method[side], types, &mut work, 0)?;
            prepare_root(&mut root);
            lowered.insert(label.clone(), root);
            labels.push(label);
        }
    }
    let registry = ValidatedRegistry::from_metadata(&lowered, SchemaLimits::default())?;
    Ok((registry, labels))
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
    let mut next = 0;
    let (registry, labels) = method_schema_registry(
        types,
        methods,
        |lowered, _, _| payload_label(lowered, &mut next),
        |_| (),
    )?;
    let (mut output, mut work) = source(types, runtime_module, "createMethodCodec")?;
    for method in methods {
        let name = text(method, "name")?;
        let request = render(&method["request"], &mut work, 0)?;
        let response = render(method_response(method)?, &mut work, 0)?;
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

/// Export IC Wire's admitted structural payload manifests together with SDK
/// modes, allocation bounds and the original SDK value projections.
#[cfg(feature = "api-manifest")]
pub fn api_manifests(
    types: &BTreeMap<String, Value>,
    methods: &[Value],
) -> Result<BTreeMap<String, Value>, GenerationError> {
    use ic_wire::typescript::{Method, PayloadLimits};
    use std::collections::BTreeSet;

    let (registry, labels) = method_schema_registry(
        types,
        methods,
        |lowered, name, side| {
            let mut label = format!("SdkManifest_{side}_{name}");
            while lowered.contains_key(&label) {
                label.push('_');
            }
            label
        },
        |root| {
            // This exporter also admits framed methods for upstream's
            // generated Rust API. Treat the SDK's already-checked raw roots
            // as explicit metadata, then restore their projection flags.
            root.as_object_mut().unwrap().remove("projected");
        },
    )?;
    let names: BTreeSet<_> = types
        .keys()
        .chain(&labels)
        .map(String::as_str)
        .chain(
            methods
                .iter()
                .map(|method| method["name"].as_str().unwrap()),
        )
        .collect();
    let exports: Vec<_> = (0..methods.len())
        .map(|index| {
            let mut export = format!("SdkManifestExport{index}");
            while names.contains(export.as_str()) {
                export.push('_');
            }
            export
        })
        .collect();
    let endpoints = methods
        .iter()
        .zip(labels.chunks_exact(2))
        .enumerate()
        .map(|(index, (method, roots))| {
            method_response(method)?;
            let name = text(method, "name")?;
            let limits = |side: &str| PayloadLimits {
                bytes: method[format!("{side}Bytes")].as_u64().unwrap(),
                nodes: method[format!("{side}Nodes")].as_u64().unwrap(),
                depth: method[format!("{side}Depth")].as_u64().unwrap(),
            };
            Ok((
                name,
                Method {
                    export: &exports[index],
                    // The upstream exporter requires distinct identities.
                    // The SDK dispatches by endpoint name and does not send IDs.
                    id: index as u64,
                    request: &roots[0],
                    response: &roots[1],
                    request_limits: limits("request"),
                    response_limits: limits("response"),
                },
            ))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut exported = registry.api_manifests(&endpoints)?;
    methods
        .iter()
        .map(|method| {
            let name = text(method, "name")?;
            let encoded = exported.remove(name).ok_or(GenerationError::Schema)?;
            let mut manifest: Value =
                serde_json::from_str(&encoded).map_err(|_| GenerationError::Schema)?;
            let row = manifest.as_object_mut().ok_or(GenerationError::Schema)?;
            for key in ["format", "endpoint", "export", "id"] {
                row.remove(key);
            }
            row.insert("mode".into(), method["mode"].clone());
            for side in ["request", "response"] {
                let bytes = method[format!("{side}Bytes")].as_u64().unwrap();
                let allocation = method[format!("{side}Allocation")]
                    .as_u64()
                    .filter(|value| *value >= bytes && *value < (1 << 53))
                    .ok_or(GenerationError::Schema)?;
                manifest[side]["allocation_limit"] = json!(allocation);
                manifest[side]["sdk_schema"] = method[side].clone();
                if method[side]["projected"] == true {
                    let root = manifest[side]["root"]
                        .as_str()
                        .ok_or(GenerationError::Schema)?
                        .to_owned();
                    manifest["schemas"][root]["projected"] = json!(true);
                }
            }
            Ok((name.into(), manifest))
        })
        .collect()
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
        let core = lower(&payload["schema"], types, &mut work, 0)?;
        lowered.insert(
            name.into(),
            json!({"k":"extension-tuple","items":[core],"extensions":[]}),
        );
        labels.push(name.to_owned());
    }
    let registry = ValidatedRegistry::from_metadata(&lowered, SchemaLimits::default())?;
    let (mut output, mut work) = source(types, runtime_module, "createPayloadCodec")?;
    for payload in payloads {
        let name = text(payload, "name")?;
        let ty = render(&payload["schema"], &mut work, 0)?;
        let mut metadata = payload.clone();
        metadata["schema"] =
            json!({"k":"extension-tuple","items":[payload["schema"]],"extensions":[]});
        output.push_str(&format!("export const {name} = (() => {{ const codec = $createCodec({metadata}, $types); return {{ encode: (value: {ty}): globalThis.Uint8Array => codec.encode([value]), decode: (bytes: globalThis.Uint8Array): {ty} => (codec.decode(bytes) as [{ty}])[0] }}; }})();\n"));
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
