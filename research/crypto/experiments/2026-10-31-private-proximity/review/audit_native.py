#!/usr/bin/env python3
"""Independent full native frame/label audit using public laboratory material.

Uses the frozen LOS audit's read-only Python Half-Gates/OpenSSL oracle and noble
BLAKE3 helper, without invoking the Rust implementation, Cargo or IC. The new
predicate, descriptor, chosen-label checks and expanded catalog are handled here.
"""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import subprocess
import sys

sys.dont_write_bytecode = True
ROOT = Path('/srv/shared/code/newstack')
BASE = ROOT / 'playground/private-proximity-20261031'
HERE = Path(__file__).resolve().parent
HELPER = ROOT / 'crypto/research/experiments/2026-10-31-private-los/review/audit_actual.py'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    return json.loads(path.read_bytes())


def load_helper():
    spec = importlib.util.spec_from_file_location('frozen_independent_los_oracle', HELPER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def parse_program(source, symbol):
    gates_text = re.search(rf'static {symbol}_GATES:\s*&\[Gate\]\s*=\s*&\[(.*?)\n\];', source, re.S)[1]
    body = re.search(rf'pub static {symbol}:\s*Program\s*=\s*Program\s*\{{(.*?)\n\}};', source, re.S)[1]
    program = {
        'symbol': symbol,
        'name': json.loads(re.search(r'name:\s*("[^"]*")', body)[1]),
        'gates': [(int(op == 'And'), int(a), int(b)) for op, a, b in re.findall(
            r'Gate \{ op: Op::(Xor|And), a: Lit\((\d+)\), b: Lit\((\d+)\) \},', gates_text)],
        'output': int(re.search(r'output:\s*Lit\((\d+)\)', body)[1]),
        'needs_constant': 'needs_constant: true' in body,
    }
    for key in ('declared_alice_inputs', 'declared_bob_inputs', 'wire_count', 'and_count', 'xor_count', 'and_depth'):
        program[key] = int(re.search(rf'\b{key}:\s*(\d+)', body)[1])
    for key in ('used_alice_inputs', 'used_bob_inputs'):
        program[key] = json.loads('[' + re.search(rf'\b{key}:\s*&\[(.*?)\]', body)[1] + ']')
    return program


def fingerprint(p, info, primitive_suite):
    u16 = lambda n: int(n).to_bytes(2, 'little')
    u32 = lambda n: int(n).to_bytes(4, 'little')
    if info['radius'] is None:
        prefix = b'private-los-circuit-fixture/v1\0position=x-low4,y-high4;tile-centre=2p+1;closed-walls;touch-blocks;same-position-visible;request=live-alice-labels,optional-false-label,and-tg-te;reply=output-label;label=16;header=84;packed-input=lsb-first;lit=wire-shl1-or-invert\0'
    else:
        prefix = b'private-proximity-circuit-fixture/v1\0predicate=private_proximity_2d;position=x-low4,y-high4;unsigned-coordinate=0..15;abs(ax-bx)<=radius&&abs(ay-by)<=radius;no-wrap;walls=none;request=live-alice-labels,optional-false-label,and-tg-te;reply=output-label;label=16;header=84;packed-input=lsb-first;lit=wire-shl1-or-invert\0' + bytes([info['radius']])
    name = p['name'].encode()
    data = prefix + primitive_suite + u32(len(name)) + name
    data += u16(p['declared_alice_inputs']) + u16(p['declared_bob_inputs']) + u32(len(info['walls']))
    data += b''.join(bytes(wall) for wall in info['walls'])
    for field in ('used_alice_inputs', 'used_bob_inputs'):
        data += u32(len(p[field])) + b''.join(u16(index) for index in p[field])
    data += bytes([p['needs_constant']])
    data += b''.join(u32(p[field]) for field in ('wire_count', 'and_count', 'xor_count', 'and_depth', 'output'))
    data += u32(len(p['gates']))
    data += b''.join(bytes([op]) + u32(a) + u32(b) for op, a, b in p['gates'])
    return data


def answer_for(helper, info, case, seed):
    a, b, query = case['alice'], case['bob'], int(case['query'])
    if info['predicate'] == 'private_proximity_2d':
        return abs((a & 15) - (b & 15)) <= info['radius'] and abs((a >> 4) - (b >> 4)) <= info['radius']
    if info['predicate'] == 'private_los_2d':
        return helper.visible(info['walls'], a, b)
    if info['predicate'] == 'equality8':
        return a == b
    assert info['predicate'] == 'selector256'
    return ((((b // 8 * 37 + seed + query * 13) ^ (query >> 8)) >> (b % 8)) & 1) == 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('programs', type=Path)
    args = parser.parse_args()
    helper = load_helper()
    reference_path = BASE / 'native-reference.json'
    receipt_path = BASE / 'native-reference-receipt.json'
    reference, receipt = read(reference_path), read(receipt_path)
    assert sha(reference_path) == receipt['reference_sha256']
    assert receipt['portable_aes'] and '--cfg aes_force_soft' in receipt['rustflags']
    assert sha(Path(receipt['binary'])) == receipt['binary_sha256']
    source_checks = {}
    for path, wanted in receipt['source_sha256'].items():
        source_checks[path] = sha(ROOT / path)
        assert source_checks[path] == wanted, path
    assert reference['instrumentation'] is False
    assert reference['schema'] == 'private-los-native-reference-v1'
    symbols = ('MAP_0', 'MAP_4', 'MAP_16', 'MAP_64', 'EQUALITY_8', 'SELECTOR_256', 'PROXIMITY_1', 'PROXIMITY_2', 'PROXIMITY_4')
    programs = [parse_program(args.programs.read_text(), symbol) for symbol in symbols]
    catalog = reference['catalog']
    assert len(catalog) == 9
    primitive_suite = helper.blake3_many([{'hex': (ROOT / 'crypto/algo/garbled-circuit/suite.txt').read_bytes().hex()}])[0]
    fingerprints = helper.blake3_many([{'hex': fingerprint(p, info, primitive_suite).hex()} for p, info in zip(programs, catalog)])
    assert len(set(fingerprints)) == 9 and primitive_suite not in fingerprints
    for index, (p, info, circuit_id) in enumerate(zip(programs, catalog, fingerprints)):
        assert info['id'] == index and info['runtime_name'] == p['name']
        assert circuit_id.hex() == info['suite_id']
        p['suite_id'] = info['suite_id']
        for field in ('wire_count', 'and_count', 'xor_count', 'and_depth', 'needs_constant'):
            assert p[field] == info[field]
        assert info['alice_bits'] == p['declared_alice_inputs'] and info['bob_bits'] == p['declared_bob_inputs']
        assert info['live_alice_bits'] == len(p['used_alice_inputs']) and info['live_bob_bits'] == len(p['used_bob_inputs'])
        assert info['request_payload_bytes'] == 16 * (len(p['used_alice_inputs']) + p['needs_constant']) + 32 * p['and_count']
        assert info['reply_payload_bytes'] == 16 and info['request_framing_bytes'] == info['reply_framing_bytes'] == 84
    seed = int(reference['seed'])
    mask64 = (1 << 64) - 1
    seed_bytes = bytes(((((seed << i) | (seed >> (64 - i) if i else 0)) & mask64) ^ (i * 29)) & 255 for i in range(32))
    cases, records = reference['probe']['cases'], reference['probe']['records']
    assert len(cases) == len(records) == 96
    assert len({(case['program'], int(case['query'])) for case in cases}) == 96
    prg_requests, session_ids = [], []
    for case in cases:
        p = programs[case['program']]
        sid = seed.to_bytes(8, 'little') + bytes([case['program']]) + bytes([0x6c]) * 23
        size = 16 * (1 + len(p['used_alice_inputs']) + len(p['used_bob_inputs']) + p['needs_constant'])
        prg_requests.append({'hex': (seed_bytes + sid + int(case['query']).to_bytes(8, 'little') + b'\0').hex(), 'context': 'p2p-gc-bench/v1/private-rng', 'length': size})
        session_ids.append(sid)
    materials = helper.blake3_many(prg_requests)
    oracle = helper.OpenSslOracle()
    bytes_checked = chosen_bytes_checked = 0
    per_program = {}
    for case, record, material, sid in zip(cases, records, materials, session_ids):
        index = case['program']
        p, info = programs[index], catalog[index]
        a, b, query = case['alice'], case['bob'], int(case['query'])
        answer = answer_for(helper, info, case, seed)
        alice_bytes = bytes(((i * 37 + seed + query * 13) ^ (query >> 8)) & 255 for i in range(32))
        alice_bits = a if p['declared_alice_inputs'] == 8 else int.from_bytes(alice_bytes, 'little')
        payload, output = oracle.garble_and_evaluate(p, material, alice_bits, b, answer)
        request = helper.frame_bytes(p, sid, query, payload)
        reply = helper.frame_bytes(p, sid, query, output, True)
        assert request == helper.exact_bytes(record['request']), ('request', case)
        assert reply == helper.exact_bytes(record['reply']), ('reply', case)
        delta = int.from_bytes(material[:16], 'little') | 1
        bob_offset = 16 * (1 + len(p['used_alice_inputs']))
        chosen = b''.join((int.from_bytes(material[bob_offset + i * 16:bob_offset + (i + 1) * 16], 'little') ^ (delta if (b >> bit) & 1 else 0)).to_bytes(16, 'little') for i, bit in enumerate(p['used_bob_inputs']))
        assert chosen == helper.exact_bytes(record['chosen_bob_labels']), ('chosen labels', case)
        assert len(chosen) == 16 * info['live_bob_bits']
        assert record['answer'] == answer and record['counts'] is None
        bytes_checked += len(request) + len(reply)
        chosen_bytes_checked += len(chosen)
        per_program[info['name']] = per_program.get(info['name'], 0) + 1
    old = read(ROOT / 'playground/private-los-20261031/reuse-001/native-reference.json')
    for a, b in zip(old['catalog'], catalog[:6]):
        assert a == {key: b[key] for key in a}
    old_rows = {(row['program'], row['batch']): row for row in old['rows']}
    new_rows = {(row['program'], row['batch']): row for row in reference['rows']}
    assert all(new_rows[key] == row for key, row in old_rows.items())
    for a, b in zip(old['probe']['records'], records[:48]):
        assert a == {key: b[key] for key in a}
    result = {
        'status': 'PASS',
        'scope': 'Native full frames and fixture chosen labels independently reconstructed; no IC timing/OT or new crypto security claim',
        'reference_sha256': sha(reference_path), 'native_receipt_sha256': sha(receipt_path),
        'binary_sha256': receipt['binary_sha256'], 'source_hashes_checked': len(source_checks),
        'generated_programs_sha256': sha(args.programs),
        'independent_half_gates_helper': {'path': str(HELPER), 'sha256': sha(HELPER)},
        'review_script_sha256': sha(Path(__file__)),
        'full_frame_records': len(cases), 'full_frame_bytes_compared': bytes_checked,
        'chosen_label_bytes_compared': chosen_bytes_checked, 'per_program_probe_counts': per_program,
        'suite_ids': [value.hex() for value in fingerprints],
        'old_catalogs_checked': 6, 'old_native_rows_checked': len(old_rows), 'old_probe_frames_checked': 48,
        'openssl': {'path': oracle.binary, 'sha256': sha(Path(oracle.binary)),
                    'version': subprocess.check_output([oracle.binary, 'version'], text=True).strip(),
                    'calls': oracle.calls, 'aes_blocks': oracle.blocks},
        'noble': {'path': str(helper.NOBLE), 'sha256': sha(helper.NOBLE)},
    }
    (HERE / 'native-byte-audit.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, indent=2))


if __name__ == '__main__':
    main()
