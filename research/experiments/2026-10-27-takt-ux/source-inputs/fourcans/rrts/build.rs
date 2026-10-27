//! Include from the canister's build.rs, then call generate().
pub fn generate() -> Result<(), Box<dyn std::error::Error>> {
    use cdk_rsx_takt_generator::{OperationPorts, RustBindings, build};
    use std::collections::BTreeMap;
    for (name, source) in [
        ("local", include_str!("local/local.takt.json")),
        ("parallel", include_str!("parallel/parallel.takt.json")),
        ("sequence", include_str!("sequence/sequence.takt.json")),
        ("scheduled", include_str!("scheduled/scheduled.takt.json")),
        ("child", include_str!("child/child.takt.json")),
        ("fanout", include_str!("fanout/fanout.takt.json")),
        ("relay", include_str!("relay/relay.takt.json")),
    ] {
        let modules = [
            ("M", format!("crate::workflows::{name}::data")),
            ("R", format!("crate::workflows::{name}::rules")),
            ("O", format!("crate::workflows::{name}::operations")),
        ]
        .into_iter()
        .map(|(key, value)| (key.into(), value))
        .collect();
        let operation_ports = match name {
            "parallel" | "fanout" => BTreeMap::from([(
                "ops.branch".into(),
                OperationPorts {
                    input: "Branch".into(),
                    output: "Reply".into(),
                },
            )]),
            "relay" => BTreeMap::from([(
                "ops.branch".into(),
                OperationPorts {
                    input: "Branch".into(),
                    output: "Request".into(),
                },
            )]),
            _ => BTreeMap::new(),
        };
        build(
            format!("src/workflows/{name}/{name}.takt.json"),
            source,
            &RustBindings {
                modules,
                operation_ports,
            },
        )?;
    }
    Ok(())
}
