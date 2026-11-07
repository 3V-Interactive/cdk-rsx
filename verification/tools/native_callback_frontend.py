#!/usr/bin/env python3
"""Source-frozen actual callback frontend diagnostic; no physical proof ticket."""
from pathlib import Path
import datetime
import fcntl
import json
import re
import subprocess
import uuid

import creusot
import creusot_frontend
import provider_resource
import run_receipt

ROOT = creusot.ROOT
PROOF = ROOT / 'verification/proofs/provider/creusot/native_callback_frontend.rs'
MEMORY = provider_resource.MEMORY
REGION = MEMORY.parent / 'memory/region.rs'
ERROR = MEMORY.parent / 'memory/error.rs'
POOL = provider_resource.POOL


def annotate(source):
    marker = '#[creusot_std::prelude::trusted]'
    creusot.require(marker not in source, 'Product source already annotated')
    staged = re.sub(r'(?m)^([ \t]*)((?:pub(?:\([^)]*\))? )?(?:unsafe )?(?:const )?fn )',
        lambda m: m[1] + marker + '\n' + m[1] + m[2], source)
    staged = re.sub(r'(?m)^([ \t]*)((?:pub )?const (?!fn\b))',
        lambda m: m[1] + marker + '\n' + m[1] + '#[creusot_std::prelude::constant(eval)]\n' + m[1] + m[2], staged)
    staged = re.sub(r'(#\[derive\([^\n]*PartialEq[^\n]*)(\)\])', r'\1, creusot_std::model::DeepModel\2', staged)
    recovered = staged.replace(', creusot_std::model::DeepModel', '')
    recovered = re.sub(r'(?m)^[ \t]*#\[creusot_std::prelude::(?:trusted|constant\(eval\))\]\n', '', recovered)
    creusot.require(recovered == source, 'Frontend staging changed SDK bytes')
    return staged


def stage(output):
    (output / 'src/memory').mkdir(parents=True)
    (output / 'src/lib.rs').write_text('#![feature(const_destruct)]\n#![allow(dead_code,unexpected_cfgs)]\nmod memory;\n')
    (output / 'src/memory.rs').write_text(annotate(MEMORY.read_text())
        + '\n#[path="native_callback_frontend.rs"] mod native_callback_frontend;\n')
    (output / 'src/native_callback_frontend.rs').write_bytes(PROOF.read_bytes())
    for source in (REGION, ERROR, POOL):
        (output / 'src/memory' / source.name).write_text(annotate(source.read_text()))
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((creusot.PROOF_DIR / name).read_bytes())
    return {str(p.relative_to(output)): creusot.sha(p) for p in output.rglob('*') if p.is_file()}


def validate_rejection(log, code):
    creusot_frontend.require_compile_rejection(log, code,
        'forbidden dyn type: dyn memory::region::RetainedBounds '
        '(dyn support is currently minimal, please open an issue to improve this feature)')


def run():
    run_receipt.checkout(ROOT)
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    inputs = [PROOF, MEMORY, REGION, ERROR, POOL, Path(__file__), Path(creusot.__file__),
        Path(provider_resource.__file__), Path(run_receipt.__file__),
        Path(creusot.__file__).with_suffix('.toml'), Path(creusot.__file__).with_suffix('.nix'),
        *creusot.FRONTEND_PATCHES,
        *[creusot.PROOF_DIR / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]
    inputs += [p for p in (ROOT / 'verification/tools').iterdir()
               if p.is_file() and p.suffix in ('.py', '.toml', '.nix', '.patch')]
    inputs = list(dict.fromkeys(inputs))
    before = {str(p.relative_to(ROOT)): creusot.sha(p) for p in inputs}
    output = creusot.TEMP / ('native-callback-frontend-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    staged = stage(output)
    receipt = run_receipt.write(ROOT, output, {
        'sources': before, 'staged': staged, 'binaries': binaries,
        'scope': 'actual VecMemory/RetainedRegion/dyn RetainedBounds and concrete closure strict-erasure frontend feasibility; no proof ticket',
    })
    command = [creusot.TOOL / 'bin/cargo-creusot', 'creusot', '--erasure-check=error',
               '--only=coma', 'memory/native_callback_frontend', '--', '--locked', '--offline']
    print('Native callback frontend: ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run([str(x) for x in command], cwd=output,
            env=creusot.environment(output), stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    creusot.require(before == {str(p.relative_to(ROOT)): creusot.sha(p) for p in inputs}, 'Frontend inputs changed')
    creusot.require(creusot.validate_binaries() == binaries, 'Frontend pinned tools changed')
    validate_rejection((output / 'run.log').read_text(), result.returncode)
    print(json.dumps({'status': 'BLOCKED_FRONTEND', 'compileExit': result.returncode,
                      'output': str(output)}, indent=2), flush=True)
    return output, result.returncode


if __name__ == '__main__':
    with creusot.cache_lease():
        with (creusot.TEMP / '.creusot-runner.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            run()
