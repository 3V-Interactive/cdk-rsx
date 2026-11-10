#!/usr/bin/env python3
"""Capture one bounded diagnostic round on an already populated PocketIC instance."""
import argparse
import base64
import binascii
import gzip
import hashlib
import json
from pathlib import Path
import time
import urllib.error
import urllib.request

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--server', required=True)
parser.add_argument('--instance', required=True, type=int)
parser.add_argument('--canister', required=True)
parser.add_argument('--output', required=True, type=Path)
parser.add_argument('--mode', choices=['on', 'off'], default='on')
parser.add_argument('--profile-count', type=int, default=2)
parser.add_argument('--round-millis', type=int, default=600)
args = parser.parse_args()
assert 1 <= args.profile_count <= 10000 and args.round_millis > 0
args.output.mkdir(parents=True, exist_ok=False)
text = args.canister.replace('-', '').upper()
principal = base64.b32decode(text + '=' * ((-len(text)) % 8))
assert principal[:4] == binascii.crc32(principal[4:]).to_bytes(4, 'big')
body = {'canister_id': base64.b64encode(principal[4:]).decode()}
instance = f'/instances/{args.instance}'


def request(method, path, value=None):
    data = None if value is None else json.dumps(value).encode()
    req = urllib.request.Request(args.server + path, data=data, method=method,
                                 headers={'Content-Type': 'application/json'})
    with urllib.request.urlopen(req, timeout=900) as response:
        return response.status, response.read()


def operation(method, path, value=None):
    status, raw = request(method, path, value)
    if status == 202:
        accepted = json.loads(raw)
        result = f"/read_graph/{accepted['state_label']}/{accepted['op_id']}"
        deadline = time.monotonic() + 900
        while time.monotonic() < deadline:
            try:
                status, raw = request('GET', result)
            except urllib.error.HTTPError as error:
                if error.code != 404:
                    raise
            else:
                if status == 200:
                    return raw
            time.sleep(.05)
        raise TimeoutError('Accepted operation was not resubmitted')
    assert status == 200, (status, raw)
    return raw


def save(name, value):
    (args.output / name).write_text(json.dumps(value, indent=2) + '\n')


started = time.monotonic()
before = json.loads(operation('GET', instance + '/read/get_time'))
receipt = {'server': args.server, 'instance': args.instance, 'canister': args.canister,
           'mode': args.mode, 'profile_count': args.profile_count,
           'round_millis': args.round_millis, 'before_time': before,
           'scope': 'One drainage round after a Heavy16 prefix; no additional ingress.'}
save('run.json', receipt)
# An open viewer can arm collection independently. Reset selection before this
# diagnostic window; preserve all already retained records.
operation('POST', instance + '/update/stop_memory_access_tracing', body)
operation('POST', instance + ('/update/start_instruction_profiling' if args.mode == 'on'
          else '/update/start_memory_access_tracing'),
          {**body, 'max_executions': args.profile_count} if args.mode == 'on' else body)
print('Capture armed', flush=True)
operation('POST', instance + '/update/set_time',
          {'nanos_since_epoch': before['nanos_since_epoch'] + args.round_millis * 1_000_000})
operation('POST', instance + '/update/tick', {})
print('Replica round completed', flush=True)
operation('POST', instance + '/update/stop_memory_access_tracing', body)
raw = operation('POST', instance + '/read/get_memory_access_trace', body)
compressed = gzip.compress(raw, mtime=0)
(args.output / 'trace.json.gz').write_bytes(compressed)
trace = json.loads(raw)
receipt.update(host_seconds=time.monotonic() - started,
               raw_bytes=len(raw), gzip_bytes=len(compressed),
               raw_sha256=hashlib.sha256(raw).hexdigest(),
               gzip_sha256=hashlib.sha256(compressed).hexdigest(),
               recorded_bytes=trace['recorded_bytes'],
               truncated=trace['truncated'], dropped_executions=trace['dropped_executions'])
save('run.json', receipt)
print(json.dumps(receipt), flush=True)
print(json.dumps([{'sequence': row['sequence_number'], 'function': row['function'],
                   'instructions': row['instructions'],
                   'profile': bool(row.get('instruction_profile'))}
                  for row in trace['executions']]), flush=True)
# Never clear a trace, delete the instance, or stop its externally owned server.
