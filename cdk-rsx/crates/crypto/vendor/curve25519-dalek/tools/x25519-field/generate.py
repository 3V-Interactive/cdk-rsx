#!/usr/bin/env python3
"""Generate only the fixed Karatsuba multiplication body (no external code)."""
from pathlib import Path
import argparse

ROOT = Path(__file__).resolve().parents[2]
FIELD = ROOT / 'src/montgomery/simd128/field.rs'

def add(terms):
    if len(terms) == 1:
        return terms[0]
    k = len(terms) // 2
    return f'wadd({add(terms[:k])}, {add(terms[k:])})'

def convolution(k, side):
    terms = []
    for i in range(5):
        for j in range(5):
            if (i + j) % 5 != k:
                continue
            if side == 'a':
                a = f'x[{2*i}]'; b = f'y[{2*j}]'; scaled = f'y{2*j}_19'
            elif side == 'b':
                a = f'x[{2*i+1}]'; b = f'y[{2*j+1}]'; scaled = f'y{2*j+1}_19'
            else:
                a = f's{i}'; b = f't{j}'; scaled = f't{j}_19'
            if i + j >= 5:
                b = scaled
            terms.append(f'product({a}, {b})')
    return add(terms)


def body():
    lines = ['    let x = &a.0;', '    let y = &b.0;']
    for i in range(5):
        lines.append(f'    let s{i} = add(x[{2*i}], x[{2*i+1}]);')
        lines.append(f'    let t{i} = add(y[{2*i}], y[{2*i+1}]);')
    for i in range(1, 5):
        lines.append(f'    let y{2*i}_19 = scale(y[{2*i}], 19);')
        lines.append(f'    let y{2*i+1}_19 = scale(y[{2*i+1}], 19);')
        lines.append(f'    let t{i}_19 = add(y{2*i}_19, y{2*i+1}_19);')
    for k in range(5):
        for side in 'abc':
            lines.append(f'    let {side}{k} = {convolution(k, side)};')
        lines.append(f'    let z{2*k+1} = wsub(wsub(c{k}, a{k}), b{k});')
        if k:
            lines.append(f'    let z{2*k} = wadd(a{k}, wadd(b{k-1}, b{k-1}));')
    lines.append('    let z0 = wadd(a0, wscale(b4, 38));')
    lines.append('    reduce_into(out, [z0,z1,z2,z3,z4,z5,z6,z7,z8,z9])')
    return '\n'.join(lines) + '\n'


def square_body():
    lines = ['    let x = &a.0;']
    for i in range(10):
        lines.append(f'    let x{i}_2 = add(x[{i}], x[{i}]);')
    for i in [1,3,5,7]:
        lines.append(f'    let x{i}_4 = add(x{i}_2, x{i}_2);')
    for j in range(5,10):
        lines.append(f'    let y{j}_19 = scale(x[{j}], 19);')
    for k in range(10):
        terms=[]
        for i in range(10):
            for j in range(i,10):
                if (i+j)%10 != k:
                    continue
                factor=(2 if i%2 and j%2 else 1)*(2 if i!=j else 1)
                left=f'x[{i}]' if factor==1 else f'x{i}_{factor}'
                right=f'x[{j}]' if i+j < 10 else f'y{j}_19'
                terms.append(f'product({left}, {right})')
        lines.append(f'    let z{k} = {add(terms)};')
    lines.append('    reduce_into(out, [z0,z1,z2,z3,z4,z5,z6,z7,z8,z9])')
    return '\n'.join(lines) + '\n'

def a24_body():
    lines=[]
    for i in range(10):
        bits=26 if i%2==0 else 25
        lines.append(f'    let hi{i} = scale(shr(a.0[{i}], 15), 121665);')
        lines.append(f'    let lo{i} = scale(and(a.0[{i}], pack([32767; 4])), 121665);')
        part=f'add(lo{i}, shl(and(hi{i}, pack([{(1 << (bits-15))-1}; 4])), 15))'
        if i: part=f'add({part}, c{i-1})'
        lines.append(f'    let p{i} = {part};')
        lines.append(f'    let c{i} = add(shr(hi{i}, {bits-15}), shr(p{i}, {bits}));')
        if i<2: lines.append(f'    let z{i} = and(p{i}, pack([{(1 << bits)-1}; 4]));')
        else: lines.append(f'    out.0[{i}] = and(p{i}, pack([{(1 << bits)-1}; 4]));')
    lines.extend(['    let folded = add(z0, scale(c9, 19));',
                  '    out.0[0] = and(folded, pack([67108863; 4]));',
                  '    out.0[1] = add(z1, shr(folded, 26));'])
    return '\n'.join(lines)+'\n'


def replace(source, name, text):
    start = source.index('{', source.index('fn '+name+'(')) + 1
    end, depth = start, 1
    while depth:
        depth += (source[end] == '{') - (source[end] == '}')
        end += 1
    return source[:start] + '\n' + text + source[end-1:]

if __name__ == '__main__':
    parser = argparse.ArgumentParser(); parser.add_argument('--square', action='store_true'); parser.add_argument('--check', action='store_true'); parser.add_argument('--a24', action='store_true')
    args = parser.parse_args()
    source = FIELD.read_text()
    assert not (args.square and args.a24)
    name = 'a24_into' if args.a24 else ('square_into' if args.square else 'mul_into')
    expected = a24_body() if args.a24 else (square_body() if args.square else body())
    if args.check:
        import re
        begin=source.index('{',source.index('fn '+name+'('))+1
        end,depth=begin,1
        while depth:
            depth += (source[end]=='{')-(source[end]=='}'); end+=1
        normalize=lambda text: re.sub(r',(?=[)\]])','',re.sub(r'\s+','',re.sub(r'//[^\n]*','',text)))
        assert normalize(source[begin:end-1]) == normalize(expected)
        print('PASS: generated '+name+' arithmetic matches source')
    else:
        FIELD.write_text(replace(source, name, expected))
