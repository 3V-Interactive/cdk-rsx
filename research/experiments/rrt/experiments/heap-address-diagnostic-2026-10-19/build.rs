use std::path::PathBuf;
fn replace(source: &mut String, old: &str, new: &str) {
    assert_eq!(source.matches(old).count(), 1, "runner source boundary changed: {old}");
    *source = source.replacen(old, new, 1);
}
fn main() {
    // include_str makes content freshness track the reused typed client source.
    let mut source = include_str!("../../../../bench/app-scenarios/runner/src/main.rs").to_owned();
    replace(&mut source, "//! Typed PocketIC", "// Typed PocketIC");
    let start = source.find("    // Diagnostic only, after the unchanged population").unwrap();
    let end = source[start..].find("    pic.stop_canister(cid, None).unwrap();").unwrap() + start;
    source.replace_range(start..end, "");
    replace(&mut source,
        "        for (name, setup, actions) in cases(n) {",
        "        for (name, setup, actions) in cases(n) {\n            if !matches!(name, \"preview-available\" | \"preview-missing\") { continue; }");
    replace(&mut source,
        "            let after_cycles = pic.cycle_balance(cid);",
        "            let after_cycles = pic.cycle_balance(cid);\n            let preview_phases = if observed { phase_totals(&pic, cid) } else { [0; 6] };\n            if observed && std::env::var_os(\"PREVIEW_ALLOCATION_PROBE\").is_none() { assert!(preview_phases.windows(2).all(|x| x[0] < x[1])); }");
    replace(&mut source,
        "\"whole_instructions\":whole,",
        "\"whole_instructions\":whole,\"preview_phases\":preview_phases,");
    replace(&mut source,
        "\"heap_addresses\":heap_addresses,",
        "");
    replace(&mut source,
        "                    assert_eq!(result[\"heap_addresses\"], original[\"heap_addresses\"]);\n                    result[\"original_observed_addresses_identical\"] = json!(true);\n",
        "");
    replace(&mut source,
        "    assert!(sizes.iter().all(|n| *n >= 100 && n % 2 == 0));",
        "    assert_eq!(sizes, [100], \"diagnostic is bounded to N100\");");
    let start = source.find("fn totals(").unwrap();
    let end = source[start..].find("\nfn ").unwrap() + start;
    let phases = source[start..end].replace("fn totals(", "fn phase_totals(")
        .replace("benchmark_instruction_totals", "benchmark_preview_phases");
    source.insert_str(end, &format!("\n{phases}\n"));
    std::fs::write(PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("runner.rs"), source).unwrap();
}
