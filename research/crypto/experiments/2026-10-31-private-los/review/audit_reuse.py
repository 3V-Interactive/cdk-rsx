#!/usr/bin/env python3
"""Independent evidence audit. Writes only review JSON; no Cargo or IC calls."""
import argparse
import base64
import collections
import csv
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys

sys.dont_write_bytecode = True
ROOT = Path('/srv/shared/code/newstack')
ORIGINAL = ROOT / 'playground/private-los-20261031'
BASE = ORIGINAL / 'reuse-001'
REVIEW = ORIGINAL / 'review'
PINNED_PIC = '6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6'
SDK = 'd0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b'
MASK = (1 << 128) - 1
NOBLE = ROOT / 'tests/pocketic/node_modules/@noble/hashes/blake3.js'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read(path):
    return json.loads(Path(path).read_bytes())


def gzread(path):
    return json.loads(gzip.decompress(Path(path).read_bytes()))


def exact_bytes(value):
    if isinstance(value, dict):
        assert set(value) == {str(i) for i in range(len(value))}
        return bytes(value[str(i)] for i in range(len(value)))
    return bytes(value)


def normalized(value):
    if isinstance(value, dict):
        if value and set(value) == {str(i) for i in range(len(value))}:
            return [normalized(value[str(i)]) for i in range(len(value))]
        return {k: normalized(v) for k, v in value.items()}
    if isinstance(value, list):
        return [normalized(v) for v in value]
    if isinstance(value, str) and value.isdecimal():
        return int(value)
    return value


def blake3_many(rows):
    code = "import{blake3}from'" + NOBLE.as_uri() + "';import{readFileSync}from'node:fs';const rows=JSON.parse(readFileSync(0,'utf8'));process.stdout.write(JSON.stringify(rows.map(r=>Buffer.from(blake3(Buffer.from(r.hex,'hex'),{...(r.context?{context:new TextEncoder().encode(r.context)}:{}),dkLen:r.length??32})).toString('hex'))));"
    out = subprocess.run(['node', '--input-type=module', '-e', code],
        input=json.dumps(rows).encode(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True)
    return [bytes.fromhex(s) for s in json.loads(out.stdout)]


def verify_file(path, receipt):
    data = Path(path).read_bytes()
    assert len(data) == receipt['bytes'] and sha(data) == receipt['sha256'], str(path)
    return data


def artifact_audit(directory, results, expected_features):
    receipt = read(results / 'artifact.json')
    manifest_path = Path(receipt['manifestPath'])
    assert manifest_path.parent == directory
    manifest_bytes = manifest_path.read_bytes()
    assert sha(manifest_bytes) == receipt['manifestSha256']
    m = json.loads(manifest_bytes)
    assert m['sourceUnchangedDuringBuild'] and m['canonicalBuild']['source_unchanged_during_build']
    assert m['canonicalBuild']['target'] == 'wasm64-unknown-unknown'
    assert m['canonicalBuild']['runtime'] == 'typed-root'
    assert sorted(m['features']) == sorted(expected_features)
    stem = manifest_path.name.removesuffix('.manifest.json')
    outputs = {Path(r['path']).name.removeprefix(stem): r for r in m['outputs']}
    assert len(outputs) == len(m['outputs'])
    for row in outputs.values():
        assert Path(row['path']).parent == directory
        verify_file(row['path'], row)
    source_archive = gzread(outputs['.source-archive.json.gz']['path'])
    source_root = Path(source_archive['recorded_build_root'])
    sources = {}
    for row in source_archive['files']:
        path = str(source_root / row['path'])
        assert path not in sources
        data = base64.b64decode(row['contents_base64'], validate=True)
        assert len(data) == row['bytes'] and sha(data) == row['sha256']
        sources[path] = {'bytes': row['bytes'], 'sha256': row['sha256']}
    assert sources == {r['path']: {'bytes': r['bytes'], 'sha256': r['sha256']} for r in m['sources']}
    assert read(outputs['.source-before.json']['path']) == m['sources']
    assert receipt['sourceFiles'] == len(sources)
    assert receipt['filesChecked'] == len(sources) + len(outputs)
    sdk_sources = {p: r for p, r in sources.items() if p.startswith(str(ROOT / 'cdk-rsx') + '/')}
    debug = gzread(outputs['.debug-sources.json.gz']['path'])
    assert debug['installed_sha256'] == m['wasmSha256']
    debug_files = {}
    generated = None
    for row in debug['files']:
        assert row['path'] not in debug_files
        data = base64.b64decode(row['contents_base64'], validate=True)
        assert len(data) == row['bytes'] and sha(data) == row['sha256']
        debug_files[row['path']] = row['sha256']
        if row['path'].endswith('/out/programs.rs'):
            assert generated is None
            generated = (data.decode(), {'path': row['path'], 'bytes': len(data), 'sha256': sha(data)})
    assert generated is not None
    origin = read(outputs['.origin.json']['path'])
    assert origin['installed_sha256'] == m['wasmSha256'] == receipt['wasmSha256']
    assert origin['raw_sha256'] == outputs['.raw.wasm']['sha256']
    assert outputs['.wasm']['sha256'] == m['wasmSha256']
    host = read(results / 'host-receipt.json')
    host_map = {r['path']: r for r in host['source']['files']}
    for path, row in host_map.items():
        verify_file(path, row)
    codec = read(results / 'host-codec.json')
    local = results / '.generated'
    for name, output in [('wire-runtime.mjs', '.wire.runtime.mjs'), (stem + '.wire.codec.mjs', '.wire.codec.mjs')]:
        assert sha((local / name).read_bytes()) == codec[name] == outputs[output]['sha256']
    adapter = (ROOT / 'tests/pocketic/wire-client.mjs').read_bytes()
    helper = (ROOT / 'bench/minima-graph/artifacts.mjs').read_bytes()
    assert sha(adapter) == codec['adapter_sha256']
    assert (local / 'wire-client.mjs').read_bytes() == adapter
    assert sha(helper) == codec['artifact_helper_original_sha256']
    old_import = b"'../../tests/pocketic/wire-client.mjs'"
    assert helper.count(old_import) == 1
    assert (local / 'artifacts.mjs').read_bytes() == helper.replace(old_import, b"'./wire-client.mjs'")
    assert sha((local / 'artifacts.mjs').read_bytes()) == codec['artifact_helper_local_sha256']
    installation = read(results / 'installation.json')
    assert installation['canonical_wasm_sha256'] == m['wasmSha256']
    transport = gzip.compress(Path(outputs['.wasm']['path']).read_bytes(), compresslevel=6, mtime=0)
    assert sha(transport) == installation['transport_sha256'] and len(transport) == installation['transport_bytes']
    status = read(results / 'inspection/installed.json')
    assert exact_bytes(status.get('status', status)['module_hash'][0]).hex() == installation['transport_sha256']
    assert sha(base64.b64decode(status['rawStatusBase64'], validate=True)) == status['rawStatusSha256']
    result = {'wasm_sha256': m['wasmSha256'], 'manifest_sha256': sha(manifest_bytes),
        'wasm_bytes': outputs['.wasm']['bytes'], 'features': m['features'], 'commit': m['commit'],
        'source_files_checked': len(sources), 'outputs_checked': len(outputs),
        'debug_source_files_checked': len(debug_files), 'generated_programs': generated[1],
        'sdk_source_closure_files': len(sdk_sources),
        'sdk_source_closure_sha256': sha(json.dumps(sdk_sources, sort_keys=True, separators=(',', ':')).encode()),
        'host_source_files_checked': len(host_map), 'source_unchanged_during_build': True,
        'transport_sha256': installation['transport_sha256'], 'source_archive_sha256': outputs['.source-archive.json.gz']['sha256']}
    return result, generated[0], sources


def parse_programs(source):
    programs = []
    for symbol in ['MAP_0', 'MAP_4', 'MAP_16', 'MAP_64', 'EQUALITY_8', 'SELECTOR_256']:
        gate_text = re.search(r'static ' + symbol + r'_GATES: &\[Gate\] = &\[(.*?)\n\];', source, re.S)[1]
        body = re.search(r'pub static ' + symbol + r': Program = Program \{(.*?)\n\};', source, re.S)[1]
        gates = [(int(op == 'And'), int(a), int(b)) for op, a, b in re.findall(r'Gate \{ op: Op::(Xor|And), a: Lit\((\d+)\), b: Lit\((\d+)\) \},', gate_text)]
        p = {'symbol': symbol, 'name': json.loads(re.search(r'name: ("[^"]*")', body)[1]), 'gates': gates,
            'output': int(re.search(r'output: Lit\((\d+)\)', body)[1]), 'needs_constant': 'needs_constant: true' in body}
        for key in ['declared_alice_inputs', 'declared_bob_inputs', 'wire_count', 'and_count', 'xor_count', 'and_depth']:
            p[key] = int(re.search(key + r': (\d+)', body)[1])
        for key in ['used_alice_inputs', 'used_bob_inputs']:
            p[key] = json.loads('[' + re.search(key + r': &\[(.*?)\]', body)[1] + ']')
        first = 1 + p['declared_alice_inputs'] + p['declared_bob_inputs']
        assert len(gates) == p['and_count'] + p['xor_count'] == p['wire_count'] - first
        levels = [0] * p['wire_count']
        previous = (0, False)
        for index, (op, a, b) in enumerate(gates):
            assert max(a >> 1, b >> 1) < first + index
            depth = max(levels[a >> 1], levels[b >> 1]) + op
            schedule = (depth, not op)
            assert schedule >= previous
            previous = schedule
            levels[first + index] = depth
        assert max(levels) == p['and_depth']
        live, stack = set(), [p['output'] >> 1]
        while stack:
            w = stack.pop()
            if w in live:
                continue
            live.add(w)
            if w >= first:
                _, a, b = gates[w - first]
                stack.extend([a >> 1, b >> 1])
        assert all(w in live for w in range(first, p['wire_count']))
        assert p['used_alice_inputs'] == [i for i in range(p['declared_alice_inputs']) if 1 + i in live]
        assert p['used_bob_inputs'] == [i for i in range(p['declared_bob_inputs']) if 1 + p['declared_alice_inputs'] + i in live]
        assert p['needs_constant'] == (0 in live)
        programs.append(p)
    return programs


def orient(a, b, c):
    return (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])


def on_segment(a, b, p):
    return orient(a, b, p) == 0 and min(a[0], b[0]) <= p[0] <= max(a[0], b[0]) and min(a[1], b[1]) <= p[1] <= max(a[1], b[1])


def intersects(a, b, c, d):
    p, q, r, s = orient(a, b, c), orient(a, b, d), orient(c, d, a), orient(c, d, b)
    opposite = lambda x, y: (x < 0 < y) or (y < 0 < x)
    return (opposite(p, q) and opposite(r, s)) or (p == 0 and on_segment(a, b, c)) or (q == 0 and on_segment(a, b, d)) or (r == 0 and on_segment(c, d, a)) or (s == 0 and on_segment(c, d, b))


def visible(walls, a, b):
    a, b = (2*(a & 15)+1, 2*(a >> 4)+1), (2*(b & 15)+1, 2*(b >> 4)+1)
    return not any(intersects(a, b, (2*x, 2*y), (2*u, 2*v)) for x, y, u, v in walls)


def fingerprint(p, walls, gc_suite):
    u16 = lambda n: n.to_bytes(2, 'little')
    u32 = lambda n: n.to_bytes(4, 'little')
    name = p['name'].encode()
    out = b'private-los-circuit-fixture/v1\0position=x-low4,y-high4;tile-centre=2p+1;closed-walls;touch-blocks;same-position-visible;request=live-alice-labels,optional-false-label,and-tg-te;reply=output-label;label=16;header=84;packed-input=lsb-first;lit=wire-shl1-or-invert\0' + gc_suite
    out += u32(len(name)) + name + u16(p['declared_alice_inputs']) + u16(p['declared_bob_inputs']) + u32(len(walls))
    out += b''.join(bytes(wall) for wall in walls)
    for key in ['used_alice_inputs', 'used_bob_inputs']:
        out += u32(len(p[key])) + b''.join(u16(i) for i in p[key])
    out += bytes([p['needs_constant']])
    out += b''.join(u32(p[k]) for k in ['wire_count', 'and_count', 'xor_count', 'and_depth', 'output'])
    out += u32(len(p['gates']))
    out += b''.join(bytes([op]) + u32(a) + u32(b) for op, a, b in p['gates'])
    return out


def frame_bytes(p, sid, query, payload, reply=False):
    return b'\x01\x00' + bytes.fromhex(p['suite_id']) + sid + query.to_bytes(8, 'little') + bytes([3 if reply else 2, int(reply)]) + bytes(4) + len(payload).to_bytes(4, 'little') + payload


class OpenSslOracle:
    def __init__(self):
        candidates = sorted(Path('/nix/store').glob('*openssl*-bin/bin/openssl'))
        self.binary = shutil.which('openssl') or (str(candidates[0]) if candidates else None)
        assert self.binary
        self.calls = self.blocks = 0

    def hash_batch(self, values):
        preimages = [((((label << 1) & MASK) ^ (0x87 if label >> 127 else 0)) ^ tweak) for label, tweak in values]
        data = b''.join(x.to_bytes(16, 'little') for x in preimages)
        raw = subprocess.run([self.binary, 'enc', '-aes-128-ecb', '-K', '00'*16, '-nopad', '-nosalt'], input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True).stdout
        assert len(raw) == len(data)
        self.calls += 1
        self.blocks += len(values)
        return [int.from_bytes(raw[i*16:i*16+16], 'little') ^ x for i, x in enumerate(preimages)]

    def garble_and_evaluate(self, p, material, alice_bits, bob, answer):
        delta = int.from_bytes(material[:16], 'little') | 1
        offset = 16
        first = 1 + p['declared_alice_inputs'] + p['declared_bob_inputs']
        wires, active = [0]*p['wire_count'], [0]*p['wire_count']
        payload = bytearray()
        for side, start, bits in [('used_alice_inputs', 1, alice_bits), ('used_bob_inputs', 1 + p['declared_alice_inputs'], bob)]:
            for index in p[side]:
                zero = int.from_bytes(material[offset:offset+16], 'little')
                offset += 16
                wires[start + index] = zero
                label = zero ^ (delta if (bits >> index) & 1 else 0)
                active[start + index] = label
                if side == 'used_alice_inputs':
                    payload += label.to_bytes(16, 'little')
        if p['needs_constant']:
            wires[0] = active[0] = int.from_bytes(material[offset:offset+16], 'little')
            offset += 16
            payload += wires[0].to_bytes(16, 'little')
        assert offset == len(material)
        and_id = 0
        cursor = 0
        while cursor < len(p['gates']):
            op, a, b = p['gates'][cursor]
            if op == 0:
                wires[first+cursor] = wires[a >> 1] ^ wires[b >> 1] ^ (delta if (a ^ b) & 1 else 0)
                active[first+cursor] = active[a >> 1] ^ active[b >> 1]
                cursor += 1
                continue
            end = cursor + 1
            while end < len(p['gates']):
                next_op, next_a, next_b = p['gates'][end]
                if next_op != 1 or max(next_a >> 1, next_b >> 1) >= first + cursor:
                    break
                end += 1
            batch = p['gates'][cursor:end]
            zeros = [(wires[a >> 1] ^ (delta if a & 1 else 0), wires[b >> 1] ^ (delta if b & 1 else 0)) for _, a, b in batch]
            hashes = self.hash_batch([(label, 2*(and_id+i)+branch) for i, (a0, b0) in enumerate(zeros) for label, branch in [(a0, 0), (a0 ^ delta, 0), (b0, 1), (b0 ^ delta, 1)]])
            eval_hashes = self.hash_batch([(label, 2*(and_id+i)+branch) for i, (_, a, b) in enumerate(batch) for label, branch in [(active[a >> 1], 0), (active[b >> 1], 1)]])
            for i, ((_, a, b), (a0, b0)) in enumerate(zip(batch, zeros)):
                ha0, ha1, hb0, hb1 = hashes[4*i:4*i+4]
                tg = ha0 ^ ha1 ^ (delta if b0 & 1 else 0)
                te = hb0 ^ hb1 ^ a0
                wires[first+cursor+i] = ha0 ^ (tg if a0 & 1 else 0) ^ hb0 ^ ((te ^ a0) if b0 & 1 else 0)
                aa, bb = active[a >> 1], active[b >> 1]
                ha, hb = eval_hashes[2*i:2*i+2]
                active[first+cursor+i] = ha ^ (tg if aa & 1 else 0) ^ hb ^ ((te ^ aa) if bb & 1 else 0)
                payload += tg.to_bytes(16, 'little') + te.to_bytes(16, 'little')
            and_id += len(batch)
            cursor = end
        assert and_id == p['and_count']
        zero_output = wires[p['output'] >> 1] ^ (delta if p['output'] & 1 else 0)
        expected = zero_output ^ (delta if answer else 0)
        assert active[p['output'] >> 1] == expected
        return bytes(payload), expected.to_bytes(16, 'little')


def native_audit(artifact, source, sources):
    reference_bytes = (BASE / 'native-reference.json').read_bytes()
    ref = json.loads(reference_bytes)
    rr = read(BASE / 'native-reference-receipt.json')
    assert sha(reference_bytes) == rr['reference_sha256']
    assert rr['portable_aes'] and '--cfg aes_force_soft' in rr['rustflags'] and rr['sdk_commit'] == SDK
    assert sha(Path(rr['binary']).read_bytes()) == rr['binary_sha256']
    for path, wanted in rr['source_sha256'].items():
        assert sha((ROOT / path).read_bytes()) == wanted, path
        if str(ROOT / path) in sources:
            assert sources[str(ROOT / path)]['sha256'] == wanted
    assert ref['schema'] == 'private-los-native-reference-v1' and ref['instrumentation'] is False
    assert len(ref['rows']) == 18
    programs = parse_programs(source)
    catalog = normalized(read(BASE / 'selected-results/catalog.json'))
    assert catalog == normalized(ref['catalog'])
    suite = blake3_many([{'hex': (ROOT / 'crypto/algo/garbled-circuit/suite.txt').read_bytes().hex()}])[0]
    expected_counts = [(0, 0, 0), (276, 533, 18), (703, 1234, 20), (2265, 3527, 22), (7, 8, 3), (255, 510, 8)]
    for p, info, counts in zip(programs, catalog, expected_counts):
        p['walls'], p['suite_id'] = info['walls'], info['suite_id']
        assert (p['and_count'], p['xor_count'], p['and_depth']) == counts
        assert p['name'] == info['runtime_name']
        assert p['declared_alice_inputs'] == info['alice_bits'] and p['declared_bob_inputs'] == info['bob_bits']
        assert len(p['used_alice_inputs']) == info['live_alice_bits'] and len(p['used_bob_inputs']) == info['live_bob_bits']
        assert info['request_payload_bytes'] == 16*info['live_alice_bits'] + 32*info['and_count'] + 16*info['needs_constant']
        assert info['reply_payload_bytes'] == 16 and info['request_framing_bytes'] == info['reply_framing_bytes'] == 84
        assert info['wire_count'] == p['wire_count'] and info['needs_constant'] == p['needs_constant']
    fingerprints = blake3_many([{'hex': fingerprint(p, p['walls'], suite).hex()} for p in programs])
    assert len(set(fingerprints)) == 6 and suite not in fingerprints
    assert [x.hex() for x in fingerprints] == [p['suite_id'] for p in programs]
    geometry = []
    for p, count in zip(programs[:4], [0, 4, 16, 64]):
        walls = p['walls']
        assert len(walls) == count
        seen = set()
        for x, y, u, v in walls:
            assert all(0 <= z <= 16 for z in [x, y, u, v]) and (x, y) != (u, v)
            assert x == u or y == v
            assert not (x == u and x in [0, 16]) and not (y == v and y in [0, 16])
            key = tuple(sorted([(x, y), (u, v)]))
            assert key not in seen
            seen.add(key)
        assert all(visible(walls, a, a) for a in range(256))
        # Exhaustive independent interpretation of the exact frozen generated
        # circuit in 64 Boolean lanes against ordinary closed-segment geometry.
        clear_count = 0
        first = 1 + p['declared_alice_inputs'] + p['declared_bob_inputs']
        all_bits = (1 << 64) - 1
        bob_low = [sum(1 << lane for lane in range(64) if lane & (1 << bit)) for bit in range(6)]
        for alice in range(256):
            for high in range(4):
                wires = [0] * p['wire_count']
                for bit in range(8):
                    wires[1+bit] = all_bits if alice & (1 << bit) else 0
                    wires[9+bit] = bob_low[bit] if bit < 6 else all_bits if high & (1 << (bit-6)) else 0
                for i, (op, a, b) in enumerate(p['gates']):
                    aa = wires[a >> 1] ^ (all_bits if a & 1 else 0)
                    bb = wires[b >> 1] ^ (all_bits if b & 1 else 0)
                    wires[first+i] = (aa & bb) if op else (aa ^ bb)
                actual = wires[p['output'] >> 1] ^ (all_bits if p['output'] & 1 else 0)
                expected = sum(int(visible(walls, alice, high*64+lane)) << lane for lane in range(64))
                assert actual == expected, (p['name'], alice, high)
                clear_count += expected.bit_count()
        geometry.append({'program': p['name'], 'walls': count, 'ordered_pairs_checked': 65536, 'visible_pairs': clear_count, 'blocked_pairs': 65536-clear_count})
    cases, records = ref['probe']['cases'], ref['probe']['records']
    assert len(cases) == len(records) == 48
    seed = int(ref['seed'])
    seed_bytes = bytes((((seed << i) | (seed >> (64-i) if i else 0)) & ((1 << 64)-1) ^ (i*29)) & 255 for i in range(32))
    requests = []
    contexts = []
    for case in cases:
        p = programs[case['program']]
        sid = seed.to_bytes(8, 'little') + bytes([case['program']]) + bytes([0x6c])*23
        n = 16 * (1 + len(p['used_alice_inputs']) + len(p['used_bob_inputs']) + p['needs_constant'])
        requests.append({'hex': (seed_bytes + sid + int(case['query']).to_bytes(8, 'little') + b'\0').hex(), 'context': 'p2p-gc-bench/v1/private-rng', 'length': n})
        contexts.append(sid)
    materials = blake3_many(requests)
    oracle = OpenSslOracle()
    full_bytes = 0
    boundary_counts = collections.Counter()
    for case, record, material, sid in zip(cases, records, materials, contexts):
        p = programs[case['program']]
        alice, bob, query = case['alice'], case['bob'], int(case['query'])
        if case['program'] < 4:
            answer = visible(p['walls'], alice, bob)
            boundary_counts['identical'] += alice == bob
            boundary_counts['extreme_pair'] += alice in [0, 15, 240, 255] and bob in [0, 15, 240, 255]
        elif case['program'] == 4:
            answer = alice == bob
        else:
            answer = (((bob//8*37 + seed + query*13) ^ (query >> 8)) >> (bob % 8)) & 1 == 1
        alice_bytes = bytes(((i*37 + seed + query*13) ^ (query >> 8)) & 255 for i in range(32))
        alice_bits = alice if p['declared_alice_inputs'] == 8 else int.from_bytes(alice_bytes, 'little')
        payload, output = oracle.garble_and_evaluate(p, material, alice_bits, bob, answer)
        req, reply = frame_bytes(p, sid, query, payload), frame_bytes(p, sid, query, output, True)
        assert req == exact_bytes(record['request']) and reply == exact_bytes(record['reply']), case
        assert record['answer'] == answer and record['counts'] is None
        full_bytes += len(req) + len(reply)
    return {'status': 'PASS', 'reference_sha256': sha(reference_bytes), 'binary_sha256': rr['binary_sha256'],
        'source_receipt_sha256': sha((BASE/'native-reference-receipt.json').read_bytes()), 'source_hashes_checked': len(rr['source_sha256']),
        'sdk_commit': SDK, 'catalog_programs': catalog, 'geometry': geometry,
        'independent_full_byte_records': 48, 'independent_full_bytes_compared': full_bytes,
        'independent_garbler_and_evaluator': 'Python integer Free-XOR/Half-Gates, OpenSSL AES-128-ECB; Node noble BLAKE3 PRG and public circuit fingerprint',
        'openssl': {'path': oracle.binary, 'sha256': sha(Path(oracle.binary).read_bytes()), 'version': subprocess.check_output([oracle.binary, 'version']).decode().strip(), 'calls': oracle.calls, 'aes_blocks': oracle.blocks},
        'noble': {'path': str(NOBLE), 'sha256': sha(NOBLE.read_bytes())}, 'gc_suite_id': suite.hex(), 'boundary_probe_counts': dict(boundary_counts),
        'native_unit_integration_log_sha256': sha((ORIGINAL/'native-core-002.log').read_bytes()),
        'reuse_native_bench_log_sha256': sha((BASE/'native-tests.log').read_bytes())}


def evidence_helpers():
    path = ROOT / 'crypto/research/experiments/2026-10-31-garbled-circuit/review/audit_final.py'
    spec = importlib.util.spec_from_file_location('retained_gc_audit_helpers', path)
    helper = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helper)
    return helper, {'path': str(path), 'sha256': sha(path.read_bytes()),
        'scope': 'Reused read-only trace/session/capture ledger reconciler from established GC audit; LOS row, geometry, archive and cryptographic oracles are separate here.'}


def probes_audit(directory, artifact, native, traces, helper, structural):
    correct = read(directory / 'correctness.json')
    ref = read(BASE / 'native-reference.json')['probe']
    catalog = native['catalog_programs']
    assert correct['status'] == 'PASS' and correct['full_byte_records'] == len(correct['probes']) == 48
    covered = set()
    bytes_checked = 0
    total_counts = collections.Counter()
    for saved, case, wanted in zip(correct['probes'], ref['cases'], ref['records']):
        assert saved['case'] == case
        cap = saved['capture']
        helper.compare_capture(cap, traces, 'probe')
        covered.add(cap['endpoint']['tracePath'])
        assert cap['reply']['ok'] and len(cap['reply']['records']) == 1
        actual = cap['reply']['records'][0]
        p = catalog[case['program']]
        for field in ['request', 'reply']:
            value = exact_bytes(actual[field])
            assert value == exact_bytes(wanted[field])
            bytes_checked += len(value)
            assert int.from_bytes(value[:2], 'little') == 1
            assert value[2:34].hex() == p['suite_id']
            assert int.from_bytes(value[66:74], 'little') == int(case['query'])
            assert value[74:76] == (b'\x02\x00' if field == 'request' else b'\x03\x01')
            assert int.from_bytes(value[80:84], 'little') == len(value)-84
        assert actual['answer'] == wanted['answer']
        if case['program'] < 4:
            assert actual['answer'] == visible(p['walls'], case['alice'], case['bob'])
        elif case['program'] == 4:
            assert actual['answer'] == (case['alice'] == case['bob'])
        counts = actual['counts']
        if structural:
            counts = counts.get('some', counts) if isinstance(counts, dict) else counts
            expected = {'alice_hashes': 4*p['and_count'], 'bob_hashes': 2*p['and_count'],
                'alice_ands': p['and_count'], 'bob_ands': p['and_count'],
                'alice_xors': p['xor_count'], 'bob_xors': p['xor_count']}
            assert {k: int(v) for k, v in counts.items()} == expected
            total_counts.update(expected)
        else:
            assert counts is None
    return {'status': 'PASS', 'target_records': 48, 'target_full_bytes_compared': bytes_checked,
        'native_reference_independently_reconstructed': True, 'structural_counts': dict(total_counts)}, covered


def row_audit(directory, artifact, native, traces, helper):
    result_bytes = (directory / 'results.json').read_bytes()
    result = json.loads(result_bytes)
    assert result['status'] == 'PASS'
    rows, details = result['rows'], result['details']
    assert rows == [json.loads(line) for line in (directory/'rows.jsonl').read_text().splitlines()]
    plan = read(directory/'plan.json')
    assert len(plan['rows']) == len(details) == 90
    planned = {(r['case_id'], r['batch']): r for r in plan['rows']}
    assert len(planned) == 90
    assert {r['batch'] for r in plan['rows']} == {1, 10, 100}
    measured = [r for r in rows if r['status'] == 'MEASURED']
    blocked = [r for r in rows if r['status'] == 'BLOCKED']
    assert len(measured) == 180 and len(blocked) == 36 and len(rows) == 216
    ref = read(BASE/'native-reference.json')
    expected = {(r['program'], r['batch']): r for r in ref['rows']}
    seen, covered = set(), set()
    checksum_items = 0
    costs = []
    sample_differences = []
    for row in measured:
        control = row['benchmark'].endswith('.empty-harness')
        case = row['benchmark'].removesuffix('.empty-harness')
        key = (case, row['batch'])
        assert key in planned and (key, control) not in seen
        seen.add((key, control))
        p = native['catalog_programs'][row['program_id']]
        assert row['sample_count'] == len(row['samples']) == 2
        assert row['artifact_hash'] == artifact['wasm_sha256'] and row['source_commit'] == artifact['commit']
        assert sorted(row['artifact_features']) == sorted(artifact['features'])
        assert row['runtime'] == 'PocketIC normal13; canonical prepared wasm64 typed-root' and row['meter_unit'] == 'IC instructions'
        assert row['suite_id'] == p['suite_id'] and row['gc_primitive_suite_id'] == native['gc_suite_id']
        assert row['logical_ot_count'] == (0 if control else p['live_bob_bits'] * row['batch'])
        assert row['query_count'] == (0 if control else row['batch'])
        for row_key, p_key in [('declared_alice_bits', 'alice_bits'), ('declared_bob_bits', 'bob_bits'), ('live_alice_bits', 'live_alice_bits'), ('live_bob_bits', 'live_bob_bits'), ('and_count_per_query', 'and_count'), ('xor_count_per_query', 'xor_count'), ('and_depth', 'and_depth')]:
            assert row[row_key] == p[p_key]
        for field in ['actual_ot_cost', 'generated_ot_count', 'check_ot_count', 'base_ot_count', 'sent_payload_bytes', 'received_payload_bytes', 'rounds', 'peak_heap_bytes', 'wall_time_median_ns', 'wall_time_p95_ns']:
            assert row[field] is None
        for field in ['request_payload_bytes', 'reply_payload_bytes', 'request_framing_bytes', 'reply_framing_bytes']:
            assert row[field] == (None if control else p[field] * row['batch'])
        assert row['request_frame_bytes'] == (None if control else (p['request_payload_bytes']+84)*row['batch'])
        assert row['reply_frame_bytes'] == (None if control else 100*row['batch'])
        if row['program'] == 'selector256':
            assert row['scenario'] == 'synthetic-selector-comparator'
            assert 'no LOS mask' in row['selector_preprocessing']
        for sample in row['samples']:
            helper.compare_capture(sample, traces, 'run')
            covered.add(sample['endpoint']['tracePath'])
            reply, endpoint = sample['reply'], sample['endpoint']
            assert reply['control'] == control and reply['batch'] == row['batch']
            assert reply['checked_outputs'] == (0 if control else row['batch'])
            assert len(reply['checksums']) == row['batch']
            if not control:
                assert reply['checksums'] == expected[(row['program'], row['batch'])]['checksums']
                checksum_items += len(reply['checksums'])
            assert sum(int(reply[k]) for k in ['prelude_instructions', 'body_instructions', 'check_instructions']) <= int(endpoint['instructions'])
            assert int(endpoint['instructions']) < 40_000_000_000
            footprint = sample['footprint']
            assert footprint['active_fixture'] and not footprint['instrumentation']
            assert int(footprint['wasm_pages'])*65536 == int(footprint['heap_capacity_bytes'])
            assert sample['endpoint_wire_request_bytes'] > 0 and sample['endpoint_wire_reply_bytes'] > 0
        assert row['raw_cost'] == helper.middle(s['reply']['body_instructions'] for s in row['samples'])
        assert row['whole_message_cost'] == helper.middle(s['endpoint']['instructions'] for s in row['samples'])
        assert row['page_fee_cost'] == helper.middle(s['endpoint']['pageAccessInstructions'] for s in row['samples'])
        assert row['prelude_cost'] == helper.middle(s['reply']['prelude_instructions'] for s in row['samples'])
        assert row['postcheck_cost'] == helper.middle(s['reply']['check_instructions'] for s in row['samples'])
        operation_cost = {'numerator': row['raw_cost'], 'denominator': str(row['batch'])}
        assert row['cost_per_operation'] == operation_cost
        assert row['cost_per_query'] == (None if control else operation_cost)
        if control:
            assert row['harness_cost'] is None and row['adjusted_cost'] is None
        else:
            ctl = next(r for r in measured if r['benchmark'] == case+'.empty-harness' and r['batch'] == row['batch'])
            assert row['harness_cost'] == ctl['raw_cost']
            assert int(row['adjusted_cost']) == int(row['raw_cost'])-int(ctl['raw_cost'])
            costs.append({k: row[k] for k in ['program', 'stage', 'batch', 'raw_cost', 'whole_message_cost', 'page_fee_cost', 'postcheck_cost', 'request_payload_bytes', 'reply_payload_bytes']})
        differences = {k: [s['reply'][k] for s in row['samples']] for k in ['prelude_instructions', 'body_instructions', 'check_instructions']}
        differences.update({k: [s['endpoint'][k] for s in row['samples']] for k in ['instructions', 'pageAccessInstructions']})
        differences = {k: v for k, v in differences.items() if v[0] != v[1]}
        if differences:
            assert set(differences) == {'instructions'}
            assert abs(int(differences['instructions'][0])-int(differences['instructions'][1])) == 45
            assert sorted(s['endpoint_wire_request_bytes'] for s in row['samples']) == [2, 3]
            sample_differences.append({'benchmark': row['benchmark'], 'batch': row['batch'], 'differences': differences,
                'explanation': 'Fixture ID Wire varint crossed a byte boundary. Body, prelude, postcheck and page costs match exactly.'})
    assert checksum_items == 2*6*5*(1+10+100)
    for detail in details:
        assert len(detail['staging']) == 4
        fixture_ids = set()
        for saved in detail['staging']:
            helper.compare_capture(saved, traces, 'setup')
            covered.add(saved['endpoint']['tracePath'])
            fixture_ids.add(saved['reply']['fixture_id'])
        assert len(fixture_ids) == 4
    for row in blocked:
        assert row['sample_count'] == 0 and row['status'] == 'BLOCKED'
        for field in ['generated_ot_count', 'check_ot_count', 'base_ot_count', 'actual_ot_cost', 'raw_cost', 'whole_message_cost', 'sent_payload_bytes', 'received_payload_bytes', 'rounds']:
            assert row[field] is None
    noops = read(directory/'noop.json')
    assert len(noops) == 2
    for cap in noops:
        helper.compare_capture(cap, traces, 'noop')
        covered.add(cap['endpoint']['tracePath'])
    with (directory/'results.csv').open(newline='') as f:
        csv_rows = list(csv.DictReader(f))
    assert len(csv_rows) == len(rows)
    for csv_row, row in zip(csv_rows, rows):
        for key in ['benchmark', 'status', 'raw_cost', 'whole_message_cost', 'page_fee_cost']:
            if key in row:
                assert csv_row[key] == ('' if row[key] is None else str(row[key]))
    return {'status': 'PASS', 'results_sha256': sha(result_bytes), 'populations': 90,
        'measured_rows_including_controls': 180, 'blocked_protocol_rows': 36, 'samples_per_row': 2,
        'native_checksum_items_compared': checksum_items, 'sample_differences': sample_differences,
        'csv_rows_checked': len(csv_rows), 'costs': costs}, covered


def regression_audit():
    directory = ORIGINAL/'algorithm-regression'
    result = read(directory/'results.json')
    prior_dir = ROOT/'playground/gc-20261031/round5-four-aes-001/selected-results'
    prior = read(prior_dir/'results.json')
    assert result['status'] == prior['status'] == 'PASS'
    current_rows = [r for r in result['rows'] if r['status'] == 'MEASURED']
    prior_rows = [r for r in prior['rows'] if r['status'] == 'MEASURED']
    key = lambda r: (r['benchmark'], r['batch'], r['prg_bytes'])
    current = {key(r): r for r in current_rows}
    old = {key(r): r for r in prior_rows}
    assert set(current) == set(old) and len(current) == 182
    for k, row in current.items():
        assert row['artifact_hash'] == old[k]['artifact_hash']
        for field in ['raw_cost', 'whole_message_cost', 'page_fee_cost']:
            assert row[field] == old[k][field], (k, field)
    return {'status': 'PASS', 'function_populations': 91, 'measured_rows_including_controls': 182,
        'same_saved_artifact': read(directory/'artifact.json')['wasmSha256'],
        'raw_whole_page_fields_identical': True, 'current_results_sha256': sha((directory/'results.json').read_bytes()),
        'prior_results_sha256': sha((prior_dir/'results.json').read_bytes()),
        'scope': 'Read-only equality of complete saved 91-population regression rows to earlier same-artifact run; not a fresh build of prior algorithms.'}


def ot_reference_audit():
    retained = ROOT/'crypto/research/experiments/2026-10-31-garbled-circuit/ot-reference/reproduction-wasi-build-receipt.json'
    build = read(retained)
    assert build['target'] == 'wasi'
    if Path(build['binary']).exists():
        assert sha(Path(build['binary']).read_bytes()) == build['sha256']
        assert Path(build['binary']).stat().st_size == build['bytes']
    rows = []
    for count, fuel in [(8, 1449215057), (80, 1454553118), (800, 1488124455), (8000, 1847012823)]:
        directory = ORIGINAL/'ot-reference-repeat'/f'chosen-{count}'
        receipt = read(directory/'receipt.json')
        values = [json.loads(line) for line in (directory/'stdout.jsonl').read_text().splitlines()]
        assert len(values) == 1
        value = values[0]
        assert receipt['passed'] and receipt['error'] is None and receipt['ic_instruction_count'] is None
        assert receipt['wasm_sha256'] == build['sha256'] and receipt['wasm_bytes'] == build['bytes']
        assert receipt['wasmtime_python_version'] == '50.0.1'
        assert all(row['module'] == 'wasi_snapshot_preview1' for row in receipt['imports'])
        assert receipt['selected_logical_count'] == count and receipt['selected_control'] is None
        assert receipt['wasmtime_fuel_consumed'] == fuel
        assert value['ok'] and value['kind'] == 'chosen-message'
        assert value['logical_ots'] == value['checked_outputs'] == count
        assert value['base_ots'] == 128 and value['internal_ots'] == 128*((count+64+127)//128)
        assert value['chosen_mask_payload_bytes'] == 32*count
        assert value['sender_transport_bytes']+value['receiver_transport_bytes'] == value['total_transport_bytes']
        rows.append({'logical_ots': count, 'wasmtime_fuel_consumed': fuel, 'checked_outputs': count,
            'receipt_sha256': sha((directory/'receipt.json').read_bytes()), 'stdout_sha256': sha((directory/'stdout.jsonl').read_bytes()),
            'final_linear_memory_pages': receipt['final_linear_memory_pages'], 'transport_bytes': value['total_transport_bytes']})
    for control, fuel in [('base128', 1428860180), ('noop', 24988)]:
        directory = ORIGINAL/'ot-reference-repeat'/control
        receipt = read(directory/'receipt.json')
        values = [json.loads(line) for line in (directory/'stdout.jsonl').read_text().splitlines()]
        assert len(values) == 1
        value = values[0]
        assert receipt['passed'] and receipt['error'] is None and receipt['ic_instruction_count'] is None
        assert receipt['wasm_sha256'] == build['sha256'] and receipt['wasm_bytes'] == build['bytes']
        assert receipt['wasmtime_python_version'] == '50.0.1'
        assert all(row['module'] == 'wasi_snapshot_preview1' for row in receipt['imports'])
        assert receipt['selected_logical_count'] is None and receipt['selected_control'] == control
        assert receipt['wasmtime_fuel_consumed'] == fuel and value['ok']
        assert value['kind'] == ('base-ot-control' if control == 'base128' else 'noop-control')
        if control == 'base128':
            assert value['base_ots'] == value['checked_outputs'] == 128 and value['transport_bytes'] == 4236
        rows.append({'control': control, 'wasmtime_fuel_consumed': fuel,
            'receipt_sha256': sha((directory/'receipt.json').read_bytes()), 'stdout_sha256': sha((directory/'stdout.jsonl').read_bytes()),
            'final_linear_memory_pages': receipt['final_linear_memory_pages'],
            'checked_outputs': 128 if control == 'base128' else 0,
            'transport_bytes': value.get('transport_bytes', 0)})
    return {'status': 'PASS', 'role': 'standalone-Wasm32-WASI-reference-only', 'ic_instruction_count': None,
        'wasm_sha256': build['sha256'], 'wasm_bytes': build['bytes'], 'reproduction_build_receipt_sha256': sha(retained.read_bytes()),
        'rows': rows, 'scope': 'These receipts rerun the retained reproduction module, not the distinct original a47b57b2 module. Fuel remains a standalone whole-process unit; no IC adapter or protocol is qualified.'}


def reuse_change_audit(artifact):
    baseline_path = REVIEW/'actual-audit.json'
    baseline_bytes = baseline_path.read_bytes()
    assert sha(baseline_bytes) == '6377fef22ad19fc11f7d5c24fc6df374beba47fbbafa33164034638e19dd83c7'
    baseline = json.loads(baseline_bytes)
    assert baseline['status'] == 'PASS'
    original_script = REVIEW/'audit_actual.py'
    assert sha(original_script.read_bytes()) == baseline['audit_script_sha256']
    old_receipt = read(ORIGINAL/'native-reference-receipt.json')
    new_receipt = read(BASE/'native-reference-receipt.json')
    fixture_path = 'crypto/bench/private-los/canister/src/fixture.rs'
    assert set(old_receipt['source_sha256']) == set(new_receipt['source_sha256'])
    changed = [p for p in old_receipt['source_sha256'] if old_receipt['source_sha256'][p] != new_receipt['source_sha256'][p]]
    assert changed == [fixture_path]
    assert (ORIGINAL/'native-reference.json').read_bytes() == (BASE/'native-reference.json').read_bytes()
    old_binary_gzip = ORIGINAL/'original-native-reference-binary.gz'
    assert sha(gzip.decompress(old_binary_gzip.read_bytes())) == old_receipt['binary_sha256']
    patch_dir = ORIGINAL/'reuse-workspace'
    before, after = (patch_dir/'fixture.before.rs').read_bytes(), (patch_dir/'fixture.rs').read_bytes()
    assert sha(before) == old_receipt['source_sha256'][fixture_path]
    assert sha(after) == new_receipt['source_sha256'][fixture_path] == sha((ROOT/fixture_path).read_bytes())
    assert sha((patch_dir/'reuse-workspace.patch').read_bytes()) == read(patch_dir/'receipt.json')['patch_sha256']
    old_manifest_path = Path(read(ORIGINAL/'selected-results/artifact.json')['manifestPath'])
    new_manifest_path = Path(read(BASE/'selected-results/artifact.json')['manifestPath'])
    old_sources = {r['path']: (r['bytes'], r['sha256']) for r in read(old_manifest_path)['sources']}
    new_sources = {r['path']: (r['bytes'], r['sha256']) for r in read(new_manifest_path)['sources']}
    assert set(old_sources) == set(new_sources)
    archive_changed = [p for p in old_sources if old_sources[p] != new_sources[p]]
    assert archive_changed == [str(ROOT/fixture_path)]
    assert baseline['primary']['artifact']['sdk_source_closure_sha256'] == artifact['sdk_source_closure_sha256']
    assert baseline['primary']['artifact']['generated_programs']['sha256'] == artifact['generated_programs']['sha256']
    current_result = read(BASE/'selected-results/results.json')
    previous_result = read(ORIGINAL/'selected-results/results.json')
    current_rows = {(r['benchmark'], r['batch']): r for r in current_result['rows'] if r['status'] == 'MEASURED'}
    previous_rows = {(r['benchmark'], r['batch']): r for r in previous_result['rows'] if r['status'] == 'MEASURED'}
    assert set(current_rows) == set(previous_rows) and len(current_rows) == 180
    comparisons = []
    for key, current in current_rows.items():
        previous = previous_rows[key]
        for field in ['declared_alice_bits', 'declared_bob_bits', 'live_alice_bits', 'live_bob_bits', 'logical_ot_count', 'and_count_per_query', 'xor_count_per_query', 'and_depth', 'query_count', 'request_payload_bytes', 'reply_payload_bytes', 'request_framing_bytes', 'reply_framing_bytes', 'suite_id']:
            assert current[field] == previous[field], (key, field)
        assert [s['reply']['checksums'] for s in current['samples']] == [s['reply']['checksums'] for s in previous['samples']]
        if not current['benchmark'].endswith('.empty-harness'):
            comparisons.append({'benchmark': key[0], 'batch': key[1],
                'baseline': {k: previous[k] for k in ['raw_cost', 'whole_message_cost', 'page_fee_cost', 'heap_capacity_bytes']},
                'workspace_reuse': {k: current[k] for k in ['raw_cost', 'whole_message_cost', 'page_fee_cost', 'heap_capacity_bytes']},
                'raw_delta': str(int(current['raw_cost'])-int(previous['raw_cost'])),
                'whole_delta': str(int(current['whole_message_cost'])-int(previous['whole_message_cost'])),
                'page_delta': str(int(current['page_fee_cost'])-int(previous['page_fee_cost']))})
    assert len(comparisons) == 90
    return {'status': 'PASS', 'role': 'sequential-fixture-workspace-reuse-only',
        'baseline_audit_sha256': sha(baseline_bytes), 'baseline_audit_frozen': True,
        'baseline_results_sha256': baseline['primary']['results_sha256'],
        'baseline_wasm_sha256': baseline['primary']['artifact']['wasm_sha256'],
        'native_reference_bytes_identical': True, 'compiled_program_bytes_identical': True,
        'sdk_source_closure_identical': True, 'changed_source_paths': changed,
        'fixture_before_sha256': sha(before), 'fixture_after_sha256': sha(after),
        'preserved_baseline_native_binary_sha256': old_receipt['binary_sha256'],
        'preserved_baseline_native_binary_gzip_sha256': sha(old_binary_gzip.read_bytes()),
        'matched_populations': 90, 'per_query_bytes_counts_and_outputs_identical': True,
        'comparisons': comparisons,
        'source_review': 'Exclusive synchronous Alice/Bob scratch borrows stay within one static Program. Existing before/after wipe paths remain unchanged. Every query retains independent random material, pairs, active labels, output mapping, request/reply and input identities. Probes retain per-case typed scratch. All gates, postchecks and per-call wipes still execute; only workspace allocation multiplicity changes.'}


def complete_audit(artifact, native, structural=True):
    helper, helper_receipt = evidence_helpers()
    primary_dir = BASE/'selected-results'
    session = helper.audit_session(primary_dir)
    traces, summary = helper.audit_traces(primary_dir, artifact['wasm_sha256'])
    probes, covered = probes_audit(primary_dir, artifact, native, traces, helper, False)
    rows, row_covered = row_audit(primary_dir, artifact, native, traces, helper)
    covered |= row_covered
    assert covered == set(traces)
    assert summary['trace_count'] == 770
    host = read(primary_dir/'host-receipt.json')
    assert host['reference']['sha256'] == native['reference_sha256'] and host['source']['sdk_commit'] == SDK
    assert host['pocket_ic_sha256'] == PINNED_PIC
    assert host['options']['samples'] == 2 and host['options']['batches'] == [1, 10, 100]
    charge_rules = summary['charge_rule_source_hashes']
    established = read(ROOT/'crypto/research/experiments/2026-10-31-garbled-circuit/review/source-identities.json')['ic_source_review']['files']
    for row in established:
        assert charge_rules[row['path']] == row['sha256']
        assert sha((Path('/srv/shared/ic')/row['path']).read_bytes()) == row['sha256']
    result = {'schema': 'private-los-independent-actual-audit-v1', 'status': 'PASS',
        'audit_script_sha256': sha(Path(__file__).read_bytes()), 'helper': helper_receipt,
        'method': 'Read-only immutable archive/native cryptographic oracle/target byte/complete IC ledger/row audit; no Cargo or IC calls.',
        'native': native, 'primary': {**rows, 'artifact': artifact, 'session': session, 'traces': summary, 'probes': probes},
        'workspace_reuse': reuse_change_audit(artifact),
        'algorithm_regression': regression_audit(),
        'ot_reference_repeat': ot_reference_audit(),
        'limits': ['Circuit functions only; actual IC OT and complete private protocol remain blocked.',
            'Two instruction samples do not qualify wall-time or peak-live-heap metrics.',
            'Honest garbling only; no malicious-GC or external input-binding security claim.',
            'Standalone OT Wasm32 fuel is a separate unit and never converted to IC instructions.']}
    if structural:
        counter_dir = BASE/'counter-checks'
        counter_features = sorted([*artifact['features'], 'instrumentation'])
        counter_artifact, _, _ = artifact_audit(BASE/'counter-artifact', counter_dir, counter_features)
        counter_session = helper.audit_session(counter_dir)
        counter_traces, counter_summary = helper.audit_traces(counter_dir, counter_artifact['wasm_sha256'])
        counter_probes, counter_covered = probes_audit(counter_dir, counter_artifact, native, counter_traces, helper, True)
        assert counter_covered == set(counter_traces) and counter_summary['trace_count'] == 48
        saved = read(counter_dir/'results.json')
        assert saved['status'] == 'PASS' and saved['performance_rows'] == []
        assert counter_artifact['wasm_sha256'] != artifact['wasm_sha256']
        assert counter_artifact['sdk_source_closure_sha256'] == artifact['sdk_source_closure_sha256']
        result['structural'] = {'status': 'PASS', 'role': 'instrumented-correctness-only', 'performance_rows': 0,
            'artifact': counter_artifact, 'session': counter_session, 'traces': counter_summary, 'probes': counter_probes,
            'results_sha256': sha((counter_dir/'results.json').read_bytes())}
    else:
        result['schema'] = 'private-los-independent-primary-audit-v1'
    return result


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--mode', choices=['native', 'primary', 'complete'], default='native')
    ap.add_argument('--out', type=Path, required=True)
    args = ap.parse_args()
    assert args.out.resolve().parent == REVIEW
    primary_features = ['aes-narrow', 'aes-simd', 'prg-query-batch', 'prg-simd', 'prg-xof4']
    artifact, source, sources = artifact_audit(BASE/'selected-artifact', BASE/'selected-results', primary_features)
    native = native_audit(artifact, source, sources)
    result = {'schema': 'private-los-independent-native-audit-v1', 'status': 'PASS', 'artifact': artifact, 'native': native,
        'audit_script_sha256': sha(Path(__file__).read_bytes()), 'method': 'Read-only saved evidence audit; no Cargo, SDK changes, IC calls or server ownership.'}
    if args.mode in ['primary', 'complete']:
        result = complete_audit(artifact, native, args.mode == 'complete')
    args.out.write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps({'status': result['status'], 'output': str(args.out), 'independent_records': native['independent_full_byte_records'], 'independent_geometry_pairs': sum(r['ordered_pairs_checked'] for r in native['geometry'])}))


if __name__ == '__main__':
    main()
