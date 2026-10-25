//! Complete fresh public-key verification; all mutable work is call-local.
use crate::{api::{FreshEcdsaItem, FreshEcdsaReport}, driver::instructions};
use cdk_rsx_crypto_secp256k1::{self as secp, Error, LowSPolicy, NativeEcdsaVerificationConstants, NativePreparedEcdsaPublicKey};
use std::{collections::BTreeMap, hint::black_box};

const POLICY: LowSPolicy = LowSPolicy::RequireLowS;

// Backend0: direct GLV.1: fresh native table per record.2: diagnostic reuse
// within this call only.3/4/5: checked-hint arithmetic/placement candidates.
pub(crate) fn verify(items: &[FreshEcdsaItem], backend: u8, control: bool) -> FreshEcdsaReport {
    let mut report = FreshEcdsaReport { ok: false, error: String::new(), control, backend,
        logical_operations: 0, verified: Vec::new(), item_errors: Vec::new(), native_tables_built: 0,
        within_call_key_reuses: 0, body_instructions: 0 };
    if items.is_empty() || items.len() > 500 || backend > 5 {
        report.error = "fresh verification requires1..500 records and backend0..5".into(); return report;
    }
    let start = instructions();
    // Allocation, constants/table construction and destruction are inside this
    // interval. The Wire decoder and final reply remain in the endpoint total.
    let mut verified = vec![false; items.len()];
    let mut errors = vec![0; items.len()];
    let mut tables = BTreeMap::new();
    let constants = if backend == 5 && !control { Some(Box::new(NativeEcdsaVerificationConstants::new())) } else { None };
    let mut built = 0;
    let mut reused = 0;
    kernel(black_box(items), backend, control, &mut verified, &mut errors, &mut tables,
        constants.as_deref(), &mut built, &mut reused);
    drop(tables); drop(constants);
    report.body_instructions = instructions() - start;
    report.logical_operations = items.len() as u16; report.verified = verified; report.item_errors = errors;
    report.native_tables_built = built; report.within_call_key_reuses = reused; report.ok = true;
    report
}

#[inline(never)]
fn native_verify(key: &NativePreparedEcdsaPublicKey, row: &FreshEcdsaItem, backend: u8,
    constants: Option<&NativeEcdsaVerificationConstants>) -> Result<bool, Error> {
    match row.hint.as_ref() {
        None => key.verify_prehash(black_box(&row.digest), black_box(&row.signature), POLICY),
        Some(hint) => match backend {
            3 => key.verify_prehash_with_hint_jacobian(black_box(&row.digest), black_box(&row.signature), black_box(hint), POLICY),
            4 => key.verify_prehash_with_hint_jacobian_window8(black_box(&row.digest), black_box(&row.signature), black_box(hint), POLICY),
            5 => key.verify_prehash_with_hint_and_constants(black_box(&row.digest), black_box(&row.signature), black_box(hint), POLICY, constants.expect("backend5 constants")),
            _ => key.verify_prehash_with_hint(black_box(&row.digest), black_box(&row.signature), black_box(hint), POLICY),
        },
    }
}

#[inline(never)]
fn kernel(items: &[FreshEcdsaItem], backend: u8, control: bool, verified: &mut [bool], errors: &mut [u8],
    tables: &mut BTreeMap<Vec<u8>, NativePreparedEcdsaPublicKey>, constants: Option<&NativeEcdsaVerificationConstants>,
    built: &mut u16, reused: &mut u16) {
    for (index, row) in items.iter().enumerate() {
        if control { black_box(row); verified[index] = black_box(false); errors[index] = black_box(0); continue; }
        if backend >= 3 && row.hint.is_none() { errors[index] = 3; continue; }
        let result = if backend == 0 {
            match black_box(row.hint.as_ref()) {
                Some(hint) => secp::verify_prehash_with_hint(black_box(&row.public_key), black_box(&row.digest), black_box(&row.signature), black_box(hint), POLICY),
                None => secp::verify_prehash(black_box(&row.public_key), black_box(&row.digest), black_box(&row.signature), POLICY),
            }
        } else if backend == 2 {
            // Exact encoded bytes are reused only in this message. Every record
            // still parses signature/scalars and checks s*w==1 independently.
            if tables.contains_key(&row.public_key) {
                *reused += 1;
                native_verify(&tables[&row.public_key], row, backend, constants)
            } else {
                match NativePreparedEcdsaPublicKey::from_sec1(black_box(&row.public_key)) {
                    Err(error) => Err(error),
                    Ok(table) => { *built += 1; let answer = native_verify(&table, row, backend, constants);
                        tables.insert(row.public_key.clone(), table); answer }
                }
            }
        } else {
            // Rolling temporary: a many-key call does not retain100 tables
            // merely for placement. Its current record's table drops here.
            match NativePreparedEcdsaPublicKey::from_sec1(black_box(&row.public_key)) {
                Err(error) => Err(error),
                Ok(table) => { *built += 1; native_verify(&table, row, backend, constants) }
            }
        };
        match black_box(result) {
            Ok(answer) => { verified[index] = answer; errors[index] = 0; }
            Err(Error::InverseHint) => { verified[index] = false; errors[index] = 1; }
            Err(_) => { verified[index] = false; errors[index] = 2; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hex(value: &str) -> Vec<u8> { value.as_bytes().chunks_exact(2).map(|pair|
        u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect() }
    fn item() -> FreshEcdsaItem {
        let row = include_str!("../../../algo/secp256k1/tests/vectors/independent-ecdsa.csv").lines().nth(1).unwrap();
        let fields: Vec<_> = row.split(',').collect();
        let signature = hex(fields[3]);
        FreshEcdsaItem { public_key: hex(fields[1]), digest: hex(fields[2]).try_into().unwrap(),
            hint: Some(secp::Signature::from_bytes(&signature).unwrap().inverse_hint().to_bytes()), signature }
    }
    #[test]
    fn fresh_all_backends_process100_without_cross_call_state_and_do_not_skip_after_errors() {
        for backend in 0..=5 {
            let input = vec![item(); 100];
            for _ in 0..2 {
                let result = verify(&input, backend, false);
                assert!(result.ok); assert_eq!(result.logical_operations, 100);
                assert!(result.verified.iter().all(|v| *v));
                assert!(result.item_errors.iter().all(|v| *v == 0));
                assert_eq!(result.native_tables_built, if backend == 0 { 0 } else if backend == 2 { 1 } else { 100 });
                assert_eq!(result.within_call_key_reuses, if backend == 2 { 99 } else { 0 });
            }
            let mut input = input; input[0].public_key[0] = 255; input[50].hint = Some([1; 32]); input[99].digest[0] ^= 1;
            let result = verify(&input, backend, false);
            assert_eq!(result.item_errors[0], 2); assert_eq!(result.item_errors[50], 1);
            assert!(!result.verified[99]); assert_eq!(result.verified.iter().filter(|v| **v).count(), 97);
            let control = verify(&input, backend, true);
            assert!(control.ok && control.control); assert_eq!(control.logical_operations, 100);
            assert_eq!(control.native_tables_built, 0);
        }
    }
    #[test]
    fn fresh_wire_full500_max_width_inputs_fit_exact_visitor_bound() {
        let items = vec![FreshEcdsaItem { public_key: vec![255; 65], digest: [255; 32],
            signature: vec![255; 64], hint: Some([255; 32]) }; 500];
        let request = (items, u8::MAX, true);
        let below = cdk_rsx::wire::Limits { nodes: crate::FRESH_REQUEST.nodes - 1, ..crate::FRESH_REQUEST };
        assert!(cdk_rsx::wire::encode(&request, below).is_err());
        let encoded = cdk_rsx::wire::encode(&request, crate::FRESH_REQUEST).unwrap();
        assert_eq!(encoded.len(), 98004);
        let (rows, _, _): (Vec<FreshEcdsaItem>, u8, bool) = cdk_rsx::wire::decode(&encoded, crate::FRESH_REQUEST).unwrap();
        assert_eq!(rows.len(), 500);
    }
}
