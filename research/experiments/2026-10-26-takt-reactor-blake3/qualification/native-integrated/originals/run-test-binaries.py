#!/usr/bin/env python3
import hashlib
import json
from pathlib import Path
import subprocess
import sys
rows = json.loads(Path(sys.argv[1]).read_text())
for row in rows:
    path = Path(row['path'])
    assert hashlib.sha256(path.read_bytes()).hexdigest() == row['sha256']
    print('Running tests/' + row['test_target'] + '.rs (' + str(path) + ')', flush=True)
    result = subprocess.run([str(path)], cwd=row['cwd'])
    if result.returncode:
        sys.exit(result.returncode)
