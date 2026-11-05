#!/usr/bin/env python3
"""Actual-source Hylix WorkingSet feasibility probe; unqualified until inventoried."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import sys
import uuid
import kani
import run_receipt
from provider_resource import complete_item

ROOT = kani.ROOT
SDK = ROOT / 'cdk-rsx/ver1/crates'
WORKING = SDK / 'cdk-rsx-engine-hylix/src/working_set.rs'
PROOFS = ROOT / 'verification/proofs/hylix/kani'
PROOF = PROOFS / 'publication_probe.rs'
CONTEXT = WORKING.with_name('context.rs')
ARENA = WORKING.with_name('arena.rs')
COMPONENTS = [kani.PLATFORM / 'memory.rs', *[kani.PLATFORM / ('memory/' + name + '.rs') for name in ('error','region','page_pool')]]


def inputs():
    return [WORKING, PROOF, PROOFS / "context_probe.rs", CONTEXT, ARENA, *COMPONENTS, *[p for p in (ROOT / 'verification/tools').iterdir()
        if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')]]


def snapshot(): return {str(p.relative_to(ROOT)): kani.sha(p) for p in inputs()}


def stage(output, context=False):
    (output / 'memory').mkdir()
    (output / 'memory.rs').write_bytes(COMPONENTS[0].read_bytes())
    for source in COMPONENTS[1:]: (output / 'memory' / source.name).write_bytes(source.read_bytes())
    tail = '' if context else '\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(PROOF)) + '); }\n'
    (output / 'working_set.rs').write_bytes(WORKING.read_bytes() + tail.encode())
    root_extra = ''
    if context:
        source = ARENA.read_text()
        storage = '\n'.join(complete_item(source, marker) for marker in (
            '#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct Block',
            'impl Block {', 'pub trait Storage {'))
        (output / 'storage.rs').write_text('use crate::{Error,Result};\n'+storage+'\n')
        tail = '\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(PROOFS / 'context_probe.rs')) + '); }\n'
        (output / 'context.rs').write_bytes(CONTEXT.read_bytes() + tail.encode())
        root_extra = 'mod storage; pub use storage::{Storage,Block}; mod context;\n'
    (output / 'main.rs').write_text('#![allow(dead_code,unexpected_cfgs)]\nextern crate self as cdk_rsx_platform;\npub mod memory;\npub use memory::{MemoryError as Error,MemoryResult as Result};\nmod working_set;\n'+root_extra+'fn main() {}\n')
    return {str(p.relative_to(output)): kani.sha(p) for p in output.rglob('*') if p.is_file()}


def run(context=False):
    run_receipt.checkout(ROOT)
    before, tools = snapshot(), kani.kani_install.capture(kani.TEMP)
    output = kani.TEMP / ('hylix-publication-probe-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    staged = stage(output, context)
    receipt = run_receipt.write(ROOT,output,{'sources':before,'staged':staged,'toolIdentity':tools,
        'scope':'actual unchanged complete WorkingSet source, real owned 1536-byte provider, 512-byte segment; frontend/representation feasibility only, no proof ticket'})
    env=kani.environment();env['CARGO_HOME']=str(kani.TEMP/'hylix-cargo-home')
    env['RUSTFLAGS']='--edition=2024 -A dead_code --check-cfg=cfg(test)'
    argv=[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target','-Z','unstable-options',
        '--harness-timeout','90s','--harness',('context::proofs::actual_context_frontend_probe' if context else 'working_set::proofs::actual_working_set_frontend_probe'),'--exact','--export-json',output/'result.json']
    print('Hylix publication probe: '+str(output),flush=True)
    with (output/'run.log').open('w') as log:
        result=subprocess.run([str(x) for x in argv],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    receipt.verify();kani.require(snapshot()==before,'Hylix inputs changed');kani.kani_install.verify(tools,kani.TEMP)
    print(json.dumps({'status':'EXPERIMENTAL_UNQUALIFIED','exit':result.returncode,'output':str(output)},indent=2),flush=True)


if __name__=='__main__':
    parser=argparse.ArgumentParser();parser.add_argument('--context',action='store_true');args=parser.parse_args()
    with (kani.TEMP/'.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        run(args.context)
