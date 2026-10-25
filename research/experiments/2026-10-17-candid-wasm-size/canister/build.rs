use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-env-changed=CANDID_SIZE_ENDPOINTS");
    println!("cargo:rerun-if-env-changed=CANDID_SIZE_SCHEMA");
    println!("cargo:rerun-if-changed=src/schema.rs.in");
    let count: usize = env::var("CANDID_SIZE_ENDPOINTS")
        .unwrap_or("1".into())
        .parse()
        .unwrap();
    assert!((1..=999).contains(&count), "use 1..=999 endpoints");
    let schema = env::var("CANDID_SIZE_SCHEMA").unwrap_or("distinct".into());
    assert!(matches!(schema.as_str(), "scalar" | "shared" | "distinct"));
    let template = fs::read_to_string("src/schema.rs.in").unwrap();
    let mut api = String::new();
    let mut endpoints = String::new();
    let mut probes = String::from("pub fn probes() -> Vec<(usize, Vec<u8>)> { vec![\n");
    let measured = env::var_os("CARGO_FEATURE_MEASURE_CODECS").is_some();
    let measured_queries = env::var_os("CARGO_FEATURE_MEASURE_QUERIES").is_some();
    assert!(
        !measured_queries || measured,
        "query probes require codec instrumentation"
    );
    let mut residency_probes = String::from(
        "#[cfg(feature = \"measure-queries\")]\npub fn residency_probes() -> Vec<(usize, Vec<u8>)> { vec![\n",
    );
    let mut instruction_probes = String::from(
        "#[cfg(feature = \"measure-codecs\")]\npub fn instruction_probes() -> Vec<(usize, &'static str, Vec<u8>)> { let mut probes = Vec::new();\n",
    );
    let updates: Vec<_> = (0..count).filter(|i| i % 2 == 1).collect();
    let mut measured_endpoints = if updates.is_empty() {
        Vec::new()
    } else {
        vec![
            updates[0],
            updates[updates.len() / 2],
            updates[updates.len() - 1],
        ]
    };
    measured_endpoints.sort_unstable();
    measured_endpoints.dedup();
    let mut selected = vec![0, count / 2, count - 1];
    selected.sort_unstable();
    selected.dedup();
    for i in 0..count {
        let group = if schema == "distinct" { i } else { 0 };
        if schema != "scalar" && (schema == "distinct" || i == 0) {
            api.push_str(&format!(
                "pub mod dto_{group:03} {{\n{}\n}}\n",
                template.replace("ENTITY_ID", &format!("entity_{group:03}"))
            ));
        }
        let ty = if schema == "scalar" {
            "u64".into()
        } else {
            format!("api::dto_{group:03}::Envelope")
        };
        let (attribute, scope) = if i % 2 == 0 {
            ("query", "read")
        } else {
            ("update", "with")
        };
        let codecs = if measured {
            "(decode_with = crate::measurement::decode, encode_with = crate::measurement::encode)"
        } else {
            ""
        };
        endpoints.push_str(&format!("#[cdk_rsx::{attribute}{codecs}]\npub fn endpoint_{i:03}(request: {ty}) -> {ty} {{\n    root::{scope}(|app| Ok(app.echo(request)))\n}}\n"));
        if measured_queries && measured_endpoints.contains(&i) {
            endpoints.push_str(&format!(
                "#[cdk_rsx::query(decode_with = crate::measurement::decode)]\n\
                 pub fn codec_query_{i:03}(request: {ty}) -> crate::query_metrics::QueryCodecReport {{\n\
                     let value = root::read(|app| Ok(app.echo(request)));\n\
                     crate::measurement::query_report(value)\n\
                 }}\n"
            ));
        }
        if measured_queries && i % 2 == 1 {
            let value = if schema == "scalar" {
                "42u64".into()
            } else {
                format!("api::dto_{group:03}::sample()")
            };
            residency_probes.push_str(&format!("({i}, candid::encode_one({value}).unwrap()),\n"));
        }
        if selected.contains(&i) {
            let value = if schema == "scalar" {
                "42u64".into()
            } else {
                format!("api::dto_{group:03}::sample()")
            };
            probes.push_str(&format!("({i}, candid::encode_one({value}).unwrap()),\n"));
        }
        if measured && measured_endpoints.contains(&i) {
            if schema == "scalar" {
                instruction_probes.push_str(&format!(
                    "probes.push(({i}, \"small\", candid::encode_one(42u64).unwrap()));\n"
                ));
            } else {
                instruction_probes.push_str(&format!(
                    "{{\n\
                     let small = api::dto_{group:03}::sample();\n\
                     probes.push(({i}, \"small\", candid::encode_one(small).unwrap()));\n\
                     let mut repeated = api::dto_{group:03}::sample();\n\
                     repeated.records = (0..32).flat_map(|_| api::dto_{group:03}::sample().records).collect();\n\
                     probes.push(({i}, \"repeated_records\", candid::encode_one(repeated).unwrap()));\n\
                     let mut large = api::dto_{group:03}::sample();\n\
                     large.context.trace = (0..65536).map(|i| (i % 251) as u8).collect();\n\
                     large.records[0].scores = (0..4096).map(|i| i as u64).collect();\n\
                     probes.push(({i}, \"large_vector_blob\", candid::encode_one(large).unwrap()));\n\
                     }}\n"
                ));
            }
        }
    }
    probes.push_str("] }\n");
    if measured {
        instruction_probes.push_str("probes }\n");
        probes.push_str(&instruction_probes);
    }
    if measured_queries {
        residency_probes.push_str("] }\n");
        probes.push_str(&residency_probes);
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("api.rs"), api).unwrap();
    fs::write(out.join("endpoints.rs"), endpoints).unwrap();
    fs::write(out.join("probes.rs"), probes).unwrap();
}
