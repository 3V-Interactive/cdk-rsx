#!/usr/bin/env python3
import hashlib
import json
from pathlib import Path
import subprocess
import sys
rows = json.loads(Path(sys.argv[1]).read_text())
results = []
for row in rows:
    path = Path(row['path'])
    assert hashlib.sha256(path.read_bytes()).hexdigest() == row['sha256']
    print('Running tests/' + row['test_target'] + '.rs (' + str(path) + ')', flush=True)
    result = subprocess.run([str(path), '--test-threads=4'], cwd=row['cwd'])
    results.append({'test_target': row['test_target'], 'command': [str(path), '--test-threads=4'], 'cwd': row['cwd'], 'exit_code': result.returncode, 'sha256': row['sha256']})
output = Path(sys.argv[2])
output.write_text(json.dumps(results, indent=2) + '\n')
print(json.dumps({'test_binary_results': results}, indent=2), flush=True)
sys.exit(101 if any(row['exit_code'] for row in results) else 0)
