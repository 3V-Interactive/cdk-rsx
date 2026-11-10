#!/usr/bin/env python3
"""Read-only audit of root-built emitted proximity programs; no Rust tooling.

All output is confined to the review directory. Evaluates the exact emitted
gate tables independently, including complemented edges and fresh liveness/
topology/count/depth calculations, over all 65,536 position pairs per radius.
"""
import argparse
import hashlib
import json
import re
from pathlib import Path


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def field(body, name):
    result = re.search(rf"\b{re.escape(name)}:\s*(\d+)\b", body)
    assert result is not None, name
    return int(result[1])


def input_vectors():
    result = [0]
    for owner_shift in (8, 0):
        for bit in range(8):
            vector = 0
            for assignment in range(65536):
                vector |= ((assignment >> (owner_shift + bit)) & 1) << assignment
            result.append(vector)
    return result


def oracle(radius):
    result = 0
    for a in range(256):
        for b in range(256):
            verdict = abs((a & 15) - (b & 15)) <= radius and abs((a >> 4) - (b >> 4)) <= radius
            result |= int(verdict) << (a * 256 + b)
    return result


def inspect(source, radius, inputs):
    symbol = f"PROXIMITY_{radius}"
    gates_body = re.search(rf"static {symbol}_GATES:\s*&\[Gate\]\s*=\s*&\[(.*?)\];", source, re.S)
    program_body = re.search(rf"pub static {symbol}:\s*Program\s*=\s*Program\s*\{{(.*?)\n\}};", source, re.S)
    assert gates_body is not None and program_body is not None, symbol
    text = program_body[1]
    assert field(text, "declared_alice_inputs") == 8
    assert field(text, "declared_bob_inputs") == 8
    assert re.search(r"walls:\s*&\[\]", text)
    runtime_name = re.search(r'name:\s*"([^"]+)"', text)[1]
    assert "private_proximity_2d" in runtime_name and str(radius) in runtime_name
    gates = [(op, int(a), int(b)) for op, a, b in re.findall(
        r"Gate\s*\{\s*op:\s*Op::(And|Xor),\s*a:\s*Lit\((\d+)\),\s*b:\s*Lit\((\d+)\)\s*\},?", gates_body[1])]
    assert len(gates) == gates_body[1].count("Gate {"), "Unparsed gate"
    output = int(re.search(r"output:\s*Lit\((\d+)\)", text)[1])
    wire_count = field(text, "wire_count")
    assert wire_count == 17 + len(gates)
    depths = [0] * 17
    values = inputs.copy()
    mask = (1 << 65536) - 1
    previous_schedule = (0, False)
    for index, (op, a, b) in enumerate(gates):
        assert a >> 1 < 17 + index and b >> 1 < 17 + index, (symbol, index, "topology")
        depth = max(depths[a >> 1], depths[b >> 1]) + (op == "And")
        schedule = (depth, op != "And")
        assert schedule >= previous_schedule, (symbol, index, "depth schedule")
        previous_schedule = schedule
        depths.append(depth)
        av = values[a >> 1] ^ (mask if a & 1 else 0)
        bv = values[b >> 1] ^ (mask if b & 1 else 0)
        values.append(av & bv if op == "And" else av ^ bv)
    assert output >> 1 < wire_count
    actual = values[output >> 1] ^ (mask if output & 1 else 0)
    expected = oracle(radius)
    assert actual == expected, (symbol, (actual ^ expected).bit_count())
    live, pending = set(), [output >> 1]
    while pending:
        wire = pending.pop()
        if wire in live:
            continue
        live.add(wire)
        if wire >= 17:
            _, a, b = gates[wire - 17]
            pending += [a >> 1, b >> 1]
    assert all(i in live for i in range(17, wire_count)), "Dead emitted gate"
    alice = [i for i in range(8) if i + 1 in live]
    bob = [i for i in range(8) if i + 9 in live]
    for name, independently_live in (("used_alice_inputs", alice), ("used_bob_inputs", bob)):
        indices = re.search(rf"\b{name}:\s*&\[([^\]]*)\]", text)[1]
        assert [int(i) for i in re.findall(r"\d+", indices)] == independently_live == list(range(8))
    assert re.search(r"needs_constant:\s*false", text) and 0 not in live
    and_count = sum(op == "And" for op, _, _ in gates)
    xor_count = len(gates) - and_count
    and_depth = max(depths[index + 17] for index, (op, _, _) in enumerate(gates) if op == "And")
    assert and_count == field(text, "and_count") == 17
    assert xor_count == field(text, "xor_count") == (28 if radius == 4 else 32)
    assert and_depth == field(text, "and_depth") == 8
    return {"symbol": symbol, "runtime_name": runtime_name, "radius": radius,
            "and_count": and_count, "xor_count": xor_count, "and_depth": and_depth,
            "wire_count": wire_count, "live_alice_indices": alice, "live_bob_indices": bob,
            "needs_constant": False, "request_payload_bytes": 128 + 32 * and_count,
            "request_frame_bytes": 84 + 128 + 32 * and_count, "reply_frame_bytes": 100,
            "logical_ot_inputs": len(bob), "tested_position_pairs": 65536,
            "mismatches": 0, "positive_pairs": expected.bit_count(),
            "truth_table_sha256_lsb_first": hashlib.sha256(actual.to_bytes(8192, "little")).hexdigest()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("programs", type=Path)
    parser.add_argument("--source-root", type=Path, default=Path("/srv/shared/code/newstack"))
    parser.add_argument("--output", type=Path, default=Path(__file__).with_name("generated-program-audit.json"))
    args = parser.parse_args()
    here = Path(__file__).resolve().parent
    destination = args.output.resolve()
    assert destination.is_relative_to(here), "Audit outputs must remain in the review directory"
    source = args.programs.read_text()
    inputs = input_vectors()
    paths = ["crypto/algo/private-los/build.rs", "crypto/algo/private-los/src/compiler.rs",
             "crypto/algo/private-los/src/program.rs", "crypto/algo/private-los/src/runtime.rs",
             "crypto/algo/private-los/src/lib.rs", "crypto/algo/private-los/tests/proximity.rs"]
    receipt = {"status": "PASS", "scope": "Exact root-built generated gate tables, independently evaluated; not a timing/OT/crypto security result",
               "emitted_programs": str(args.programs.resolve()), "emitted_programs_sha256": sha(args.programs),
               "review_script_sha256": sha(Path(__file__)),
               "source_sha256": {p: sha(args.source_root / p) for p in paths},
               "programs": [inspect(source, radius, inputs) for radius in (1, 2, 4)]}
    destination.write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
