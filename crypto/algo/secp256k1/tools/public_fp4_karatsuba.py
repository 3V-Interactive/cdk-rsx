# SPDX-License-Identifier: Apache-2.0
"""Prove exact signed Karatsuba coefficients before unsigned carry analysis.

No source text is executed. A small AST evaluator tracks exact integer
polynomials alongside interval and signedness bounds for every new temporary.
It expands the 19 admitted coefficients to the original schoolbook form, leaving
all carry/reduction statements intact for the existing independent bound pass.

For each adjacent limb pair, D=(a_even-a_odd)*(b_even-b_odd).
Let E_k=sum(a_2i*b_2j), O_k=sum(a_(2i+1)*b_(2j+1)), and
D_k=sum((a_2i-a_(2i+1))*(b_2j-b_(2j+1))) over i+j=k. Then
C_(2k)=E_k+O_(k-1), and C_(2k+1)=E_k+O_k-D_k. Each signed
diagonal has at most five products below 2^60; the whole signed sum fits i64.
Expanding each cross expression proves nonnegativity before conversion to u64.
The native model checks that subtraction in i128; existing Wasm uses only
two's-complement i64x2.sub, which yields the same unique u64 result.

IC direct-lowering arithmetic model, excluding locals/copies/compiler effects:
100 ordinary products become 50 unsigned plus 25 signed; each costs two extmul
instructions. The old 81 paired-wide coefficient adds cost 162. The new 48
diagonal adds, 9 cross adds, 9 subtractions and 8 even adds cost 148, plus 10
i32x4 differences. Thus the algebraic operator model saves 54 priced units.
Square uses 55 explicit symmetric products and shares the carry schedule. Its
cross-term factor two is applied to nine cached u32 operands, all below 2^31
under the unchanged magnitude-eight input envelope. The proof uses rhs=self,
verified at the fixed square wrapper, to check these exact coefficients.
Multiplication
and square select their mode only through fixed const-generic wrappers. These
are model counts, not emitted-operator or whole-call speed claims.

Pricing authority is the read-only pinned IC 16.1 source instruction_to_cost:
rs/embedders/src/wasm_utils/instrumentation.rs, SHA256
da5f8f0637fe34d611755b5d89d6497458846aa15f8f9f148fa28318592c02da.
The captured compiled catalog SHA256 is
bc0db6fdf63d0a2e237f57f7505f845d83e23f203eaaffbcb498be3142b34229.
Signed and unsigned widening low/high mul cost 1 each; i64x2.add/sub cost 1,
i32x4.sub cost 1; full i64x2.mul costs 4 and was not added by this source.
"""
import ast
from dataclasses import dataclass
import hashlib
import re


def add_poly(a, b, sign=1):
    p = dict(a)
    for term, value in b.items():
        p[term] = p.get(term, 0) + sign * value
        if not p[term]:
            del p[term]
    return p


def mul_poly(a, b):
    p = {}
    for left, x in a.items():
        for right, y in b.items():
            term = tuple(sorted(left + right))
            p[term] = p.get(term, 0) + x * y
    return {term: c for term, c in p.items() if c}


@dataclass
class Value:
    low: int
    high: int
    kind: str
    polynomial: dict


def expand(source, square=False):
    prefix = 'fn mul_inner<const SQUARE: bool>(&self, rhs: &Self) -> Self {'
    suffix = 'Self([r0, r1, r2, r3, r4, r5, r6, r7, r8, r9])'
    before, rest = source.split(prefix, 1)
    body, after = rest.split(suffix, 1)
    body = re.sub(r'//[^\n]*', '', body)
    # These are const-generic selections, not runtime branches. Verify both
    # fixed wrappers and the exact number of coefficient choices before
    # evaluating either monomorphization as integer polynomials.
    assert re.search(r'pub fn mul\(&self, b: &Self\) -> Self\s*\{\s*self\.mul_inner::<false>\(b\)\s*\}', source)
    assert re.search(r'pub fn square\(&self\) -> Self\s*\{\s*self\.mul_inner::<true>\(self\)\s*\}', source)
    choice = r'if SQUARE\s*\{([^{}]*)\}\s*else\s*\{([^{}]*)\}'
    assert len(re.findall(choice, body)) == 19
    body = re.sub(choice, lambda match: '('+match[1 if square else 2]+')', body)
    assert 'if SQUARE' not in body
    limits = {f'{s}{i}': (1 << (30 if i < 9 else 26))-1 for s in 'ab' for i in range(10)}
    values = {}
    seen = []
    signed_upper = 0
    unsigned_upper = 0
    cross_upper = 0
    differences = 0
    doubled_upper = 0
    doubled_count = 0

    def checked(v):
        nonlocal signed_upper, unsigned_upper
        bits = int(v.kind[1:])
        if v.kind[0] == 'i':
            assert -(1 << (bits-1)) <= v.low <= v.high < 1 << (bits-1), v
            signed_upper = max(signed_upper, abs(v.low), abs(v.high))
        else:
            assert 0 <= v.low <= v.high < 1 << bits, v
            unsigned_upper = max(unsigned_upper, v.high)
        return v

    def positive_bound(poly):
        assert poly and all(c >= 0 for c in poly.values()), poly
        upper = 0
        for term, coefficient in poly.items():
            product = coefficient
            for variable in term:
                product *= limits[variable]
            upper += product
        return upper

    def evaluate(n):
        nonlocal cross_upper, differences, doubled_upper, doubled_count
        if isinstance(n, ast.Name):
            return values.get(n.id)
        if isinstance(n, ast.BinOp):
            a, b = evaluate(n.left), evaluate(n.right)
            if a is None or b is None:
                return None
            if isinstance(n.op, ast.Add):
                assert a.kind == b.kind
                return checked(Value(a.low+b.low, a.high+b.high, a.kind,
                                     add_poly(a.polynomial, b.polynomial)))
            if isinstance(n.op, ast.Mult):
                assert a.kind == b.kind and a.kind in {'u32', 'i32'}
                products = [x*y for x in [a.low, a.high] for y in [b.low, b.high]]
                return checked(Value(min(products), max(products), a.kind[0]+'64',
                                     mul_poly(a.polynomial, b.polynomial)))
            return None
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute):
            a = evaluate(n.func.value)
            if a is None or len(n.args) != 1:
                return None
            if n.func.attr == 'mul_small':
                assert isinstance(n.args[0], ast.Constant) and n.args[0].value == 2
                assert a.kind == 'u32'
                value = checked(Value(2*a.low, 2*a.high, 'u32',
                                      {term: 2*c for term, c in a.polynomial.items()}))
                assert value.high < 1 << 31
                doubled_upper = max(doubled_upper, value.high)
                doubled_count += 1
                return value
            b = evaluate(n.args[0])
            if b is None:
                return None
            if n.func.attr == 'signed_difference':
                assert a.kind == b.kind == 'u32' and max(a.high, b.high) < 1 << 31
                differences += 1
                return checked(Value(a.low-b.high, a.high-b.low, 'i32',
                                     add_poly(a.polynomial, b.polynomial, -1)))
            if n.func.attr == 'sub_signed':
                assert a.kind == 'u64' and b.kind == 'i64'
                # The subtraction's mathematical upper bound is safe even
                # before using correlations. Exact expansion proves that its
                # result is nonnegative and recovers the tighter old bound.
                upper = a.high-b.low
                assert upper < 1 << 64
                cross_upper = max(cross_upper, upper)
                poly = add_poly(a.polynomial, b.polynomial, -1)
                return checked(Value(0, positive_bound(poly), 'u64', poly))
        return None

    class Coefficient(ast.NodeTransformer):
        def visit(self, n):
            v = evaluate(n)
            if v is not None:
                p = v.polynomial
                assert all(len(term) == 2 and term[0][0] == 'a' and
                           term[1][0] == ('a' if square else 'b') for term in p)
                degrees = {int(x[1:])+int(y[1:]) for x, y in p}
                assert len(degrees) == 1
                degree = degrees.pop()
                ordinary = {(f'a{i}', f'b{degree-i}'): 1 for i in range(10) if 0 <= degree-i < 10}
                expected = {}
                for left, right in ordinary:
                    term = tuple(sorted((left, 'a'+right[1:]))) if square else (left, right)
                    expected[term] = expected.get(term, 0)+1
                assert p == expected, (degree, p, expected)
                seen.append(degree)
                return ast.parse(' + '.join(f'{x} * {y}' for x, y in ordinary), mode='eval').body
            return super().visit(n)

    output = []
    for chunk in body.split(';'):
        raw = ' '.join(chunk.split()).strip()
        if not raw:
            continue
        lane = re.fullmatch(r'let ([ab]\d) = (?:self|rhs)\.0\[\d\]', raw)
        if lane:
            name = lane[1]
            variable = 'a'+name[1:] if square else name
            values[name] = Value(0, limits[name], 'u32', {(variable,): 1})
        definition = re.fullmatch(r'let ((?:ad|bd|e|o|v)\d|a\dx2) = (.*)', raw)
        if definition:
            name, expr = definition.groups()
            value = evaluate(ast.parse(expr, mode='eval').body)
            assert value is not None
            values[name] = value
            continue
        if re.match(r'^[cd] (?:=|\+=)', raw):
            tree = ast.parse(raw)
            tree.body[0].value = Coefficient().visit(tree.body[0].value)
            raw = ast.unparse(tree)
        output.append(raw+';')
    expected = [9, 0] + [n for i in range(8) for n in [10+i, 1+i]] + [18]
    assert seen == expected, seen
    assert differences == 10
    assert doubled_count == 9 and doubled_upper == (1 << 31)-2
    unsigned_products = len(re.findall(r'\ba\d(?:x2)? \* b\d\b', body))
    signed_products = len(re.findall(r'\bad\d \* bd\d\b', body))
    assert unsigned_products == (105 if square else 50) and signed_products == 25
    normalized = before+prefix+'\n'+'\n'.join(output)+'\n'+suffix+after
    receipt = {
        'all19_convolution_coefficients_exact': True,
        'selected_mode': 'square-symmetric-prescaled' if square else 'multiply-karatsuba',
        'convolution_degrees_in_consumption_order': seen,
        'unsigned_limb_products': 55 if square else 50,
        'signed_difference_products': 0 if square else 25,
        'source_limb_products': 55 if square else 75,
        'distinct_symmetric_square_products': 55 if square else None,
        'unused_karatsuba_limb_products': 75 if square else 0,
        'active_prescaled_u32_operands': 9 if square else 0,
        'max_prescaled_u32_operand': hex(doubled_upper),
        'square_rhs_is_self': square,
        'signed_difference_count': differences,
        'max_signed_magnitude_upper': hex(signed_upper),
        'all_signed_sums_fit_i64': signed_upper < 1 << 63,
        'max_unsigned_diagonal_upper': hex(unsigned_upper),
        'max_cross_uncorrelated_upper': hex(cross_upper),
        'all_cross_subtractions_exact_nonnegative_u64': True,
        'expanded_source_sha256': hashlib.sha256(normalized.encode()).hexdigest(),
    }
    return normalized, receipt
