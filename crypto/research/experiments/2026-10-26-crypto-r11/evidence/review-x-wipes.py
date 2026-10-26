#!/usr/bin/env python3
"""Bounded opcode extraction for the reviewed X functions; not a taint proof.

Reads immutable raw/prepared Wasm and origin receipts. Literal-zero detection
tracks immediate local definitions in the linear disassembly only: its ranges
must be checked against source/control flow by the reviewer. Static sites are
not dynamic counts. No files are written unless --out is supplied explicitly.
"""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import re
import subprocess


def digest(data):
    return hashlib.sha256(data).hexdigest()


def ranges(offsets, width=16):
    result = []
    for offset in sorted(set(offsets)):
        if result and result[-1][1] == offset:
            result[-1][1] += width
        else:
            result.append([offset, offset + width])
    return result


def operations(path, name):
    text = subprocess.check_output([
        'llvm-objdump', '-d', '--no-show-raw-insn',
        '--disassemble-symbols=' + name, str(path),
    ], text=True)
    result = []
    for line in text.splitlines():
        match = re.match(r'\s*([0-9a-f]+):\s+(\S+)(?:\s+(.*))?$', line)
        if match:
            result.append([match[1], match[2], match[3] or ''])
    return result


def inspect(path, raw, prepared, function, name):
    body = raw[int(function['raw_body_start']):int(function['raw_body_end'])]
    installed = prepared[int(function['installed_body_start']):int(function['installed_body_end'])]
    assert body == installed and digest(body) == function['body_sha256']
    ops = operations(path, name)
    frame, frame_local = None, None
    for i in range(min(15, len(ops) - 3)):
        if [op[1] for op in ops[i:i+4]] == ['global.get', 'i64.const', 'i64.sub', 'local.tee']:
            frame, frame_local = int(ops[i+1][2]), ops[i+3][2]
            break
    last_literal_zero = {}
    vector_stores = []
    copies = []
    for i, (address, opcode, argument) in enumerate(ops):
        previous = ops[i-1] if i else ['', '', '']
        if opcode in ('local.set', 'local.tee'):
            last_literal_zero[argument] = (
                previous[1] == 'v128.const' and previous[2] == '0, 0, 0, 0'
                or previous[1] == 'local.get' and last_literal_zero.get(previous[2], False)
            )
        if opcode == 'v128.store':
            zero = previous[1] == 'local.get' and last_literal_zero.get(previous[2], False)
            target_frame = i >= 2 and ops[i-2][1:] == ['local.get', frame_local]
            if previous[1] == 'v128.const' and previous[2] == '0, 0, 0, 0':
                zero = True
            if previous[1] == 'local.tee' and i >= 3:
                zero = last_literal_zero.get(previous[2], False)
                target_frame = ops[i-3][1:] == ['local.get', frame_local]
            vector_stores.append({
                'op_index': i, 'address': address,
                'offset': int(argument.split(':')[0]),
                'frame_target': target_frame, 'literal_zero': bool(zero),
            })
        if opcode == 'memory.copy':
            source, length = None, None
            if previous[1] == 'i64.const':
                length = int(previous[2])
            if i >= 4 and ops[i-4][1:] == ['local.get', frame_local] and ops[i-3][1] == 'i64.const' and ops[i-2][1] == 'i64.add':
                source = int(ops[i-3][2])
            copies.append({'address': address, 'length': length, 'source_frame_offset': source,
                           'context': ops[max(0, i-9):i+1]})
    trailing = []
    for store in reversed(vector_stores):
        if not (store['frame_target'] and store['literal_zero']):
            break
        trailing.append(store['offset'])
    all_zero = [s['offset'] for s in vector_stores if s['frame_target'] and s['literal_zero']]
    counts = collections.Counter(opcode for _, opcode, _ in ops)
    return {
        'function_index': function['function_index'], 'symbol': name,
        'body_sha256': digest(body), 'body_bytes': len(body),
        'raw_prepared_body_equal': True, 'frame_bytes': frame,
        'frame_pointer_local': frame_local,
        'static_opcode_counts': {k: counts[k] for k in (
            'call', 'if', 'br_if', 'br_table', 'memory.copy', 'memory.fill',
            'v128.store', 'i32.store8', 'i32x4.shr_s')},
        'trailing_literal_zero_frame_store_count': len(trailing),
        'trailing_literal_zero_frame_ranges': ranges(trailing),
        'all_linear_literal_zero_frame_ranges': ranges(all_zero),
        'tail_copy_sites': copies[-4:],
        'tail': ops[-12:],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('artifact', type=Path)
    parser.add_argument('--out', type=Path)
    args = parser.parse_args()
    path = args.artifact / 'crypto-bench.raw.wasm'
    raw = path.read_bytes()
    prepared = (args.artifact / 'crypto-bench.wasm').read_bytes()
    origin = json.loads((args.artifact / 'crypto-bench.origin.json').read_text())
    symbols = subprocess.check_output(['llvm-objdump', '-t', str(path)], text=True)
    selected = []
    for line in symbols.splitlines():
        fields = line.split()
        if len(fields) < 6 or fields[3] != 'CODE' or '16curve25519_dalek' not in fields[-1]:
            continue
        name = fields[-1]
        if not re.search(r'simd128.*(?:ladder$|invert_into$|square_n_into|agree_independent$|agree_one_local$)|ZeroizingAAhj20_j4_', name):
            continue
        address = int(fields[0], 16)
        function = next(f for f in origin['functions']
                        if 0 <= int(f.get('raw_body_start', -100)) - address <= 5)
        selected.append(inspect(path, raw, prepared, function, name))
    report = {
        'scope': 'Bounded linear-disassembly facts only; no general taint/control-flow/stack-bound proof or performance claim.',
        'artifact': str(args.artifact.resolve()), 'prepared_sha256': digest(prepared),
        'raw_sha256': digest(raw), 'origin_sha256': digest((args.artifact / 'crypto-bench.origin.json').read_bytes()),
        'script_sha256': digest(Path(__file__).read_bytes()), 'functions': selected,
    }
    text = json.dumps(report, indent=2) + '\n'
    if args.out:
        args.out.write_text(text)
    else:
        print(text, end='')


if __name__ == '__main__':
    main()
