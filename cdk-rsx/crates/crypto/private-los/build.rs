#[path = "src/compiler.rs"]
mod compiler;
#[path = "src/maps.rs"]
mod maps;
#[path = "src/program.rs"]
#[allow(dead_code)]
mod program;

use std::fmt::Write;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for path in [
        "build.rs",
        "src/compiler.rs",
        "src/maps.rs",
        "src/program.rs",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    compiler::verify_geometry_widths();
    let map_definitions: [(&str, &str, &[program::Wall], &str); 4] = [
        (
            "MAP_0",
            "private_los_2d/map-0",
            &maps::WALLS_0,
            "&crate::maps::WALLS_0",
        ),
        (
            "MAP_4",
            "private_los_2d/map-4",
            &maps::WALLS_4,
            "&crate::maps::WALLS_4",
        ),
        (
            "MAP_16",
            "private_los_2d/map-16",
            &maps::WALLS_16,
            "&crate::maps::WALLS_16",
        ),
        (
            "MAP_64",
            "private_los_2d/map-64",
            &maps::WALLS_64,
            "&crate::maps::WALLS_64",
        ),
    ];
    let mut source = String::from(
        "// Build-generated immutable Boolean programs.\nuse crate::program::{Program, Gate, Lit, Op};\n",
    );
    let mut statistics = String::from("[\n");
    for (symbol, name, walls, walls_expression) in map_definitions {
        let optimized = compiler::compile_los(name, walls);
        let conservative = compiler::compile_los_with_width(name, walls, 12);
        compiler::check_width_equivalence(&optimized, &conservative);
        optimized.emit_rust(symbol, walls_expression, &mut source)?;
        report(&optimized, &mut statistics)?;
    }
    for (symbol, compiled) in [
        ("EQUALITY_8", compiler::compile_equality8()),
        ("SELECTOR_256", compiler::compile_selector256()),
    ] {
        compiled.emit_rust(symbol, "&[]", &mut source)?;
        report(&compiled, &mut statistics)?;
    }
    for (symbol, radius) in [("PROXIMITY_1", 1), ("PROXIMITY_2", 2), ("PROXIMITY_4", 4)] {
        let compiled = compiler::compile_proximity(radius);
        compiler::check_proximity(&compiled, radius);
        compiled.emit_rust(symbol, "&[]", &mut source)?;
        report(&compiled, &mut statistics)?;
    }
    statistics.truncate(statistics.len() - 2);
    statistics.push_str("\n]\n");
    let destination = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(destination.join("programs.rs"), source)?;
    std::fs::write(destination.join("program-stats.json"), statistics)?;
    Ok(())
}

fn report(compiled: &compiler::CompiledProgram, statistics: &mut String) -> std::fmt::Result {
    let request_payload_bytes = compiled.used_alice_inputs.len() * 16
        + compiled.and_count as usize * 32
        + usize::from(compiled.needs_constant) * 16;
    assert!(
        request_payload_bytes <= 1_048_576,
        "generated request exceeds frame bound"
    );
    println!(
        "cargo:warning=private-los {}: walls={} AND={} XOR={} depth={} live_alice={} live_bob={} constant={}",
        compiled.name,
        compiled.walls.len(),
        compiled.and_count,
        compiled.xor_count,
        compiled.and_depth,
        compiled.used_alice_inputs.len(),
        compiled.used_bob_inputs.len(),
        compiled.needs_constant
    );
    writeln!(
        statistics,
        "{{\"name\":{:?},\"walls\":{},\"and_count\":{},\"xor_count\":{},\"and_depth\":{},\"wire_count\":{},\"live_alice\":{},\"live_bob\":{},\"needs_constant\":{}}},",
        compiled.name,
        compiled.walls.len(),
        compiled.and_count,
        compiled.xor_count,
        compiled.and_depth,
        compiled.wire_count,
        compiled.used_alice_inputs.len(),
        compiled.used_bob_inputs.len(),
        compiled.needs_constant
    )
}
