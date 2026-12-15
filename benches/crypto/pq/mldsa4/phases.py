"""Attribute fuel on separate phase builds. Hooks perturb counts, so report totals too."""
from collections import Counter
import json
from pathlib import Path
import re
import sys

from measure import FUEL, MODES, Probe, digest, disassemble, engine, load, w


def phase(path):
    if "9unpack_t1" in path:
        return "public_decode"
    if "13sample_prefix" in path:
        return "matrix_sampling"
    if "11public_poly" in path:
        return "public_transform"
    if "expand_row" in path:
        return "matrix_permutation" if "7permuteKj2" in path else "matrix_other"
    if "prepare_paired_bytes" in path or "9hash_keys" in path:
        return "key_hash"
    if "8decode_z" in path:
        return "response_decode"
    if "6verify7simd1287forward" in path or "verification_transform" in path:
        return "response_challenge_transform"
    if "11row_product" in path:
        return "row_product"
    if "15inverse_product" in path:
        return "inverse"
    if "16encode_high_bits" in path:
        return "hints_encoding"
    if "16sample_challenge" in path:
        return "challenge_sampling"
    if "6keccak" in path or "4Pair6finish" in path or "20short_representative" in path:
        return "message_challenge_hash"
    return "other"


def instrument(path, batch, classify):
    names = ["run"]
    frames = [0]
    calls, fuel, hashes = Counter(), Counter(), Counter()
    last = FUEL

    def wrap(match):
        name = match[1]
        if "cdk_rsx_crypto_" not in name:
            return match[0]
        if name not in names:
            names.append(name)
        i = names.index(name)
        return f"i32.const {i} call $probe {match[0]} i32.const {-i} call $probe"

    def event(remaining, i):
        nonlocal last
        fuel[classify("/".join(names[j] for j in frames))] += last - remaining
        last = remaining
        if i > 0:
            frames.append(i)
            calls[names[i]] += 1
            if "7permuteKj" in names[i]:
                group = classify("/".join(names[j] for j in frames))
                hashes[group, 2 if "7permuteKj2" in names[i] else 1] += 1
        else:
            assert frames.pop() == -i

    # Hook named direct calls in WABT text, preserving operands and results.
    wat = re.sub(r"\bcall (\$[\w.]+)", wrap, disassemble(path))
    hook = '  (import "probe" "probe" (func $probe (param i32)))\n'
    wat = wat.replace("  (func ", hook + "  (func ", 1)
    binary = w.wat2wasm(wat)
    runtime = engine(True)
    total = Probe(runtime, w.Module(runtime, binary), event).call(batch)
    assert frames == [0]
    fuel["other"] += total - (FUEL - last)
    assert sum(fuel.values()) == total
    return binary, total, fuel, calls, hashes


def profile(path, batch):
    binary, total, fuel, calls, hashes = instrument(path, batch, phase)
    counts = {}
    for symbol, per_key in {
        "9unpack_t1": 4, "13sample_prefix": 16, "8decode_z": 4,
        "6verify7simd1287forward": 9, "7simd12811row_product": 4, "15inverse_product": 4,
        "16encode_high_bits": 4, "16sample_challenge": 1,
    }.items():
        counts[symbol] = sum(count for name, count in calls.items() if symbol in name)
        assert counts[symbol] == batch.n * per_key, (symbol, counts)
    # Two independent SHAKE states still require one paired permutation.
    assert hashes["matrix_permutation", 2] == 40 * batch.n
    assert sum(count * lanes for (_, lanes), count in hashes.items()) == 99 * batch.n
    counts.update({f"{group}_x{lanes}": count for (group, lanes), count in hashes.items()})
    return dict(module=digest(path.read_bytes()), instrumented=digest(binary),
                input=batch.sha, total=total, fuel=fuel, calls=counts)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run with assertions enabled")
    batch = load(Path(sys.argv[2]), 100)["distinct0"]
    for bits in (32, 64):
        for mode in MODES:
            path = Path(sys.argv[1]) / mode / f"phase{bits}.wasm"
            print(json.dumps(dict(bits=bits, mode=mode, **profile(path, batch))))
