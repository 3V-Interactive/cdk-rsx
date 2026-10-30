#!/usr/bin/env python3
"""Read-only independent audit of the frozen typed-orders v2 capture."""
import collections
import gzip
import hashlib
import json
from pathlib import Path
import struct
import sys

ROOT = Path('/srv/shared/code/newstack')
APP = ROOT / 'playground/tripwire-typed-20261029/apps'
HERE = APP / 'bench/protocols/tripwire-nested-lists'
CAPTURE = Path('/dev/shm/tripwire-typed-20261029/results-v2')
SERVER = '6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6'
OUT = ROOT / 'research/experiments/2026-10-29-tripwire-typed/reviews/typed-results-v2-review.json'


def require(value, message):
    if not value:
        raise AssertionError(message)


def read(path):
    return json.loads(Path(path).read_bytes())


def sha(data):
    return hashlib.sha256(data).hexdigest()


def fingerprint(data):
    return {'bytes': len(data), 'sha256': sha(data)}


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':'))


def evaluate(test):
    i = test['input']
    result = dict(accepted=not test['reject'], code=2 if test['reject'] else 0,
                  request_id=str(i['request_id']), count=0, total='0', selected_sku='0',
                  digest='0', units='0')
    if test['reject']:
        return result
    hashed = bytearray()
    def integer(value, width):
        hashed.extend(int(value).to_bytes(width, 'little'))
    def field(value):
        integer(len(value), 4)
        hashed.extend(value)
    integer(i['address']['postal_code'], 4)
    field(i['address']['city'].encode())
    field(i['address']['street'].encode())
    total = units = 0
    for item in i['items']:
        line = int(item['quantity']) * int(item['unit_price'])
        total += line + (line // 20 if item['taxable'] else 0)
        units += int(item['quantity'])
        integer(item['sku'], 8)
        integer(item['quantity'], 4)
        integer(item['unit_price'], 8)
        integer(item['taxable'], 1)
        field(item['label'].encode() if test['kind'] == 'variable' else b'')
        field(bytes(item['note']) if test['kind'] == 'variable' else b'')
    digest = 0xcbf29ce484222325
    for byte in hashed:
        digest = ((digest ^ byte) * 0x100000001b3) & ((1 << 64) - 1)
    result.update(count=len(i['items']), total=str(total), units=str(units), digest=str(digest),
                  selected_sku=str(i['items'][i['selected']]['sku']) if i['items'] else '0')
    return result


def apply(state, expected, report=None):
    if report is not None:
        for key, value in expected.items():
            if key != 'units':
                require(report[key] == value, f'business oracle {key}: {report[key]} != {value}')
        require(int(report['body_instructions']) > 0, 'body instruction counter')
    if expected['accepted']:
        state['revision'] += 1
        state['units'] += int(expected['units'])
        state['total'] += int(expected['total'])
        state['digest'] = int(expected['digest'])
    if report is not None:
        require(int(report['revision']) == state['revision'], 'revision/commit oracle')


def state_json(state):
    return {key: str(value) for key, value in state.items()}


def uleb(value):
    value = int(value)
    result = bytearray()
    while value >= 128:
        result.append((value & 127) | 128)
        value >>= 7
    result.append(value)
    return result


def flat_reply(codec, report):
    result = bytearray([int(report['accepted']), report['code']])
    for key, width in [('request_id', 8), ('count', 4), ('total', 8), ('selected_sku', 8),
                       ('digest', 8), ('revision', 8), ('body_instructions', 8)]:
        result.extend(int(report[key]).to_bytes(width, 'little') if codec == 'tripwire'
                      else uleb(report[key]))
    return bytes(result)


def ranges(items):
    result = []
    previous = -1
    for start, end in items:
        start, end = int(start), int(end)
        require(0 <= start < end and previous <= start, 'disjoint ordered page ranges')
        result.append((start, end))
        previous = end
    return result


def aggregate(events):
    grouped = {}
    for event in events:
        key = (event['rule_id'], event['unit'], event['kind'])
        value = grouped.setdefault(key, [0, 0, 0])
        value[0] += 1
        value[1] += int(event['amount'])
        value[2] += int(event['nominal_cycles'] or 0)
    return grouped


def captured_totals(items):
    return {(v['rule_id'], v['unit'], v['kind']):
            [int(v['events']), int(v['amount']), int(v['nominal_cycles'])] for v in items}


def statistics(values):
    values = [int(v) for v in values]
    return dict(samples=len(values), total=str(sum(values)), min=str(min(values)),
                max=str(max(values)), meanNumerator=str(sum(values)), meanDenominator=len(values))


def main():
    result = read(CAPTURE / 'result.json')
    require(result['status'] == 'PASS' and result['serverSha256'] == SERVER, 'run/server identity')
    rows = result['rows']
    require(len(rows) == result['recordedPhysicalUpdates'] == 256, '256 timed updates')
    require(result['warmupPhysicalUpdates'] == 2 and len(result['qualification']) == 27, 'probe counts')
    require(rows == [json.loads(v) for v in (CAPTURE / 'rows.ndjson').read_text().splitlines()], 'ndjson result equality')
    require(result['qualification'] == read(CAPTURE / 'qualification.json'), 'qualification result equality')
    host_sources = read(CAPTURE / 'sources.json')
    for relative, receipt in host_sources.items():
        require(fingerprint((HERE / relative).read_bytes()) == receipt, f'host source {relative}')
    packet_receipt = read(CAPTURE / 'packets.receipt.json')
    packet_bytes = Path(packet_receipt['path']).read_bytes()
    require(fingerprint(packet_bytes) == {k: packet_receipt[k] for k in ['bytes', 'sha256']}, 'native packet hash')
    fixtures = json.loads(packet_bytes)
    require(len(fixtures['cases']) == 160 and len(fixtures['malformed']) == 17, 'native fixture cases')
    cases = {(v['kind'], 'reject' if v['reject'] else 'full', v['count'], v['repetition']): v
             for v in fixtures['cases']}
    require(len(cases) == 160, 'unique fixture cases')
    artifacts = read(CAPTURE / 'artifacts.json')
    for codec, artifact in artifacts.items():
        require(fingerprint(Path(artifact['manifestPath']).read_bytes()) == artifact['manifest'], 'manifest identity')
        manifest = read(artifact['manifestPath'])
        require(manifest['commit'] == artifact['commit'], 'source commit')
    session = read(CAPTURE / 'session/receipt.json')
    shutdown = read(CAPTURE / 'session/shutdown.json')
    require(session['binarySha256'] == session['binaryStorage']['sha256'] == SERVER, 'actual server receipt')
    require(sha(Path(session['binaryPath']).read_bytes()) == SERVER, 'actual server binary hash')
    require(sha((CAPTURE / 'session/computation-catalog.json').read_bytes()) == session['catalogSha256'], 'server catalog hash')
    require(shutdown['serverPid'] == session['serverPid'] and shutdown['exitCode'] == 0
            and shutdown['signal'] is None and shutdown['temporaryDirectoryRemoved'], 'owned server shutdown')
    require(not Path(shutdown['temporaryDirectory']).exists(), 'temporary directory removed')
    states = {c: dict(revision=0, units=0, total=0, digest=0) for c in artifacts}
    for warmup in read(CAPTURE / 'warmup.json'):
        require(warmup['included'] is False, 'warmup excluded')
        require(fingerprint(bytes.fromhex(fixtures['warmup'][warmup['codec'] + '_hex'])) == warmup['request'], 'warmup packet hash')
        apply(states[warmup['codec']], evaluate(fixtures['warmup']))
    raw_bytes_total = gzip_bytes_total = 0
    raw_index = []
    configurations = rules_digest = None
    measured_groups = collections.defaultdict(list)
    for index, row in enumerate(rows):
        label = f"{row['kind']}-{row['profile']}-n{row['count']}-r{row['repetition']}-{row['codec']}"
        codec = row['codec']
        test = cases[(row['kind'], row['profile'], row['count'], row['repetition'])]
        require(row['method'] == test['method'], f'{label} method')
        expected = evaluate(test)
        require(expected == row['expected'], f'{label} saved expected vs independent oracle')
        apply(states[codec], expected, row['report'])
        require(fingerprint(bytes.fromhex(test[codec + '_hex'])) == row['request'], f'{label} request hash')
        require(fingerprint(flat_reply(codec, row['report'])) == row['reply'], f'{label} flat reply hash')
        require(row['requestBytes'] == row['request']['bytes'] and row['replyBytes'] == row['reply']['bytes'], 'byte summary')
        trace_path = Path(row['tracePath'])
        require(trace_path == CAPTURE / 'traces' / label / 'trace.json.gz', 'exact trace path')
        compressed = trace_path.read_bytes()
        raw = gzip.decompress(compressed)
        receipt = read(trace_path.with_name('receipt.json'))
        require(fingerprint(raw) == row['rawTrace'], f'{label} row raw trace hash')
        require(len(raw) == receipt['rawBytes'] and sha(raw) == receipt['rawSha256'], 'receipt raw trace hash')
        require(len(compressed) == receipt['gzipBytes'] and sha(compressed) == receipt['gzipSha256'], 'receipt gzip hash')
        require(receipt['label'] == label and receipt['callError'] is None and receipt['expectedCalls'] == 1, 'call receipt')
        raw_bytes_total += len(raw)
        gzip_bytes_total += len(compressed)
        trace = json.loads(raw)
        require(trace['format_version'] == 2 and trace['server_binary_hash'] == SERVER, 'raw trace/server version')
        for key in ['truncated', 'dropped_instructions_incomplete', 'runtime_costs_truncated',
                    'subnet_runtime_costs_truncated', 'runtime_cost_totals_incomplete', 'subnet_runtime_cost_totals_incomplete']:
            require(trace[key] is False, f'{label} complete {key}')
        require(int(trace['dropped_executions']) == int(trace['dropped_instructions']) == 0, 'no dropped trace data')
        require(len(trace['executions']) == len(trace['logical_executions']) == 1, 'one physical/logical execution')
        e = trace['executions'][0]
        require(e['api_type'] == 'update' and e['function'] == 'canister_update ' + test['method']
                and e['outcome'] == 'reply' and e['disposition']['state'] == 'committed', 'committed target endpoint')
        require(e['module_hash'] == artifacts[codec]['preparedWasm']['sha256']
                and e['module_hash_kind'] == 'installed_uncompressed_sha256', 'installed module identity')
        require(not e['detail_truncated'] and e['dirty_pages_tracked'] and e['stable_pages_tracked'], 'memory detail completeness')
        attempt = e['attempt']
        require(attempt['status'] == 'completed' and attempt['instructions_available'] and attempt['memory_details_available']
                and not attempt['slice_details_truncated'], 'complete attempt')
        require(len(attempt['slices']) == int(attempt['slice_count']) == 1, 'one completed slice')
        require(attempt['slices'][0]['event'] == 'finished' and attempt['slices'][0]['instructions'] == e['instructions']
                and attempt['total_round_instructions'] == e['instructions'], 'slice instruction equality')
        require(row['instructions'] == e['instructions'] and row['heapPageFees'] == e['page_access_instructions'], 'raw instruction summary')
        require(row['bodyInstructions'] == row['report']['body_instructions'] and int(row['bodyInstructions']) < int(e['instructions']), 'body instrumentation scope')
        accessed, dirty = ranges(e['accessed_pages']), ranges(e['dirty_pages'])
        stable_accessed, stable_dirty = ranges(e['stable_accessed_pages']), ranges(e['stable_dirty_pages'])
        require(not stable_accessed and not stable_dirty and int(e['stable_memory_size']) == 0, 'no stable memory')
        require(all(any(a <= d and end <= b for a, b in accessed) for d, end in dirty), 'dirty pages subset accessed')
        accessed_count, dirty_count = sum(b-a for a,b in accessed), sum(b-a for a,b in dirty)
        require(accessed_count == int(row['accessedHeapRegions']) and dirty_count == int(row['dirtyHeapRegions']), 'page ranges count')
        require((accessed_count + dirty_count) * 80000 == int(e['page_access_instructions']), 'page fee is included instruction component')
        require(max((b for _, b in accessed), default=0) <= int(e['wasm_memory_size']), '64 KiB regions inside heap')
        accounting = row['attemptAccounting']
        require(accounting['logicalCalls'] == accounting['physicalAttempts'] == accounting['committedAttempts'] == 1
                and accounting['abortedAttempts'] == accounting['abortedMemoryDetailsUnavailable'] == 0, 'attempt counts')
        require(accounting['totalInstructions'] == accounting['committedInstructions'] == e['instructions']
                and accounting['abortedInstructions'] == '0' and accounting['aborted'] == [], 'all attempts instruction accounting')
        require(accounting['knownPageInstructionCounters'] == accounting['committedPageInstructionCounters']
                == accounting['rangeQualifiedSummaryPageInstructions'] == e['page_access_instructions']
                and accounting['abortedPageInstructionCounters'] == '0', 'all attempts page accounting')
        require(aggregate(trace['runtime_costs']) == captured_totals(trace['runtime_cost_totals']), 'runtime event totals')
        require(aggregate(trace['subnet_runtime_costs']) == captured_totals(trace['subnet_runtime_cost_totals']), 'subnet event totals')
        require(len(trace['runtime_costs']) == 5 and len(trace['subnet_runtime_costs']) == 1, 'complete expected event set')
        config = canonical(trace['runtime_configurations'])
        rules = sha(canonical(trace['charge_rules']).encode())
        if configurations is None:
            configurations, rules_digest = config, rules
        require(config == configurations and rules == rules_digest, 'identical captured prices/configurations')
        conf, = trace['runtime_configurations'].values()
        require(conf['cost_schedule'] == 'Normal' and conf['subnet_size'] == conf['reference_subnet_size'] == '13'
                and conf['cycles.ten_update_instructions_execution_fee_wasm64'] == '20'
                and conf['cycles.update_message_execution_fee'] == '5000000'
                and conf['cycles.ingress_message_reception_fee'] == '1200000'
                and conf['cycles.ingress_byte_reception_fee'] == '2000', 'captured pricing model')
        cycle_events = [v for v in trace['runtime_costs'] if v['unit'] == 'cycles']
        net = sum(int(v['amount']) * (-1 if v['kind'] == 'refund' else 1) for v in cycle_events)
        ingress = [v for v in cycle_events if v['rule_id'] == 'ic.cycles.ingress.v1']
        execution = [v for v in cycle_events if v['rule_id'] == 'ic.cycles.execution.v1']
        require(len(ingress) == 1 and ingress[0]['kind'] == 'debit' and len(execution) == 2, 'ingress plus settled execution')
        require(sum(int(v['amount']) * (-1 if v['kind'] == 'refund' else 1) for v in execution)
                == 5000000 + 2 * int(e['instructions']), 'execution instruction pricing')
        for v in execution:
            require(v['details']['wasm_execution_mode'] == 'Wasm64' and v['details']['subnet_size'] == '13', 'actual Wasm64 execution')
        ingress_cycles = int(ingress[0]['amount'])
        require((ingress_cycles - 1200000) % 2000 == 0, 'signed ingress fee byte integral')
        signed_bytes = (ingress_cycles - 1200000) // 2000
        require(signed_bytes >= row['requestBytes'], 'signed envelope includes argument')
        before = read(trace_path.with_name('cycles-before.json'))['cycles']
        after = read(trace_path.with_name('cycles-after.json'))['cycles']
        require(isinstance(before, int) and isinstance(after, int), 'lossless JSON integer balances')
        require(before - after == net == int(row['cycleDebit']) == int(receipt['cycleDebit']), 'zero cycle residual')
        require(str(before) == receipt['beforeCycles'] and str(after) == receipt['afterCycles'], 'exact balance receipt')
        summary = receipt['summary']
        require(summary['instructionTotalsComplete'] and summary['memoryDetailsComplete'] and summary['observedExecutions'] == 1
                and summary['missingExecutionRows'] == 0, 'receipt completeness')
        require(summary['groups']['replicated']['instructions'] == e['instructions']
                and summary['groups']['replicated']['pageAccessInstructions'] == e['page_access_instructions'], 'receipt aggregate')
        extra = dict(cycleDebit=str(net), signedIngressBytes=str(signed_bytes),
                     instructionsWithoutPageCosts=str(int(e['instructions']) - int(e['page_access_instructions'])),
                     wasmHeapBytes=str(int(e['wasm_memory_size']) * int(trace['wasm_page_size'])))
        measured_groups[(row['kind'], row['profile'], row['count'], codec)].append((row, extra))
        raw_index.append(dict(label=label, rawSha256=sha(raw), gzipSha256=sha(compressed),
                              rawBytes=len(raw), gzipBytes=len(compressed), **extra))
    expected_order = []
    row_cursor = 0
    for kind_index, kind in enumerate(['fixed', 'variable']):
        for profile_index, profile in enumerate(['full', 'reject']):
            for count_index, count in enumerate([1, 8, 32, 128]):
                for repetition in range(8):
                    codecs = ['wire', 'tripwire'] if (kind_index+profile_index+count_index+repetition)%2 == 0 else ['tripwire', 'wire']
                    expected_order.append(dict(kind=kind, profile=profile, count=count, repetition=repetition, codecs=codecs))
                    for codec in codecs:
                        r = rows[row_cursor]
                        require((r['kind'], r['profile'], r['count'], r['repetition'], r['codec'])
                                == (kind, profile, count, repetition, codec), 'counterbalanced measurement order')
                        row_cursor += 1
    require(read(CAPTURE / 'order.json') == expected_order, 'saved counterbalanced order')
    for cohort in result['cohorts']:
        key = (cohort['kind'], cohort['profile'], cohort['count'], cohort['codec'])
        require(len(measured_groups[key]) == 8, 'eight repetitions per cohort')
        for field in ['instructions', 'bodyInstructions', 'heapPageFees', 'accessedHeapRegions', 'dirtyHeapRegions', 'requestBytes', 'replyBytes']:
            require(statistics(r[field] for r, _ in measured_groups[key]) == cohort[field], 'exact cohort statistics')
    require(len(result['cohorts']) == len(measured_groups) == 32, '32 unique cohorts')
    qualification = result['qualification']
    q_cursor = 0
    for codec in ['wire', 'tripwire']:
        for test in fixtures['cases']:
            if test['count'] != 0 or test['repetition'] != 0:
                continue
            q = qualification[q_cursor]
            require(q['codec'] == codec and q['name'] == test['name'] and q['status'] == 'PASS', 'zero-list probe identity')
            apply(states[codec], evaluate(test), q['report'])
            q_cursor += 1
        q = qualification[q_cursor]
        require(q['codec'] == codec and q['name'] == 'actual-caller-authorization' and q['status'] == 'PASS', 'actual wrong-caller probe')
        require(q['before'] == q['after'] == state_json(states[codec]), 'wrong caller leaves state unchanged')
        q_cursor += 1
    for test in fixtures['malformed']:
        q = qualification[q_cursor]
        require(q['codec'] == 'tripwire' and q['name'] == test['name'] and q['status'] == 'PASS', 'malformed probe identity')
        require(q['before'] == q['after'] == state_json(states['tripwire']), 'malformed input leaves state unchanged')
        if test['expected_code'] is None:
            require('Tripwire request rejected:' in q['trap'] and 'report' not in q, 'generated admission trap signature')
        else:
            report = q['report']
            require(report['accepted'] is False and report['code'] == test['expected_code']
                    and int(report['revision']) == states['tripwire']['revision'], 'domain/selected input refusal')
            require(all(int(report[k]) == 0 for k in ['count','total','selected_sku','digest']), 'no partial result on refusal')
        q_cursor += 1
    require(q_cursor == 27, 'all functional probes covered')
    require({c: state_json(s) for c,s in states.items()} == result['states'], 'final independent persisted state')
    comparisons = []
    for kind in ['fixed', 'variable']:
        for profile in ['full', 'reject']:
            for count in [1, 8, 32, 128]:
                pair = {}
                for codec in ['wire', 'tripwire']:
                    data = measured_groups[(kind,profile,count,codec)]
                    pair[codec] = {field: statistics((r if field in r else extra)[field] for r,extra in data)
                                   for field in ['instructions','heapPageFees','instructionsWithoutPageCosts','requestBytes','replyBytes','cycleDebit','signedIngressBytes','wasmHeapBytes']}
                w, t = pair['wire'], pair['tripwire']
                def pct(field):
                    return 100 * (int(t[field]['total']) - int(w[field]['total'])) / int(w[field]['total'])
                comparisons.append(dict(kind=kind,profile=profile,count=count,**pair,
                                        instructionChangePercent=pct('instructions'), cycleChangePercent=pct('cycleDebit'),
                                        instructionsWithoutPageCostsChangePercent=pct('instructionsWithoutPageCosts'),
                                        requestByteChangePercent=pct('requestBytes')))
    index_path = OUT.with_name('typed-results-v2-raw-index.json.gz')
    with index_path.open('wb') as stream:
        stream.write(gzip.compress((json.dumps(raw_index,indent=2)+'\n').encode(),mtime=0))
    report = dict(status='PASS', scope='Independent read-only audit; no new builds or executions.',
                  capture=str(CAPTURE), result=fingerprint((CAPTURE/'result.json').read_bytes()),
                  serverSha256=SERVER, sourceCommit=artifacts['wire']['commit'], sdkCommit='b8a844092dc47fa36fc7d3065d0a3fdb03d05c07',
                  timedUpdates=256, excludedWarmups=2, functionalProbes=27, rawTraceFiles=256,
                  rawTraceBytes=raw_bytes_total,gzipTraceBytes=gzip_bytes_total,rawTraceIndex=str(index_path.relative_to(ROOT)),
                  hostSourcesChecked=len(host_sources), packetReceipt=packet_receipt,
                  instructionAndPageCountersComplete=True, physicalAttempts=256, committedAttempts=256, abortedAttempts=0,
                  cycleResidual=0, capturedPriceRulesSha256=rules_digest, finalStates=result['states'], comparisons=comparisons,
                  limitations=['One excluded warmup per separate codec image; eight counterbalanced calls per cohort, not eight independent server samples.',
                               'Whole-call instructions include page costs. Body counters are instrumented and omit admission/decode/reply/cleanup.',
                               'Tripwire request and fixed reply bytes exceed Wire for these inputs; cycle tradeoffs are reported separately.',
                               'Wrong-caller report code is enforced by frozen runner; its compact qualification receipt retains before/after state, not that report.',
                               'Initial pre-v2 run failed host snapshot prototype equality after timed calls; it remains separate and is not counted as full PASS.'])
    OUT.write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps({k:report[k] for k in ['status','timedUpdates','functionalProbes','rawTraceFiles','cycleResidual','rawTraceBytes','gzipTraceBytes']},indent=2))
    for row in comparisons:
        print(row['kind'],row['profile'],row['count'],
              f"I {row['instructionChangePercent']:+.4f}% cycles {row['cycleChangePercent']:+.4f}%",
              'bytes',row['wire']['requestBytes']['min'],row['tripwire']['requestBytes']['min'])


if __name__ == '__main__':
    main()
