#!/usr/bin/env python3
"""Independent bounded review model; no build, server, third-party Python module.

Reads the frozen Rust expressions from Git. Integer/interval operations model
one SIMD lane; lane ordering and source control flow are reviewed separately.
This is executable review evidence, not a formal Rust/Wasm verification tool.
"""
import argparse
import ast
import hashlib
import json
import random
import re
import subprocess
from pathlib import Path

COMMIT = "2c3f3718d4e57244d319e190214a553c59378ede"
BASE = "crypto/algo/curves/vendor/curve25519-dalek/"
FIELD = BASE + "src/montgomery/simd128/kernels/field.rs"
SHARED = BASE + "src/backend/serial/wasm_simd128/field.rs"
LANES = BASE + "src/backend/serial/wasm_simd128/lanes.rs"
KERNEL = BASE + "src/montgomery/simd128/kernels/mod.rs"
PARENT = BASE + "src/montgomery/simd128.rs"
SERIAL = BASE + "src/backend/serial/u32/field.rs"
FIXTURE = "crypto/algo/curves/tests/x25519-oracles/openssl-x25519.dat"
BITS = [26 if i % 2 == 0 else 25 for i in range(10)]
RADIX = [1 << b for b in BITS]
R = [b - 1 + 65536 for b in RADIX]
ORDER = [0, 4, 1, 5, 2, 6, 3, 7, 4, 8]
P = 2**255 - 19
STATS = {}


def record(label, value, width):
    assert 0 <= value < 1 << width, (label, value, width)
    STATS[label] = max(STATS.get(label, 0), value)


class I:
    def __init__(self, lo, hi, width):
        assert 0 <= lo <= hi < 1 << width
        self.lo, self.hi, self.width = lo, hi, width


def add(a, b):
    if not isinstance(a, I):
        return a + b
    assert a.width == b.width
    record("add" + str(a.width), a.hi + b.hi, a.width)
    return I(a.lo + b.lo, a.hi + b.hi, a.width)


def sub(a, b):
    if not isinstance(a, I):
        assert a >= b
        return a - b
    assert a.width == b.width and a.lo >= b.hi, (a.lo, b.hi)
    record("sub" + str(a.width), a.hi - b.lo, a.width)
    return I(a.lo - b.hi, a.hi - b.lo, a.width)


def scale(a, n):
    if not isinstance(a, I):
        return a * n
    record("scale" + str(a.width), a.hi * n, a.width)
    return I(a.lo * n, a.hi * n, a.width)


def product(a, b):
    if not isinstance(a, I):
        return a * b
    assert a.width == b.width == 32
    record("product64", a.hi * b.hi, 64)
    return I(a.lo * b.lo, a.hi * b.hi, 64)


def shr(a, bits):
    if not isinstance(a, I):
        return a >> bits
    return I(a.lo >> bits, a.hi >> bits, a.width)


def mask(a, bits):
    if not isinstance(a, I):
        return a & ((1 << bits) - 1)
    # Deliberately discard correlations and allow the whole mask range.
    return I(0, min(a.hi, (1 << bits) - 1), a.width)


def constant(n, sample):
    return I(n, n, sample.width) if isinstance(sample, I) else n


def reduce(z):
    z = list(z)
    def carry(i):
        c = shr(z[i], BITS[i])
        if isinstance(c, I) and c.width == 32:
            record("narrow_each_carry", c.hi, 32)
        z[i + 1] = add(z[i + 1], c)
        z[i] = mask(z[i], BITS[i])
    for i in ORDER:
        carry(i)
    c = shr(z[9], 25)
    if isinstance(c, I) and c.width == 32:
        record("narrow_top_carry", c.hi, 32)
        record("narrow_top_carry_times19", c.hi * 19, 32)
    z[0] = add(z[0], scale(c, 19))
    z[9] = mask(z[9], 25)
    carry(0)
    for i, a in enumerate(z):
        if isinstance(a, I):
            record("narrow_output", a.hi, 32)
            z[i] = I(a.lo, a.hi, 32)
    return z


def subtract(a, b, wide=False):
    z = []
    for i in range(10):
        bias = 16 * (RADIX[i] - (19 if i == 0 else 1))
        t = sub(add(a[i], constant(bias, a[i])), b[i])
        if wide and isinstance(t, I):
            t = I(t.lo, t.hi, 64)
        z.append(t)
    return reduce(z)


def body(source, signature):
    start = source.index("{", source.index(signature)) + 1
    pos, depth = start, 1
    while depth:
        depth += (source[pos] == "{") - (source[pos] == "}")
        pos += 1
    return source[start:pos - 1]


def compile_product(source, name):
    text = re.sub(r"//[^\n]*", "", body(source, "fn " + name + "_into("))
    statements = ["def operation(x, y):"]
    for name, expression in re.findall(r"let (\w+) = (.*?);", text, re.S):
        if name in ("x", "y"):
            continue
        tree = ast.parse(expression.strip(), mode="eval")
        allowed = (ast.Expression, ast.Call, ast.Name, ast.Load, ast.Constant,
                   ast.Subscript, ast.List, ast.Tuple)
        assert all(isinstance(node, allowed) for node in ast.walk(tree))
        statements.append("    " + name + " = " + " ".join(expression.split()))
    statements.append("    return reduce([" + ",".join("z" + str(i) for i in range(10)) + "])")
    env = {"__builtins__": {}, "add": add, "wadd": add, "scale": scale,
           "product": product, "reduce": reduce}
    exec("\n".join(statements), env)
    return env["operation"]


def value(a):
    total, shift = 0, 0
    for i in range(10):
        total += a[i] << shift
        shift += BITS[i]
    return total % P


def limbs(n):
    result = []
    for bits in BITS:
        result.append(n & ((1 << bits) - 1))
        n >>= bits
    return result


def reference_x25519(k, encoded_u):
    k = int.from_bytes(k, "little")
    k = (k & ((1 << 255) - 8)) | (1 << 254)
    u = int.from_bytes(encoded_u, "little") & ((1 << 255) - 1)
    x2, z2, x3, z3, previous = 1, 0, u, 1, 0
    for bit in range(254, -1, -1):
        current = (k >> bit) & 1
        if current ^ previous:
            x2, x3, z2, z3 = x3, x2, z3, z2
        previous = current
        a, b, c, d = (x2 + z2) % P, (x2 - z2) % P, (x3 + z3) % P, (x3 - z3) % P
        aa, bb, da, cb = a*a % P, b*b % P, d*a % P, c*b % P
        e = (aa - bb) % P
        x3, z3 = (da + cb)**2 % P, u * (da - cb)**2 % P
        x2, z2 = aa * bb % P, e * (aa + 121665*e) % P
    if previous:
        x2, x3, z2, z3 = x3, x2, z3, z2
    return (x2 * pow(z2, P - 2, P) % P).to_bytes(32, "little")


def source_limb_ladder(k, encoded_u, mul, square):
    """The reviewed ladder dataflow with Rust-parsed product expressions.

    Deliberately variable-time Python test code; not usable for real secrets.
    End inversion uses Python integers, while field closure covers the source's
    fixed exponentiation and prefix/reverse-product arithmetic separately.
    """
    k = (int.from_bytes(k, "little") & ((1 << 255) - 8)) | (1 << 254)
    u = limbs(int.from_bytes(encoded_u, "little") & ((1 << 255) - 1))
    x2, z2, x3, z3, previous = limbs(1), limbs(0), list(u), limbs(1), 0
    add_fe = lambda a,b: [x+y for x,y in zip(a,b)]
    for bit in range(254, -1, -1):
        current = (k >> bit) & 1
        if current ^ previous:
            x2, x3, z2, z3 = x3, x2, z3, z2
        previous = current
        a = add_fe(x2, z2)
        aa = square(a, a)
        b = subtract(x2, z2)
        bb = square(b, b)
        e = subtract(aa, bb)
        c, d = add_fe(x3, z3), subtract(x3, z3)
        da, cb = mul(d, a), mul(c, b)
        a = add_fe(da, cb)
        x3 = square(a, a)
        b = subtract(da, cb)
        c = square(b, b)
        z3, x2 = mul(u, c), mul(aa, bb)
        d = reduce([x*121665 for x in e])
        a = add_fe(aa, d)
        z2 = mul(e, a)
        assert all(x <= h for row in (x2,z2,x3,z3) for x,h in zip(row,R))
    if previous:
        x2, x3, z2, z3 = x3, x2, z3, z2
    return (value(x2) * pow(value(z2), P-2, P) % P).to_bytes(32, "little")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", type=Path, default=Path(__file__).resolve().parents[4])
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    def read(path):
        return subprocess.check_output(["git", "-C", str(args.repo), "show", COMMIT + ":" + path])
    paths = [FIELD, KERNEL, SHARED, LANES, PARENT, SERIAL, FIXTURE]
    sources = {path: read(path) for path in paths}
    source = sources[FIELD].decode()
    mul = compile_product(source, "mul")
    square = compile_product(source, "square")
    square_only = lambda a: square(a, a)
    clean = lambda s: re.sub(r"\s+", "", re.sub(r"//[^\n]*", "", s))
    for fn in ("reduce_into", "sub_narrow_into"):
        text = body(source, "fn " + fn + "(")
        calls = [int(n) for n in re.findall(r"carry(?:_narrow)?\(&mut z, (\d)\)", text)]
        assert calls == ORDER + [0], (fn, calls)
    for fn in ("mul", "square", "sub"):
        original = body(sources[SHARED].decode(), "pub fn " + fn + "(")
        original = original.replace("self.0", "a.0").replace("reduce(", "reduce_into(out, ")
        candidate = body(source, "fn " + ("sub_wide_into" if fn == "sub" else fn + "_into") + "(")
        assert clean(original) == clean(candidate), fn
    original = body(sources[SHARED].decode(), "pub(crate) fn reduce(")
    original = original.replace("Fe(core::array::from_fn(|i| narrow(z[i])))",
                                "for i in 0..10 { out.0[i] = narrow(z[i]); }")
    assert clean(original) == clean(body(source, "fn reduce_into("))
    assert clean(body(sources[SHARED].decode(), "fn carry(")) == clean(body(source, "fn carry("))
    run = body(sources[KERNEL].decode(), "fn run(")
    run = re.sub(r"let \(x, z\) = match kernel \{.*?\};",
                 "let (x, z) = ladder(&mut k, u);", run, flags=re.S)
    assert clean(run) == clean(body(sources[PARENT].decode(), "fn run("))

    envelope = [I(0, h, 32) for h in R]
    twice = [I(0, 2*h, 32) for h in R]
    # All reachable ladder products/squares see at most 2R. Inversion and
    # arbitrary-length global prefix/reverse products see at most R.
    outputs = {"mul_2R_2R": mul(twice, twice), "square_2R": square_only(twice),
               "a24_R": reduce([product(a, I(121665, 121665, 32)) for a in envelope]),
               "sub_R_R": subtract(envelope, envelope)}
    # from_bytes' fixed load3/load4 shifts, including the ignored bit255.
    loadmax = [(1<<32)-1, ((1<<24)-1)<<6, ((1<<24)-1)<<5,
               ((1<<24)-1)<<3, ((1<<24)-1)<<2, (1<<32)-1,
               ((1<<24)-1)<<7, ((1<<24)-1)<<5, ((1<<24)-1)<<4,
               ((1<<23)-1)<<2]
    outputs["decode_all_256_bit_inputs"] = reduce([I(0, h, 64) for h in loadmax])
    for result in outputs.values():
        assert all(a.hi <= bound for a, bound in zip(result, R))
    # Separate advertised subtraction envelope, much larger than reachable R.
    loose = [I(0, 7*b//2 - 1, 32) for b in RADIX]
    narrow = subtract(loose, loose)
    wide = subtract(loose, loose, wide=True)
    assert [(a.lo, a.hi) for a in narrow] == [(a.lo, a.hi) for a in wide]
    assert all(a.hi <= bound for a, bound in zip(narrow, R))
    assert max(a.hi + 16*(b - (19 if i == 0 else 1)) for i, (a, b) in enumerate(zip(loose, RADIX))) < 1 << 31

    rng = random.Random(0x583235353139)
    arithmetic_cases = 0
    tests = [[0]*10, [1]*10, R, [2*h for h in R]]
    tests += [[rng.randrange(2*h + 1) for h in R] for _ in range(512)]
    for a in tests:
        b = [rng.randrange(2*h + 1) for h in R]
        assert value(mul(a, b)) == value(a) * value(b) % P
        assert value(square_only(a)) == value(a)**2 % P
        assert value(reduce([x*121665 for x in a])) == value(a)*121665 % P
        arithmetic_cases += 3
    loosemax = [7*b//2 - 1 for b in RADIX]
    subtests = [([0]*10, loosemax), (loosemax, [0]*10), (loosemax, loosemax)]
    subtests += [([rng.randrange(h+1) for h in loosemax], [rng.randrange(h+1) for h in loosemax]) for _ in range(2048)]
    for a, b in subtests:
        result = subtract(a, b)
        assert result == subtract(a, b, wide=True)
        assert value(result) == (value(a) - value(b)) % P
        assert all(x <= h for x, h in zip(result, R))

    fixture = sources[FIXTURE]
    assert len(fixture) == 408*97
    nonzero = 0
    for off in range(0, len(fixture), 97):
        row = fixture[off:off+97]
        answer = reference_x25519(row[:32], row[32:64])
        assert answer == row[64:96], off//97
        assert bool(any(answer)) == bool(row[96]), off//97
        nonzero += bool(row[96])
    # Boundary zero/one, p-1/p/p+1/p+18/2^255-1, scalar extremes and selected
    # independent/single-u-bit rows, retaining intermediate representation.
    ladder_rows = [0, 1, 99, 100, 137, 138, 263, 392, 393] + list(range(394, 408))
    for index in ladder_rows:
        row = fixture[index*97:(index+1)*97]
        assert source_limb_ladder(row[:32], row[32:64], mul, square) == row[64:96], index
    # All 19 RFC noncanonical representatives and bit255 aliases, independently
    # of the source fixture's selected labels.
    key = bytes(range(32))
    for n in range(19):
        expected = reference_x25519(key, n.to_bytes(32, "little"))
        for u in (n, n+(1<<255), P+n, P+n+(1<<255)):
            assert reference_x25519(key, u.to_bytes(32, "little")) == expected
    receipt = {"result": "PASS", "source_commit": COMMIT,
               "source_sha256": {p: hashlib.sha256(b).hexdigest() for p,b in sources.items()},
               "invariant_R_inclusive": R,
               "range_outputs_inclusive": {k: [a.hi for a in v] for k,v in outputs.items()},
               "full_3p5_radix_sub_output_inclusive": [a.hi for a in narrow],
               "interval_maxima": STATS, "arithmetic_mod_p_checks": arithmetic_cases,
               "subtraction_cases": len(subtests), "independent_bigint_vs_C_records": 408,
               "C_nonzero_records": nonzero, "noncanonical_alias_checks": 76,
               "source_product_limb_ladder_rows": ladder_rows,
               "limitations": "Reviewed interval model and finite oracle probes; no native build, Wasm execution, machine-code constant-time proof, formal verification or security audit."}
    encoded = json.dumps(receipt, indent=2) + "\n"
    if args.out:
        args.out.write_text(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    main()
