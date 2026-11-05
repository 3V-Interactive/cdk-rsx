#!/usr/bin/env python3
"""Actual-source Hylix WorkingSet feasibility probe; unqualified until inventoried."""
from pathlib import Path
import datetime
import fcntl
import json
import subprocess
import sys
import uuid
import kani
import run_receipt

ROOT = kani.ROOT
SDK = ROOT / 'cdk-rsx/ver1/crates'
WORKING = SDK / 'cdk-rsx-engine-hylix/src/working_set.rs'
PROOF = ROOT / 'verification/proofs/hylix/kani/publication_probe.rs'
COMPONENTS = [kani.PLATFORM / 'memory.rs', *[kani.PLATFORM / ('memory/' + name + '.rs') for name in ('error','region','page_pool')]]


def inputs():
    return [WORKING, PROOF, *COMPONENTS, *[p for p in (ROOT / 'verification/tools').iterdir()
        if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')]]


def snapshot(): return {str(p.relative_to(ROOT)): kani.sha(p) for p in inputs()}


def stage(output):
    (output / 'memory').mkdir()
    (output / 'memory.rs').write_bytes(COMPONENTS[0].read_bytes())
    for source in COMPONENTS[1:]: (output / 'memory' / source.name).write_bytes(source.read_bytes())
    tail = '\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(PROOF)) + '); }\n'
    (output / 'working_set.rs').write_bytes(WORKING.read_bytes() + tail.encode())
    (output / 'main.rs').write_text('#![allow(dead_code,unexpected_cfgs)]\nextern crate self as cdk_rsx_platform;\npub mod memory;\npub use memory::{MemoryError as Error,MemoryResult as Result};\nmod working_set;\nfn main() {}\n')
    return {str(p.relative_to(output)): kani.sha(p) for p in output.rglob('*') if p.is_file()}


def run():
    run_receipt.checkout(ROOT)
    before, tools = snapshot(), kani.kani_install.capture(kani.TEMP)
    output = kani.TEMP / ('hylix-publication-probe-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    staged = stage(output)
    receipt = run_receipt.write(ROOT,output,{'sources':before,'staged':staged,'toolIdentity':tools,
        'scope':'actual unchanged complete WorkingSet source, real owned 1536-byte provider, 512-byte segment; frontend/representation feasibility only, no proof ticket'})
    env=kani.environment();env['CARGO_HOME']=str(kani.TEMP/'hylix-cargo-home')
    env['RUSTFLAGS']='--edition=2024 -A dead_code --check-cfg=cfg(test)'
    argv=[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target','-Z','unstable-options',
        '--harness-timeout','90s','--harness','working_set::proofs::actual_working_set_frontend_probe','--exact','--export-json',output/'result.json']
    print('Hylix publication probe: '+str(output),flush=True)
    with (output/'run.log').open('w') as log:
        result=subprocess.run([str(x) for x in argv],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    receipt.verify();kani.require(snapshot()==before,'Hylix inputs changed');kani.kani_install.verify(tools,kani.TEMP)
    print(json.dumps({'status':'EXPERIMENTAL_UNQUALIFIED','exit':result.returncode,'output':str(output)},indent=2),flush=True)


if __name__=='__main__':
    with (kani.TEMP/'.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        run()
