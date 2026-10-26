#!/usr/bin/env python3
"""Log one exclusive native Cargo invocation with a private-target size guard."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import shutil
import subprocess
import sys
import threading
import time

OUT = Path(__file__).resolve().parent
name = sys.argv[1]
command = sys.argv[2:]
assert name and '/' not in name and command
log_path = OUT / (name + '.log')
record_path = OUT / (name + '.json')
assert not log_path.exists() and not record_path.exists()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
assert target == OUT.parent / 'native-integrated-target'
record = {'command': command, 'cwd': os.getcwd(), 'started_at': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'source_head_start': subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip(), 'target': str(target), 'profile': {key: os.environ.get(key) for key in ['CARGO_PROFILE_DEV_DEBUG', 'CARGO_PROFILE_TEST_DEBUG', 'CARGO_INCREMENTAL']}, 'cache_stop_threshold_bytes': 1_000_000_000, 'minimum_disk_free_bytes': 600 * 1024 * 1024, 'native_only': True, 'launcher_sha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(), 'physical_target_samples': []}
process = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, start_new_session=True)
stop = threading.Event()

def monitor():
    while not stop.is_set():
        if target.exists():
            size = int(subprocess.check_output(['du', '-s', '--block-size=1', str(target)], text=True).split()[0])
            free = shutil.disk_usage(target.parent).free
            record['physical_target_samples'].append({'at': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'bytes': size, 'disk_free_bytes': free})
            if size >= record['cache_stop_threshold_bytes'] or free < record['minimum_disk_free_bytes']:
                record['resource_stop'] = 'Private target approached 1.1GB ceiling or filesystem reserve; stop and coordinate before more Cargo work.'
                try:
                    os.killpg(process.pid, signal.SIGINT)
                except ProcessLookupError:
                    pass
                return
        stop.wait(0.5)

thread = threading.Thread(target=monitor, daemon=True)
thread.start()
with log_path.open('w') as output:
    for line in process.stdout:
        output.write(line)
        output.flush()
        sys.stdout.write(line)
        sys.stdout.flush()
record['exit_code'] = process.wait()
stop.set()
thread.join()
record['finished_at'] = datetime.datetime.now(datetime.timezone.utc).isoformat()
record['source_head_end'] = subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip()
record['log_sha256'] = hashlib.sha256(log_path.read_bytes()).hexdigest()
text = log_path.read_text()
record['test_result_lines'] = re.findall(r'^test result:.*$', text, re.MULTILINE)
record['test_executables'] = []
for value in re.findall(r'^\s*Running .*?\(([^)]+)\)\s*$', text, re.MULTILINE):
    executable = Path(value)
    if executable.is_file():
        record['test_executables'].append({'path': str(executable.resolve()), 'bytes': executable.stat().st_size, 'sha256': hashlib.sha256(executable.read_bytes()).hexdigest()})
record_path.write_text(json.dumps(record, indent=2) + '\n')
print(json.dumps({'receipt': str(record_path), 'exit_code': record['exit_code'], 'resource_stop': record.get('resource_stop'), 'test_result_lines': record['test_result_lines']}, indent=2))
sys.exit(record['exit_code'])
