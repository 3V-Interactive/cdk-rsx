#!/usr/bin/env python3
"""Build a matched sequence pair; restore the sole runtime override on every exit."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
variant, = sys.argv[1:]
assert variant in ['baseline', 'object-only']
source = ROOT / 'ver1/crates/cdk-rsx-store/src/codec/principal.rs'
original = source.read_bytes()
declaration = b'    const OBJECT_SIZE: Option<usize> = Some(Self::MAX_SIZE);\n'
assert original.count(declaration) == 1
result = {'variant': variant, 'source_sha256': hashlib.sha256(original).hexdigest()}
try:
    if variant == 'baseline':
        # Use exactly the baseline runtime source, including its original comment.
        baseline = subprocess.check_output(['git', 'show', '28a1d8dcd7bceddf49a771ad3f322eb59994a35c:ver1/crates/cdk-rsx-store/src/codec/principal.rs'], cwd=ROOT)
        assert baseline == original.replace(b'    // Direct object projection is independent of canonical collection packing.\n' + declaration, b'')
        source.write_bytes(baseline)
    completed = subprocess.run(['bash', str(HERE / 'build.sh'), 'sequence-' + variant], cwd=ROOT)
    result['exit_code'] = completed.returncode
finally:
    source.write_bytes(original)
    assert source.read_bytes() == original
    result['source_restored'] = True
    out = HERE / 'evidence' / ('sequence-' + variant)
    out.mkdir(exist_ok=True)
    (out / 'source-restore.json').write_text(json.dumps(result, indent=2) + '\n')
assert result['exit_code'] == 0
