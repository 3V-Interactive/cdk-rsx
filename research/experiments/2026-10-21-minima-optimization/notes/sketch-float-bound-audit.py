#!/usr/bin/env python3
"""Expanded independent double/Decimal audit, outside candidate source."""
import hashlib
import json
import math
from decimal import Decimal, localcontext
from pathlib import Path

OUT = Path(__file__).resolve().parent
WORK = OUT.parent.parent / "worktrees" / "sketches"
LANES = 1 << 52
MAX_LANE = LANES - 1
MASK = (1 << 64) - 1
rng = 0x1C57_6E4B_1A69_D882


def random64():
    global rng
    rng = (rng * 6364136223846793005 + 1442695040888963407) & MASK
    return rng


def set_rank(uniform, log_base):
    exponential = -math.log1p(-uniform) / 20.0
    return min(65535, max(0, math.floor(1.0 - math.log(exponential) / log_base)))


def q_rank(uniform, log_weight):
    rank = -((math.log2(-math.log(uniform))) - log_weight)
    return min(127, max(-127, math.floor(rank))) + 127


def lanes_around(center):
    return [0, 1, MAX_LANE // 2, MAX_LANE, *(center + d for d in [-2, -1, 0, 1, 2])]


counts = {"set_candidates": 0, "set_skips": 0, "q_candidates": 0, "q_skips": 0}
worst = {"set_skipped_rank_minus_old": -65535, "q_skipped_rank_minus_old": -254}
decimal_cases = []
for base_milli in range(1001, 2001):
    base = base_milli / 1000.0
    log_base = math.log(base)
    for old in range(0, 65536, 97):
        cutoff = 20.0 * math.exp(-max(0, old - 1) * log_base)
        center = int(cutoff * LANES)
        for lane in lanes_around(center) + [random64() >> 12]:
            if not 0 <= lane <= MAX_LANE:
                continue
            uniform = (lane + 0.5) / LANES
            counts["set_candidates"] += 1
            if uniform > cutoff:
                counts["set_skips"] += 1
                difference = set_rank(uniform, log_base) - old
                worst["set_skipped_rank_minus_old"] = max(worst["set_skipped_rank_minus_old"], difference)
                assert difference <= 0, (base_milli, old, lane, cutoff, difference)
                if base_milli in [1001, 1100, 2000] and old % 9700 == 0:
                    decimal_cases.append(("set", base, old, uniform))

weights = [
    math.ulp(0.0), math.nextafter(math.ulp(0.0), math.inf),
    float.fromhex("0x1p-1022"), 2.0 ** -130, 2.0 ** -127,
    0.001, 0.75, 1.0, math.nextafter(1.0, math.inf), 8.0,
    2.0 ** 127, 2.0 ** 130, float.fromhex("0x1.fffffffffffffp1023"),
]
for _ in range(4096):
    bits = (random64() & ((1 << 63) - 1))
    if bits >> 52 == 2047 or bits == 0:
        continue
    import struct
    weights.append(struct.unpack("d", struct.pack("Q", bits))[0])

for weight in weights:
    log_weight = math.log2(weight)
    for old in range(254):
        try:
            bound = math.ldexp(weight, 127 - old)
        except OverflowError:
            bound = math.inf
        # Both the conservative skip boundary and the mathematical update
        # boundary receive adjacent midpoint lanes.
        centers = [int(max(0.0, 1.0 - bound) * LANES)]
        centers.append(int(math.exp(-bound / 2.0) * LANES))
        for lane in lanes_around(centers[0]) + lanes_around(centers[1]) + [random64() >> 12]:
            if not 0 <= lane <= MAX_LANE:
                continue
            uniform = (lane + 0.5) / LANES
            counts["q_candidates"] += 1
            if 1.0 - uniform > bound:
                counts["q_skips"] += 1
                difference = q_rank(uniform, log_weight) - old
                worst["q_skipped_rank_minus_old"] = max(worst["q_skipped_rank_minus_old"], difference)
                assert difference <= 0, (weight.hex(), old, lane, bound, difference)
                if len(decimal_cases) < 800 and old % 25 == 0:
                    decimal_cases.append(("q", weight, old, uniform))

with localcontext() as context:
    context.prec = 90
    log2 = Decimal(2).ln()
    for kind, parameter, old, uniform in decimal_cases:
        u = Decimal.from_float(uniform)
        parameter = Decimal.from_float(parameter)
        if kind == "set":
            rank = Decimal(1) - ((-(Decimal(1) - u).ln() / Decimal(20)).ln() / parameter.ln())
            rank = min(65535, max(0, math.floor(rank)))
        else:
            rank = min(127, max(-127, math.floor((parameter / -u.ln()).ln() / log2))) + 127
        assert rank <= old, (kind, parameter, old, uniform, rank)

sources = ["hash.rs", "set_sketch.rs", "qsketch.rs", "exaloglog.rs"]
result = {
    "candidate": "5277bb72 atop 307d9a31",
    "method": "Independent Python double arithmetic and selected 90-digit Decimal checks; no candidate edits or IC claims",
    "counts": counts,
    "worst_skipped_differences": worst,
    "decimal_checks": len(decimal_cases),
    "source_sha256": {
        name: hashlib.sha256((WORK / "ver1/crates/cdk-rsx-collections-minima/src" / name).read_bytes()).hexdigest()
        for name in sources
    },
}
(OUT / "float-bound-audit.json").write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps(result, indent=2))
