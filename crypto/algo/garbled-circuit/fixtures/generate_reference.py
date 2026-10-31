#!/usr/bin/env python3
"""Generate public half-gates vectors independently of the Rust implementation.

SPDX-License-Identifier: MIT
Original fixture/oracle code, 2026. No paper or upstream implementation copied.
AES is delegated to the independently maintained OpenSSL command line program.
"""

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess


MASK = (1 << 128) - 1
ROOT = Path(__file__).resolve().parent
ZERO = bytes(16)


def xor(*values):
    result = 0
    for value in values:
        assert len(value) == 16
        result ^= int.from_bytes(value, "little")
    return result.to_bytes(16, "little")


def gf_double(value):
    x = int.from_bytes(value, "little")
    return (((x << 1) & MASK) ^ (0x87 if x >> 127 else 0)).to_bytes(16, "little")


class Oracle:
    def __init__(self, openssl):
        self.openssl = openssl

    def aes(self, value, key=ZERO):
        assert len(value) == len(key) == 16
        result = subprocess.run(
            [self.openssl, "enc", "-aes-128-ecb", "-K", key.hex(), "-nopad", "-nosalt"],
            input=value, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True,
        ).stdout
        assert len(result) == 16
        return result

    def hash_row(self, name, label, tweak):
        assert len(label) == 16 and 0 <= tweak <= MASK
        doubled = gf_double(label)
        tweak_bytes = tweak.to_bytes(16, "little")
        aes_input = xor(doubled, tweak_bytes)
        aes_output = self.aes(aes_input)
        return {
            "name": name, "label_hex": label.hex(), "tweak_decimal": str(tweak),
            "tweak_le_hex": tweak_bytes.hex(), "doubled_hex": doubled.hex(),
            "aes_input_hex": aes_input.hex(), "aes_output_hex": aes_output.hex(),
            "hash_hex": xor(aes_input, aes_output).hex(),
        }

    def h(self, label, tweak):
        return bytes.fromhex(self.hash_row("", label, tweak)["hash_hex"])

    def half_gate(self, name, gate_index, a0, b0, delta):
        assert len(a0) == len(b0) == len(delta) == 16 and delta[0] & 1
        assert 0 <= gate_index < 1 << 64
        # Python integers ensure multiplication happens before narrowing.
        tg_index, te_index = 2 * gate_index, 2 * gate_index + 1
        a1, b1 = xor(a0, delta), xor(b0, delta)
        pa, pb = a0[0] & 1, b0[0] & 1
        hashes = [self.h(a0, tg_index), self.h(a1, tg_index),
                  self.h(b0, te_index), self.h(b1, te_index)]
        ha0, ha1, hb0, hb1 = hashes
        tg = xor(ha0, ha1, delta if pb else ZERO)
        te = xor(hb0, hb1, a0)
        wg0 = xor(ha0, tg if pa else ZERO)
        we0 = xor(hb0, xor(te, a0) if pb else ZERO)
        c0 = xor(wg0, we0)
        c1 = xor(c0, delta)
        evaluations = []
        for a in range(2):
            for b in range(2):
                wa, wb = (a0, a1)[a], (b0, b1)[b]
                sa, sb = wa[0] & 1, wb[0] & 1
                wg = xor(self.h(wa, tg_index), tg if sa else ZERO)
                we = xor(self.h(wb, te_index), xor(te, wa) if sb else ZERO)
                evaluated = xor(wg, we)
                assert evaluated == (c1 if a & b else c0)
                evaluations.append({
                    "a": a, "b": b, "a_label_hex": wa.hex(), "b_label_hex": wb.hex(),
                    "a_select": sa, "b_select": sb, "output_label_hex": evaluated.hex(),
                    "decoded_and": (evaluated[0] ^ c0[0]) & 1,
                })
        table = tg + te
        assert len(table) == 32
        return {
            "name": name, "gate_index_decimal": str(gate_index),
            "generator_tweak_decimal": str(tg_index), "evaluator_tweak_decimal": str(te_index),
            "generator_tweak_le_hex": tg_index.to_bytes(16, "little").hex(),
            "evaluator_tweak_le_hex": te_index.to_bytes(16, "little").hex(),
            "a0_hex": a0.hex(), "a1_hex": a1.hex(), "b0_hex": b0.hex(), "b1_hex": b1.hex(),
            "delta_hex": delta.hex(), "a0_select": pa, "b0_select": pb,
            "ha0_hex": ha0.hex(), "ha1_hex": ha1.hex(), "hb0_hex": hb0.hex(), "hb1_hex": hb1.hex(),
            "tg_hex": tg.hex(), "te_hex": te.hex(), "table_tg_te_hex": table.hex(),
            "table_bytes": len(table), "c0_hex": c0.hex(), "c1_hex": c1.hex(),
            "output_decode_bit": c0[0] & 1, "garbler_hashes": 4, "evaluator_hashes": 2,
            "evaluations": evaluations,
        }


def generate(oracle):
    # Standard AES checks validate the independent backend before deriving vectors.
    assert oracle.aes(ZERO).hex() == "66e94bd4ef8a2c3b884cfa59ca342b2e"
    assert oracle.aes(bytes.fromhex("00112233445566778899aabbccddeeff"),
                      bytes.fromhex("000102030405060708090a0b0c0d0e0f")).hex() == \
        "69c4e0d86a7b0430d8cdb78070b4c55a"
    high = (1 << 127).to_bytes(16, "little")
    pattern = bytes.fromhex("00112233445566778899aabbccddeeff")
    hash_inputs = [
        ("zero", ZERO, 0),
        ("least-significant-one", bytes.fromhex("01" + "00" * 15), 0),
        ("high-bit-reduction", high, 0),
        ("high-bit-reduction-tweak-one", high, 1),
        ("all-ones", bytes([255]) * 16, 0),
        ("byte-boundary-tweak", pattern, 256),
        ("u64-max-tweak", pattern, (1 << 64) - 1),
        ("u64-carry-tweak", pattern, 1 << 64),
        ("max-g-generator-tweak", pattern, 2 * ((1 << 64) - 1)),
        ("max-g-evaluator-tweak", pattern, 2 * ((1 << 64) - 1) + 1),
        ("high-bit-tweak", pattern, 1 << 127),
        ("max-u128-tweak", pattern, MASK),
    ]
    hash_rows = [oracle.hash_row(*row) for row in hash_inputs]
    delta = bytes.fromhex("efcdab89674523011032547698badcfe")
    gate_inputs = [
        ("select-00", 0, "00112233445566778899aabbccddeeff", "102132435465768798a9bacbdcedfe0f"),
        ("select-01", 1, "00112233445566778899aabbccddeeff", "112132435465768798a9bacbdcedfe0f"),
        ("select-10", 2, "01112233445566778899aabbccddeeff", "102132435465768798a9bacbdcedfe0f"),
        ("select-11", 3, "01112233445566778899aabbccddeeff", "112132435465768798a9bacbdcedfe0f"),
        ("last-low-u64-tweak-pair", (1 << 63) - 1, "fe" * 16, "fd" * 16),
        ("first-high-u64-tweak-pair", 1 << 63, "ff" * 16, "fe" * 16),
        ("penultimate-gate-index", (1 << 64) - 2, "00" * 15 + "80", "01" + "00" * 15),
        ("max-gate-index", (1 << 64) - 1, "01" + "00" * 14 + "80", "02" + "00" * 14 + "80"),
    ]
    gate_rows = [oracle.half_gate(n, g, bytes.fromhex(a), bytes.fromhex(b), delta)
                 for n, g, a, b in gate_inputs]
    document = {
        "format": "garbled-circuit-independent-vectors-v1",
        "license": "MIT (original generator and generated fixtures)",
        "origin": "Independent Python integer equations plus OpenSSL AES-128-ECB; no Rust implementation output",
        "sources": [
            {"id": "R1", "title": "Two Halves Make a Whole", "section": "Figure 2 and Definition 2",
             "url": "https://www.cs.virginia.edu/evans/pubs/ec2015/halfgates.pdf",
             "download_sha256": "789ecaf8651b6dc8341d6033f951d76c0e6f4b04427cdde26cf91ecfb0af3083"},
            {"id": "R6", "title": "Better Concrete Security for Half-Gates Garbling (in the Multi-Instance Setting)",
             "url": "https://eprint.iacr.org/2019/1168", "role": "Security-limit reference; not a hash replacement"},
        ],
        "conventions": {
            "labels": "16 bytes; bit zero is the least significant bit of byte zero",
            "integer_encoding": "unsigned 128-bit little-endian",
            "double": "GF(2^128), polynomial x^128+x^7+x^2+x+1, left shift, reduce with 0x87 in byte zero",
            "hash": "X=gf_double(L) XOR LE128(t); H(L,t)=AES128(key=0^128,X) XOR X",
            "gate_tweaks": "tG=2*g and tE=2*g+1 computed in unsigned 128-bit arithmetic",
            "half_gate_table": "TG || TE, exactly 32 bytes",
            "delta": "public deterministic fixture input only; production delta must be secret and fresh with bit zero set",
        },
        "hash_vectors": hash_rows, "half_gate_vectors": gate_rows,
    }
    hash_fields = ["name", "label_hex", "tweak_decimal", "tweak_le_hex", "doubled_hex",
                   "aes_input_hex", "aes_output_hex", "hash_hex"]
    gate_fields = ["name", "gate_index_decimal", "a0_hex", "b0_hex", "delta_hex", "tg_hex", "te_hex", "c0_hex", "c1_hex"]
    def tsv(fields, rows):
        return "\t".join(fields) + "\n" + "".join("\t".join(str(row[f]) for f in fields) + "\n" for row in rows)
    return {
        "reference-vectors.json": json.dumps(document, indent=2) + "\n",
        "hash-vectors.tsv": tsv(hash_fields, hash_rows),
        "half-gate-vectors.tsv": tsv(gate_fields, gate_rows),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--openssl", default=shutil.which("openssl"), help="OpenSSL command path")
    parser.add_argument("--check", action="store_true", help="Check retained bytes without rewriting")
    args = parser.parse_args()
    if not args.openssl:
        parser.error("openssl is not on PATH; pass --openssl /absolute/path/to/openssl")
    oracle = Oracle(args.openssl)
    for name, contents in generate(oracle).items():
        data = contents.encode()
        path = ROOT / name
        if args.check:
            if path.read_bytes() != data:
                raise SystemExit(f"fixture differs: {path}")
        else:
            path.write_bytes(data)
        print(f"{name}: {len(data)} bytes sha256={hashlib.sha256(data).hexdigest()}")


if __name__ == "__main__":
    main()
