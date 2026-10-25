#!/usr/bin/env python3
"""Prove the object capability is required by a compile-time layout assertion."""
import hashlib
import json
import os
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
source = ROOT / 'ver1/crates/cdk-rsx-store/src/codec/principal.rs'
original = source.read_bytes()
declaration = b'    const OBJECT_SIZE: Option<usize> = Some(Self::MAX_SIZE);\n'
assert original.count(declaration) == 1
command = ['cargo', 'test', '--offline', '--locked', '--manifest-path', 'ver1/Cargo.toml',
           '-p', 'cdk-rsx-store', '--all-features', '--test', 'principal_layout',
           '--no-run', '--target', os.environ['ICRUSTMEM_HOST_TARGET']]
result = {'command': command, 'removed_declaration': declaration.decode().strip(),
          'source_sha256': hashlib.sha256(original).hexdigest()}
try:
    source.write_bytes(original.replace(declaration, b''))
    negative = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (HERE / 'evidence/const-object-negative.log').write_bytes(negative.stdout)
    result['negative_exit_code'] = negative.returncode
finally:
    source.write_bytes(original)
    assert source.read_bytes() == original
    result['source_restored'] = True
assert negative.returncode == 101
assert b'E0080' in negative.stdout and b'Principal::OBJECT_SIZE' in negative.stdout
restored = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
(HERE / 'evidence/const-object-restored.log').write_bytes(restored.stdout)
assert restored.returncode == 0
result.update(status='complete', restored_exit_code=restored.returncode,
              negative_diagnostic='E0080 at the Principal OBJECT_SIZE compile-time assertion')
(HERE / 'evidence/const-object-control.json').write_text(json.dumps(result, indent=2) + '\n')
