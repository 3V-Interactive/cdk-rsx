#!/usr/bin/env python3
"""Independent XOR/AND Boolean derivation, with no compiler/runtime imports.

This checks every pair of packed 4-bit (x,y) positions, with ordinary Python
integer subtraction/abs as the reference. It also records exact live circuit
counts for one compact construction, not a claim of global optimality.
"""
import hashlib
import json
from pathlib import Path


class Circuit:
    def __init__(self, specialized=False):
        self.nodes = []
        self.interned = {}
        self.specialized = specialized

    def gate(self, op, a, b):
        key = (op, min(a, b), max(a, b))
        if key not in self.interned:
            self.interned[key] = (17 + len(self.nodes)) << 1
            self.nodes.append(key)
        return self.interned[key]

    def xor(self, a, b):
        invert = (a ^ b) & 1
        a, b = a & ~1, b & ~1
        if a == b:
            result = 0
        elif a == 0:
            result = b
        elif b == 0:
            result = a
        else:
            result = self.gate("XOR", a, b)
        return result ^ invert

    def and_(self, a, b):
        if a == 0 or b == 0 or a == (b ^ 1):
            return 0
        if a == 1 or a == b:
            return b
        if b == 1:
            return a
        return self.gate("AND", a, b)

    def or_(self, a, b):
        return self.and_(a ^ 1, b ^ 1) ^ 1

    def any_(self, bits):
        if not bits:
            return 0
        if len(bits) == 1:
            return bits[0]
        middle = len(bits) // 2
        return self.or_(self.any_(bits[:middle]), self.any_(bits[middle:]))

    def majority(self, a, b, carry):
        # Algebraic identity; true for every triple, uses one nonlinear gate.
        return self.xor(a, self.and_(self.xor(a, b), self.xor(a, carry)))

    def difference5(self, a4, b4):
        # Compute zero_extend(a4) + ~zero_extend(b4) + 1, modulo 32.
        # Exact signed range is [-15,15], so the 5-bit result is unambiguous.
        a, b = a4 + [0], [bit ^ 1 for bit in b4] + [1]
        carry, result = 1, []
        for i in range(5):
            result.append(self.xor(self.xor(a[i], b[i]), carry))
            if i < 4:
                # Constant first-bit carry simplified directly, rather than
                # relying on a symbolic majority simplifier.
                carry = self.or_(a[i], b[i]) if i == 0 else self.majority(a[i], b[i], carry)
        return result

    def within_power_of_two(self, a4, b4, k):
        d = self.difference5(a4, b4)
        sign = d[4]
        low_nonzero = 0
        low_bits = d[:k]
        if self.specialized and k == 2:
            # The low residue is zero iff the original low-two-bit inputs are
            # equal. Avoid constructing the otherwise dead d[1] sum wire.
            low_bits = [self.xor(a, b) for a, b in zip(a4[:k], b4[:k])]
        for bit in low_bits:
            low_nonzero = self.or_(low_nonzero, bit)
        # |d| <= 2**k iff bits k+1..3 equal sign, and either bit k
        # equals sign or sign=0 and all lower bits are zero.
        if self.specialized and k == 0:
            # ((d0 XOR s) AND s) = ((!d0) AND s).
            outside = self.and_(d[0] ^ 1, sign)
        else:
            different = self.xor(d[k], sign)
            outside = self.and_(different, self.or_(sign, low_nonzero))
        if self.specialized:
            violations = [outside] + [self.xor(bit, sign) for bit in d[k + 1 : 4]]
            return self.any_(violations) ^ 1
        bound = outside ^ 1
        for bit in d[k + 1 : 4]:
            bound = self.and_(bound, self.xor(bit, sign) ^ 1)
        return bound

    def proximity(self, radius):
        k = radius.bit_length() - 1
        assert radius == 1 << k and radius in (1, 2, 4)
        alice = [(1 + i) << 1 for i in range(8)]
        bob = [(9 + i) << 1 for i in range(8)]
        x = self.within_power_of_two(alice[:4], bob[:4], k)
        y = self.within_power_of_two(alice[4:], bob[4:], k)
        return self.and_(x, y)

    def inspect(self, output):
        live, pending = set(), [output >> 1]
        while pending:
            wire = pending.pop()
            if wire in live:
                continue
            live.add(wire)
            if wire >= 17:
                _, a, b = self.nodes[wire - 17]
                pending += [a >> 1, b >> 1]
        depth = [0] * (17 + len(self.nodes))
        counts = {"AND": 0, "XOR": 0}
        for index, (op, a, b) in enumerate(self.nodes):
            depth[17 + index] = max(depth[a >> 1], depth[b >> 1]) + (op == "AND")
            if 17 + index in live:
                counts[op] += 1
        return {
            "and_count": counts["AND"],
            "xor_count": counts["XOR"],
            "and_depth": depth[output >> 1],
            "live_alice_bits": sum(1 + i in live for i in range(8)),
            "live_bob_bits": sum(9 + i in live for i in range(8)),
            "needs_constant": 0 in live,
            "live_wire_count": len(live),
        }

    def evaluate_all(self, output):
        n = 65536
        all_ones = (1 << n) - 1
        # Assignment index = Alice byte * 256 + Bob byte.
        inputs = [0]
        for owner_shift in (8, 0):
            for bit in range(8):
                value = 0
                for assignment in range(n):
                    value |= ((assignment >> (owner_shift + bit)) & 1) << assignment
                inputs.append(value)
        wires = inputs
        for op, a, b in self.nodes:
            av = wires[a >> 1] ^ (all_ones if a & 1 else 0)
            bv = wires[b >> 1] ^ (all_ones if b & 1 else 0)
            wires.append(av ^ bv if op == "XOR" else av & bv)
        return wires[output >> 1] ^ (all_ones if output & 1 else 0)


def main():
    reports = []
    for specialized, radius in [(s, r) for s in (False, True) for r in (1, 2, 4)]:
        circuit = Circuit(specialized=specialized)
        output = circuit.proximity(radius)
        actual = circuit.evaluate_all(output)
        expected = 0
        for alice in range(256):
            ax, ay = alice & 15, alice >> 4
            for bob in range(256):
                bx, by = bob & 15, bob >> 4
                expected |= int(abs(ax - bx) <= radius and abs(ay - by) <= radius) << (alice * 256 + bob)
        assert actual == expected, (radius, (actual ^ expected).bit_count())
        report = {"construction": "specialized" if specialized else "uniform", "radius": radius, **circuit.inspect(output)}
        report.update({
            "tested_position_pairs": 65536,
            "mismatches": (actual ^ expected).bit_count(),
            "positive_pairs": expected.bit_count(),
            "truth_table_sha256_lsb_first": hashlib.sha256(actual.to_bytes(8192, "little")).hexdigest(),
            "request_payload_bytes": 128 + 32 * report["and_count"] + 16 * report["needs_constant"],
            "reply_payload_bytes": 16,
            "framing_bytes_both_directions": 168,
        })
        report["request_reply_framed_bytes"] = report["request_payload_bytes"] + 16 + 168
        reports.append(report)
    result = {
        "scope": "Independent Python Boolean construction, not measured Rust/IC output; no OT cost",
        "predicate": "abs(ax-bx)<=R AND abs(ay-by)<=R, ax,ay,bx,by integers 0..15; no wrapping",
        "radii": reports,
    }
    destination = Path(__file__).with_name("independent_boolean.json")
    destination.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
