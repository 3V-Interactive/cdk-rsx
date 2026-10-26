#!/usr/bin/env python3
"""Audit retained staged SHA records; preserve whole/body/pages as separate counters."""
import argparse, csv, gzip, hashlib, json, pathlib

ROOT = pathlib.Path('/srv/shared/code/newstack')
MASK = (1 << 64) - 1
PIC = '6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6'
CATALOG = 'bc0db6fdf63d0a2e237f57f7505f845d83e23f203eaaffbcb498be3142b34229'
sha = lambda b: hashlib.sha256(b).hexdigest()
read = lambda p: json.loads(pathlib.Path(p).read_text())
rol = lambda x: ((x << 7) | (x >> 57)) & MASK

def fill(seed, length):
    out = bytearray()
    for _ in range(length):
        seed = (seed ^ (seed << 13)) & MASK
        seed ^= seed >> 7
        seed = (seed ^ (seed << 17)) & MASK
        out.append(seed & 255)
    return bytes(out)

def inputs(row):
    case = row['case_id']
    for index in range(row['batch']):
        seed = (int(row['seed']) + (index if row['distinct'] else 0)) & MASK
        if '-cert-' not in case:
            yield fill(seed, row['message_len'])
            continue
        shape = case.split('-cert-')[1].split('-')[0]
        domain = {'empty': b'ic-hashtree-empty', 'fork': b'ic-hashtree-fork',
                  'labeled': b'ic-hashtree-labeled', 'leaf32': b'ic-hashtree-leaf'}[shape]
        rest = b'' if shape == 'empty' else fill(seed, 64 if shape == 'fork' else 32)
        if shape == 'labeled': rest = b'rechain' + rest
        yield bytes([len(domain)]) + domain + rest

def ledger(endpoint, module, traces):
    path = endpoint['tracePath']
    if path in traces: return
    raw = pathlib.Path(path).read_bytes()
    t = json.loads(gzip.decompress(raw))
    assert not t['truncated'] and t['dropped_executions'] == '0'
    assert t['dropped_instructions'] == '0' and not t['dropped_instructions_incomplete']
    assert t['server_binary_hash'] == PIC
    e = [e for e in t['executions'] if 'update' in e['api_type'].lower()]
    assert len(e) == 1
    e = e[0]
    assert e['module_hash'] == module and e['instructions'] == endpoint['instructions']
    assert e['page_access_instructions'] == endpoint['heapPageInstructions']
    assert e['attempt']['status'] == 'completed' and e['disposition']['state'] == 'committed'
    assert e['outcome'] == 'reply' and not e['detail_truncated']
    a = e['attempt']
    assert a['instructions_available'] and a['memory_details_available']
    assert not a['slice_details_truncated'] and a['total_round_instructions'] == e['instructions']
    assert sum(int(s['instructions']) for s in a['slices']) == int(e['instructions'])
    assert e['stable_memory_size'] == '0' and e['stable_accessed_pages'] == [] and e['stable_dirty_pages'] == []
    regions = lambda r: sum(int(b) - int(a) for a, b in r)
    accessed, dirty = regions(e['accessed_pages']), regions(e['dirty_pages'])
    assert int(e['page_access_instructions']) == 80000 * (accessed + dirty)
    traces[path] = dict(trace=path, sha256=sha(raw), method=e['function'], whole=e['instructions'],
                        pages=e['page_access_instructions'], accessed=accessed, dirty=dirty)

def reply(value, row, setup, control=False, checksum=None):
    assert value['ok'] and value['error'] == ''
    assert value['fixture_id'] == setup['fixture_id'] and value['batch'] == row['batch']
    assert value['group_len'] == setup['group_len'] == row['batch']
    assert value['iterations'] == 1 and len(value['checksums']) == 1
    folded = 0x6a09e667f3bcc909
    for item in value['checksums']: folded = rol(folded) ^ int(item)
    assert folded == int(value['checksum'])
    assert int(value['end_counter']) - int(value['entry_counter']) == sum(
        int(value[k]) for k in ['prelude_instructions', 'body_instructions', 'check_instructions'])
    assert int(value['warmup_instructions']) <= int(value['prelude_instructions'])
    if control: assert int(value['checksums'][0]) == int(value['first_iteration'])
    elif checksum is not None: assert int(value['checksums'][0]) == checksum

def audit(directory, traces):
    p = pathlib.Path(directory)
    result = read(p / 'results.json'); assert result['status'] == 'PASS'
    module = read(p / 'artifact.json')['wasmSha256']
    session = read(p / 'session/receipt.json'); closed = read(p / 'session/shutdown.json')
    assert session['binarySha256'] == PIC and session['catalogSha256'] == CATALOG
    assert session['binaryStorage']['kind'] == 'immutable-hardlink'
    assert closed['exitCode'] == 0 and closed['signal'] is None and closed['temporaryDirectoryRemoved']
    assert not pathlib.Path('/proc/' + str(closed['serverPid'])).exists()
    noop = read(p / 'noop.json'); assert noop['ok']; ledger(noop['endpoint'], module, traces)
    rows, sample_count, operations, observed = [], 0, 0, 0
    for item in result['results']:
        row = item['row']; assert item['status'] == 'measured'
        setup = item['setup']; assert setup['ok'] and setup['reply']['ok']
        assert setup['reply']['group_len'] == setup['reply']['batch'] == row['batch']
        ledger(setup['endpoint'], module, traces)
        control = item['control']; assert control['ok']
        reply(control['reply'], row, setup['reply'], control=True); ledger(control['endpoint'], module, traces)
        assert item['footprintBefore']['active_fixtures'] == 0
        assert item['footprintStaged']['active_fixtures'] == 1
        assert item['footprintCleared']['active_fixtures'] == 0
        # Full outputs remain inside the case and are compared after timing to
        # RustCrypto. This extra independent host check binds every returned
        # checksum to the exact deterministic message corpus, not only lengths.
        checksum = None; actual_bytes = None
        if '-compress-' not in row['case_id']:
            checksum, actual_bytes = 0, 0
            for message in inputs(row):
                digest = hashlib.sha256(message).digest()
                checksum = rol(checksum) ^ int.from_bytes(digest[:8], 'little')
                actual_bytes += len(message)
        samples = []
        for sample in item['samples']:
            assert sample['ok']; reply(sample['reply'], row, setup['reply'], checksum=checksum)
            ledger(sample['endpoint'], module, traces)
            samples.append(dict(sample=sample['sample'], whole=sample['endpoint']['instructions'],
                                body=sample['reply']['body_instructions'], pages=sample['endpoint']['heapPageInstructions']))
            sample_count += 1; operations += row['batch']; observed += row['batch']
        rows.append(dict(**row, actual_input_bytes=actual_bytes, samples=samples))
    return dict(directory=str(p), module=module, status='PASS', rows=rows,
                timed_calls=sample_count, logical_operations=operations, full_outputs_checked=observed,
                results_sha256=sha((p/'results.json').read_bytes()), host_sha256=sha((p/'host-receipt.json').read_bytes()),
                session_sha256=sha((p/'session/receipt.json').read_bytes()),
                closed_server_pid=closed['serverPid'], shutdown_sha256=sha((p/'session/shutdown.json').read_bytes()),
                output_scope='Every full32B output checked inside canister against independent RustCrypto; host separately reconstructs complete-message hashlib checksum. Raw compression full states checked against RustCrypto in case; no raw state bytes returned.')

if __name__ == '__main__':
    ap = argparse.ArgumentParser(); ap.add_argument('--out', required=True); ap.add_argument('directories', nargs='+')
    args = ap.parse_args(); output = pathlib.Path(args.out); assert not output.exists()
    traces = {}; data = [audit(p, traces) for p in args.directories]
    output.write_text(json.dumps(dict(status='PASS', datasets=data, traces=list(traces.values()),
        trace_count=len(traces), timed_calls=sum(d['timed_calls'] for d in data),
        logical_operations=sum(d['logical_operations'] for d in data),
        scope='STAGED metadata fixture preparation separate from measured full cohort. All whole/body/pages are raw; no loop, page or setup subtraction. Profile-origin/source completeness is audited separately.'), indent=2)+'\n')
    print(json.dumps(dict(status='PASS', datasets=len(data), traces=len(traces), output=str(output))))
