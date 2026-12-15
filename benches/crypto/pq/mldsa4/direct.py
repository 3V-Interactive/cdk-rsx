"""Instrument the separate wasm32 probes built by direct.sh, using complete public groups."""
import json
from pathlib import Path
import sys

from measure import Batch, Probe, digest, engine, stack_copy, w
from phases import instrument


def classify(path):
    # Assign nested calls to the narrowest boundary first. In particular,
    # expand_rows invokes public_poly and decode_response invokes forward.
    for marker, group in (
        ("final_comparison", "comparison"),
        ("unpack_t1", "key_decode"),
        ("public_poly", "key_transform"),
        ("sample_prefix", "matrix_sampling"),
        ("expand_row", "matrix_shake_setup"),
        ("prepare_paired_bytes", "key_hash_setup"),
        ("hash_keys", "key_hash_setup"),
        ("6verify7simd1287forward", "response_challenge_transform"),
        ("verification_transform", "response_challenge_transform"),
        ("decode_response", "signature_decode"),
        ("row_product", "product"),
        ("inverse_product", "inverse"),
        ("encode_high_bits", "hints_encoding"),
        ("sample_challenge", "challenge_sampling"),
        ("challenges", "challenge_sampling"),
        ("representative", "message_hash"),
        ("4Pair6finish", "reconstruction_hash"),
        ("check_equation", "reconstruction_hash"),
    ):
        if marker in path:
            return group
    return "other"


def report(root, batch):
    runtime = engine(True)
    original = root / "original.wasm"
    module = w.Module.from_file(runtime, str(original))
    raw = Probe(runtime, module).call(batch)
    stack = Probe(runtime, w.Module(runtime, stack_copy(original, 32))).call(batch)
    path = root / "phases.wasm"
    binary, total, fuel, calls, _ = instrument(path, batch, classify)
    # Check every phase boundary needed for the comparison, including the
    # prepared tail. A changed compiler or a missing wrapper must fail closed.
    counts = {}
    for symbol, expected in {
        "9unpack_t1": 4 * batch.keys, "13sample_prefix": 16 * batch.keys,
        "8decode_z": 4 * batch.n, "7simd12811row_product": 4 * batch.n,
        "15inverse_product": 4 * batch.n, "16encode_high_bits": 4 * batch.n,
        "16final_comparison": batch.n,
    }.items():
        counts[symbol] = sum(count for name, count in calls.items() if symbol in name)
        assert counts[symbol] == expected, (symbol, counts, expected)
    assert len(fuel) == 15 and all(value > 0 for value in fuel.values()), fuel
    return dict(name=batch.name, n=batch.n, keys=batch.keys, input=batch.sha,
                original=digest(original.read_bytes()), phases=digest(path.read_bytes()),
                instrumented=digest(binary), raw=raw, stack=stack, total=total,
                fuel=fuel, calls=counts)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run with assertions enabled")
    for item in ("ml-distinct", "ml-one-key", "ml-interleaved", "ml-mixed"):
        data = Path(sys.argv[2]) / item
        oracle = {item: {"expected": [1] * 500, "sha256": digest(data.read_bytes())}}
        batch = Batch(data, 85, oracle)
        print(json.dumps(report(Path(sys.argv[1]), batch)))
