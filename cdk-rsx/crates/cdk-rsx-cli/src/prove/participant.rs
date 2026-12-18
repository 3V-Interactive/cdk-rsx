//! Read the participant constants evaluated by rustc for this Wasm target.
//! A declaration describes policy. It cannot establish that the peer honors it.
use super::{array, field};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use wasmparser::{Parser, Payload};

const SECTION: &str = "icp:private cdk-rsx-takt-participants-v1";

pub(super) fn participants(raw: &[u8], workflow: &Value) -> Result<Vec<Value>> {
    let signature = field(&workflow["workflow"], "signature")?;
    ensure!(
        signature.len() == 64 && signature.bytes().all(|b| b.is_ascii_hexdigit()),
        "invalid Takt definition signature"
    );
    let mut expected = [0; 32];
    for (i, byte) in expected.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&signature[i * 2..i * 2 + 2], 16)?;
    }

    // The linker can concatenate several records in any order. Ignore other
    // definitions, but require a bijection for the selected workflow.
    let mut compiled = BTreeMap::new();
    for payload in Parser::new(0).parse_all(raw) {
        let Payload::CustomSection(section) = payload? else {
            continue;
        };
        if section.name() != SECTION {
            continue;
        }
        let mut data = section.data_reader();
        while !data.eof() {
            let definition = data.read_bytes(32)?;
            let node = data.read_u32()? as usize;
            let safety = ["ReadOnly", "Idempotent", "Reconcile"]
                .get(data.read_u8()? as usize)
                .context("unknown compiled participant safety")?;
            let evidence = ["ReadOnly", "Receipt", "Reconcile"]
                .get(data.read_u8()? as usize)
                .context("unknown compiled participant evidence")?;
            let size = data.read_u32()? as usize;
            let contract_id = std::str::from_utf8(data.read_bytes(size)?)?;
            ensure!(
                !contract_id.is_empty() && (*evidence != "ReadOnly" || *safety == "ReadOnly"),
                "invalid compiled participant contract"
            );
            if definition == expected {
                ensure!(
                    compiled
                        .insert(node, (safety, evidence, contract_id))
                        .is_none(),
                    "duplicate compiled Takt participant for node {node}"
                );
            }
        }
    }

    let mut declarations = BTreeMap::new();
    for entry in array(workflow, "obligations")?
        .iter()
        .filter(|o| o["kind"] == "participant")
    {
        ensure!(
            declarations
                .insert(field(entry, "pointer")?, entry)
                .is_none(),
            "duplicate participant declaration"
        );
    }
    let mut rows = Vec::new();
    for (node, state) in array(workflow, "states")?.iter().enumerate() {
        ensure!(state["id"] == node, "unexpected generated node order");
        if field(state, "kind")? != "Remote" {
            continue;
        }
        let pointer = field(state, "pointer")?;
        let declaration = declarations
            .remove(format!("{pointer}/Contract").as_str())
            .with_context(|| format!("missing participant declaration at {pointer}"))?;
        let contract = field(state, "contract")?;
        ensure!(
            declaration["symbol"] == contract && declaration["state"] == state["name"],
            "participant declaration mismatch at {pointer}"
        );
        let (safety, evidence, contract_id) = compiled
            .remove(&node)
            .with_context(|| format!("missing compiled Takt participant at {pointer}"))?;
        rows.push(json!({
            "id":node, "node":node, "pointer":pointer, "contract":contract,
            "binding":field(declaration, "binding")?, "contractId":contract_id,
            "safety":safety, "evidence":evidence,
        }));
    }
    ensure!(
        declarations.is_empty() && compiled.is_empty(),
        "unexpected participant outside the generated Remote nodes"
    );
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workflow() -> Value {
        json!({
            "workflow":{"signature":"ab".repeat(32)},
            "states":[{"id":0,"kind":"Choice"},
                {"id":1,"kind":"Remote","pointer":"/States/Send","name":"Send","contract":"R.c"}],
            "obligations":[{"pointer":"/States/Send/Contract","kind":"participant",
                "state":"Send","symbol":"R.c","binding":"crate::rules::c"}]
        })
    }

    fn record(node: u32, safety: u8, evidence: u8) -> Vec<u8> {
        let mut data = vec![0xab; 32];
        data.extend(node.to_le_bytes());
        data.extend([safety, evidence]);
        data.extend(1u32.to_le_bytes());
        data.push(b'c');
        data
    }

    fn wasm(sections: &[&[u8]]) -> Vec<u8> {
        let mut bytes = b"\0asm\x01\0\0\0".to_vec();
        for data in sections {
            let len = SECTION.len() + 1 + data.len();
            assert!(len < 128);
            bytes.extend([0, len as u8, SECTION.len() as u8]);
            bytes.extend(SECTION.as_bytes());
            bytes.extend(*data);
        }
        bytes
    }

    #[test]
    fn compiled_modes_are_selected_by_signature_and_node() {
        for (tag, mode, evidence) in [
            (0, "ReadOnly", "ReadOnly"),
            (1, "Idempotent", "Receipt"),
            (2, "Reconcile", "Reconcile"),
        ] {
            let mut other = record(1, 0, 0);
            other[0] = 0xff;
            other.extend(record(1, tag, tag));
            let rows = participants(&wasm(&[&other]), &workflow()).unwrap();
            assert_eq!(
                rows,
                [json!({"id":1,"node":1,"pointer":"/States/Send",
                "contract":"R.c","contractId":"c","binding":"crate::rules::c",
                "safety":mode,"evidence":evidence})]
            );
        }
    }

    #[test]
    fn reject_missing_extra_ambiguous_stale_or_invalid_records() {
        let valid = record(1, 2, 2);
        let mut stale = valid.clone();
        stale[0] = 0;
        for input in [
            wasm(&[]),
            wasm(&[&stale]),
            wasm(&[&valid, &record(0, 1, 1)]),
            wasm(&[&valid, &record(1, 1, 1)]),
            wasm(&[&valid[..42]]),
            wasm(&[&record(1, 1, 0)]),
            wasm(&[&record(1, 3, 1)]),
            wasm(&[&record(1, 2, 3)]),
        ] {
            assert!(participants(&input, &workflow()).is_err());
        }
        let mut model = workflow();
        model["states"][1]["contract"] = json!("R.other");
        assert!(participants(&wasm(&[&valid]), &model).is_err());
    }
}
