#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Exact-source integer checks for the bounded-u32 reduction candidate.

This evaluates the two fixed Rust arithmetic schedules, including every checked
native-model narrowing, against Python's independent integer residue. It is
neither compilation nor Wasm execution and makes no performance claim.
"""
import ast
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import random
import re
import subprocess


ROOT = Path(__file__).resolve().parents[5]
FIELD = ROOT / 'crypto/algo/secp256k1/vendor/k256/src/arithmetic/prepared/simd4/field.rs'
SOURCE = FIELD.read_text()
P = 2**256 - 2**32 - 977
M = 2**26 - 1


@dataclass(frozen=True)
class Value:
    number: int
    kind: str

    def __post_init__(self):
        bits = int(self.kind[1:])
        low = 0 if self.kind[0] == 'u' else -2**(bits - 1)
        high = 2**bits if self.kind[0] == 'u' else 2**(bits - 1)
        assert low <= self.number < high, (self.kind, self.number)


def evaluate(node, env):
    if isinstance(node, ast.Constant):
        return node.value
    if isinstance(node, ast.Name):
        return env[node.id]
    if isinstance(node, ast.BinOp):
        left, right = evaluate(node.left, env), evaluate(node.right, env)
        if isinstance(left, int) and isinstance(right, int):
            return {
                ast.Add: lambda: left + right,
                ast.Mult: lambda: left * right,
                ast.BitAnd: lambda: left & right,
                ast.RShift: lambda: left >> right,
                ast.LShift: lambda: left << right,
            }[type(node.op)]()
        assert isinstance(left, Value)
        if isinstance(node.op, ast.Add):
            assert isinstance(right, Value) and left.kind == right.kind
            return Value(left.number + right.number, left.kind)
        if isinstance(node.op, ast.Mult):
            if isinstance(right, int):
                assert left.kind == 'u64'
                return Value(left.number * right, left.kind)
            assert left.kind == right.kind and left.kind in {'u32', 'i32'}
            return Value(left.number * right.number, left.kind[0] + '64')
        assert isinstance(right, int)
        if isinstance(node.op, ast.BitAnd):
            return Value(left.number & right, left.kind)
        if isinstance(node.op, ast.RShift):
            return Value(left.number >> right, left.kind)
        raise AssertionError(ast.dump(node))
    if isinstance(node, ast.Call):
        if isinstance(node.func, ast.Name):
            assert node.func.id == 'word_splat' and len(node.args) == 1
            return Value(evaluate(node.args[0], env), 'u32')
        assert isinstance(node.func, ast.Attribute)
        left = evaluate(node.func.value, env)
        assert isinstance(left, Value)
        if node.func.attr == 'narrow':
            assert not node.args and left.kind == 'u64'
            return Value(left.number, 'u32')
        assert len(node.args) == 1
        right = evaluate(node.args[0], env)
        if node.func.attr == 'mul_small':
            assert left.kind == 'u32' and isinstance(right, int)
            return Value(left.number * right, 'u32')
        assert isinstance(right, Value)
        if node.func.attr == 'signed_difference':
            assert left.kind == right.kind == 'u32'
            assert max(left.number, right.number) < 2**31
            return Value(left.number - right.number, 'i32')
        if node.func.attr == 'sub_signed':
            assert (left.kind, right.kind) == ('u64', 'i64')
            return Value(left.number - right.number, 'u64')
    raise AssertionError(ast.dump(node))


def schedule(source, square):
    body = source.split('fn mul_inner<const SQUARE: bool>(&self, rhs: &Self) -> Self {', 1)[1]
    body = body.split('Self([r0, r1, r2, r3, r4, r5, r6, r7, r8, r9])', 1)[0]
    body = re.sub(r'//[^\n]*', '', body)
    body = re.sub(r'if SQUARE\s*\{([^{}]*)\}\s*else\s*\{([^{}]*)\}',
                  lambda m: '(' + m[1 if square else 2] + ')', body)
    assert 'if SQUARE' not in body
    result = []
    for chunk in body.split(';'):
        raw = ' '.join(chunk.split()).strip()
        if not raw or re.fullmatch(r'let mut [cd]: Wide', raw):
            continue
        raw = re.sub(r'^let (?:mut )?', '', raw)
        raw = re.sub(r'(0x[0-9A-Fa-f]+)u64', r'\1', raw)
        if re.fullmatch(r'[ab]\d = (?:self|rhs)\.0\[\d\]', raw):
            continue
        result.append(ast.parse(raw.replace('Word::splat', 'word_splat')).body[0])
    return result


def run(statements, a, b):
    env = {f'{name}{i}': Value(value, 'u32')
           for name, values in [('a', a), ('b', b)]
           for i, value in enumerate(values)}
    for node in statements:
        if isinstance(node, ast.Assign):
            assert len(node.targets) == 1 and isinstance(node.targets[0], ast.Name)
            env[node.targets[0].id] = evaluate(node.value, env)
        else:
            assert isinstance(node, ast.AugAssign) and isinstance(node.target, ast.Name)
            env[node.target.id] = evaluate(ast.BinOp(node.target, node.op, node.value), env)
    result = [env[f'r{i}'].number for i in range(10)]
    assert all(x <= 2 * M for x in result[:9])
    assert result[9] <= 2 * (2**22 - 1)
    return sum(value << (26 * i) for i, value in enumerate(result)) % P


def integer(values):
    return sum(value << (26 * i) for i, value in enumerate(values))


def check():
    # The only semantic edits are nine exact constant-factor replacements.
    path = FIELD.relative_to(ROOT).as_posix()
    base = subprocess.check_output(['git', 'show', 'bcac71ea:' + path], cwd=ROOT, text=True)
    unfold = SOURCE
    for i in range(9):
        before = f'u{i}.narrow().mul_small(16) * Word::splat(977)'
        assert unfold.count(before) == 1
        assert f'let u{i} = d & m;' in unfold
        unfold = unfold.replace(before, f'u{i} * rr0')
    strip = lambda s: re.sub(r'\s+', '', re.sub(r'//[^\n]*', '', s))
    assert strip(unfold) == strip(base)
    assert 'let m = 0x3FFFFFFu64;' in SOURCE
    assert 16 * 977 == 0x3D10
    assert M * 16 < 2**30
    assert M * 16 * 977 < 2**40

    zero = [0] * 10
    full = [2**30 - 1] * 9 + [2**26 - 1]
    edges = [zero, full]
    edges += [[full[i] if i % 2 == parity else 0 for i in range(10)] for parity in [0, 1]]
    edges += [[full[i] if i == j else 0 for i in range(10)] for j in range(10)]
    edges += [[(n >> (26 * i)) & M for i in range(9)] + [n >> 234]
              for n in [P - 1, P, P + 1, 2**256 - 1, 15 * P]]
    rng = random.Random(0x2026102704)
    cases = [(a, b) for a in edges for b in edges]
    cases += [([rng.randrange(v + 1) for v in full],
               [rng.randrange(v + 1) for v in full]) for _ in range(2048)]
    mul, square = schedule(SOURCE, False), schedule(SOURCE, True)
    for a, b in cases:
        assert run(mul, a, b) == integer(a) * integer(b) % P
        assert run(square, a, a) == integer(a)**2 % P
    # Catch an incorrect factor and a removed mask, including checked-u32 overflow.
    bad_factor = schedule(SOURCE.replace(
        'u0.narrow().mul_small(16) * Word::splat(977)',
        'u0.narrow().mul_small(16) * Word::splat(978)', 1), False)
    a, b = cases[-1]
    assert run(bad_factor, a, b) != integer(a) * integer(b) % P
    try:
        run(schedule(SOURCE.replace('let u0 = d & m;', 'let u0 = d;', 1), False), full, full)
    except AssertionError:
        pass
    else:
        raise AssertionError('unmasked prescale fault was not rejected')
    return {
        'result': 'PASS',
        'field_sha256': hashlib.sha256(SOURCE.encode()).hexdigest(),
        'scope': 'Exact Rust schedules in checked integer model; no compilation/Wasm/performance claim',
        'independent_lane_pairs': len(cases),
        'multiplication_residues': len(cases),
        'square_residues': len(cases),
        'input_envelope': 'first nine limbs <2^30, top limb <2^26',
        'masked_u_upper': hex(M),
        'prescaled_word_upper': hex(M * 16),
        'widened_product_upper': hex(M * 16 * 977),
        'factor_and_mask_faults_rejected': True,
        'all_other_semantics_match_base': 'bcac71ea',
    }


if __name__ == '__main__':
    print(json.dumps(check(), indent=2))
