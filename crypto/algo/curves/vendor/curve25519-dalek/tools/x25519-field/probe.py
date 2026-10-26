#!/usr/bin/env python3
"""Source-pinned integer/polynomial proof probe; not a formal Wasm CT proof.

Checks the actual new Rust expressions against a direct 100-term convolution,
proves nonnegative reconstruction subtractions and all u32/u64 input bounds,
and compares random field values with independent Python bigint modulo p.
"""
import argparse
import ast
import hashlib
import json
import random
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FIELD = ROOT / 'src/montgomery/simd128/field.rs'
BITS = [26, 25] * 5
R = [(1 << b) - 1 + 65536 for b in BITS]
INPUT = [2*r for r in R]
P = (1 << 255) - 19
OFFSETS = [sum(BITS[:i]) for i in range(10)]
MAX = {}
UNCHANGED_BODY_SHA256 = {'carry': '69a9c4caefd718bd3199ed8e817808760949278379093c6b5591de0d783ff01f', 'add_into': 'f045d21e7e318d33dd1a00eef0b429185a3c36395937865393fd42650d5171d6'}
REDUCER_REST_SHA256 = {'reduce_into': 'e0b0e2a0664d9ab719fa62ab285cc6aac4eba48ae305068d27eddef637d4ee53', 'sub_into': 'a79797c7bdfd47697403e61fa892c70147b47ff86e34514d475c573de7635f82'}
SCHEDULE = list(range(9))+[0]


def body(text, name):
    begin = text.index('{', text.index('fn '+name+'(')) + 1
    end, depth = begin, 1
    while depth:
        depth += (text[end] == '{') - (text[end] == '}')
        end += 1
    return text[begin:end-1]


def pure(text):
    return re.sub(r'\s+', '', re.sub(r'//[^\n]*', '', text))


def upper(terms):
    return sum(c * __import__('math').prod(INPUT[i % 10] for i in m)
               for m, c in terms.items())


class S:
    def __init__(self, terms, width):
        self.terms = {m: c for m, c in terms.items() if c}
        assert all(c > 0 for c in self.terms.values()), 'negative intermediate polynomial'
        self.width = width
        self.maximum = upper(self.terms)
        assert self.maximum < 1 << width, (width, self.maximum)


def remember(label, n):
    MAX[label] = max(MAX.get(label, 0), n)


def combine(a, b, sign, width):
    if not isinstance(a, S):
        out = a + sign*b
        assert 0 <= out < 1 << width
        return out
    terms = dict(a.terms)
    for m, c in b.terms.items():
        terms[m] = terms.get(m, 0) + sign*c
    out = S(terms, width)
    remember(('add' if sign > 0 else 'sub')+str(width), out.maximum)
    return out


def add(a, b): return combine(a, b, 1, 32)
def wadd(a, b): return combine(a, b, 1, 64)
def wsub(a, b): return combine(a, b, -1, 64)


def times(a, n, width):
    if not isinstance(a, S):
        out = a*n
        assert 0 <= out < 1 << width
        return out
    out = S({m: c*n for m, c in a.terms.items()}, width)
    remember('scale'+str(width), out.maximum)
    return out


def scale(a, n): return times(a, n, 32)
def wscale(a, n): return times(a, n, 64)


def product(a, b):
    if not isinstance(a, S):
        assert 0 <= a < 1 << 32 and 0 <= b < 1 << 32
        return a*b
    assert a.width == b.width == 32
    terms = {}
    for ma, ca in a.terms.items():
        for mb, cb in b.terms.items():
            m = tuple(sorted(ma+mb))
            terms[m] = terms.get(m, 0) + ca*cb
    out = S(terms, 64)
    remember('product64', out.maximum)
    return out


def operation(text, name):
    source = re.sub(r'//[^\n]*', '', body(text, name))
    statements = ['def op(x,y):']
    products = set()
    for name, expr in re.findall(r'let (\w+) = (.*?);', source, re.S):
        if name in ('x','y'):
            continue
        tree = ast.parse(expr.strip(), mode='eval')
        allowed = (ast.Expression,ast.Call,ast.Name,ast.Load,ast.Constant,ast.Subscript,ast.List)
        assert all(isinstance(n,allowed) for n in ast.walk(tree))
        for node in ast.walk(tree):
            if isinstance(node,ast.Call) and isinstance(node.func,ast.Name) and node.func.id == 'product':
                products.add(ast.dump(node))
        statements.append('    '+name+' = '+' '.join(expr.split()))
    assert 'reduce_into(out,[z0,z1,z2,z3,z4,z5,z6,z7,z8,z9])' in pure(source)
    statements.append('    return ['+','.join('z'+str(i) for i in range(10))+']')
    env = {'__builtins__':{},'add':add,'wadd':wadd,'wsub':wsub,
           'scale':scale,'wscale':wscale,'product':product}
    exec('\n'.join(statements),env)
    return env['op'], len(products)


def oracle_coefficients(square):
    z = [{} for _ in range(10)]
    for i in range(10):
        for j in range(10):
            k = (i+j)%10
            c = (2 if i%2 and j%2 else 1) * (19 if i+j >= 10 else 1)
            m = tuple(sorted((i, j if square else j+10)))
            z[k][m] = z[k].get(m,0) + c
    return z


def reduce(z):
    z = list(z)
    for i in SCHEDULE[:-1]:
        z[i+1] += z[i] >> BITS[i]
        z[i] &= (1 << BITS[i])-1
    z[0] += 19*(z[9] >> 25); z[9] &= (1 << 25)-1
    z[1] += z[0] >> 26; z[0] &= (1 << 26)-1
    assert all(v <= r for v,r in zip(z,R)), (z,R)
    return z


def reduce_bounds(z, width=64):
    z=list(z)
    for i in SCHEDULE[:-1]:
        z[i+1] += z[i] >> BITS[i]
        assert z[i+1] < 1 << width
        z[i] = min(z[i],(1 << BITS[i])-1)
    z[0] += 19*(z[9] >> 25)
    assert z[0] < 1 << width
    z[9] = min(z[9],(1 << 25)-1)
    z[1] += z[0] >> 26; z[0]=min(z[0],(1 << 26)-1)
    assert all(v <= r for v,r in zip(z,R)), (z,R)
    return z


def integer(x): return sum(v << b for v,b in zip(x,OFFSETS))


def main():
    ap = argparse.ArgumentParser(); ap.add_argument('--out',type=Path); args=ap.parse_args()
    text = FIELD.read_text()
    for name,expected_hash in REDUCER_REST_SHA256.items():
        normalized=pure(body(text,name))
        schedule=[int(i) for i in re.findall(r'carry(?:_narrow)?\(&mutz,(\d+)\);',normalized)]
        assert schedule == SCHEDULE, (name,schedule)
        rest=re.sub(r'carry(?:_narrow)?\(&mutz,\d+\);','',normalized)
        assert hashlib.sha256(rest.encode()).hexdigest() == expected_hash, name
    # Every ordinary carry preserves the integer; top-fold differs by q*p.
    assert all((1 << OFFSETS[i])*(1 << BITS[i]) == (1 << OFFSETS[i+1]) for i in range(9))
    assert (1 << 255)-19 == P
    for name, expected_hash in UNCHANGED_BODY_SHA256.items():
        assert hashlib.sha256(pure(body(text,name)).encode()).hexdigest() == expected_hash, name
    report = {'source_sha256':hashlib.sha256(FIELD.read_bytes()).hexdigest(),
              'input_inclusive_bounds':INPUT,'output_inclusive_bounds':R,'operations':{}, 'unchanged_body_sha256':UNCHANGED_BODY_SHA256, 'reducer_noncarry_sha256':REDUCER_REST_SHA256, 'carry_schedule':SCHEDULE}
    rng = random.Random(0x9325519)
    all_maxima = {}
    for name,square in [('mul_into',False),('square_into',True)]:
        MAX.clear()
        op,count = operation(text,name)
        sx=[S({(i,):1},32) for i in range(10)]
        sy=sx if square else [S({(i+10,):1},32) for i in range(10)]
        coefficients=op(sx,sy)
        expected=oracle_coefficients(square)
        assert all(v.terms == expected[i] for i,v in enumerate(coefficients)), name
        # Independent nonnegative-limb interval propagation through old carry.
        maxima=[v.maximum for v in coefficients]
        output=reduce(maxima)
        cases=[([0]*10,[0]*10),(INPUT,INPUT),([r-1 for r in INPUT],[1]*10)]
        cases += [([rng.randrange(r+1) for r in INPUT],
                   [rng.randrange(r+1) for r in INPUT]) for _ in range(4096)]
        for x,y in cases:
            if square: y=x
            z=op(x,y)
            answer=reduce(z)
            assert integer(answer)%P == integer(x)*integer(y)%P
        report['operations'][name]={'distinct_source_products':count,
            'raw_coefficient_identity':True,'all_intermediates_nonnegative':True,
            'raw_coefficient_maxima':maxima,'checked_cases':len(cases),
            'maximum_carry_output_probe':output, 'carry_output_inclusive_bounds':reduce_bounds(maxima), 'maximum_intermediates':dict(MAX)}
        for key,value in MAX.items(): all_maxima[key] = max(all_maxima.get(key,0),value)
    report['maximum_intermediates']=all_maxima
    sub_hi=[16*((1 << b)-(19 if i==0 else 1))+((1 << b)*7//2-1) for i,b in enumerate(BITS)]
    sub_lo=[16*((1 << b)-(19 if i==0 else 1))-((1 << b)*7//2-1) for i,b in enumerate(BITS)]
    assert all(v >= 0 for v in sub_lo) and max(sub_hi) < 1 << 31
    report['subtraction_full_3_5_radix']={'minimum_inputs_after_bias':sub_lo,'maximum_inputs_after_bias':sub_hi,
        'output_upper_bounds':reduce_bounds(sub_hi,32)}
    assert report['operations']['mul_into']['distinct_source_products']==75
    if args.out:
        args.out.write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps(report,indent=2))

if __name__=='__main__': main()
