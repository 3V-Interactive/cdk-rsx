#!/usr/bin/env python3
"""Actual native sparse direct-byte callback bodies and owning clients."""
from pathlib import Path
import argparse, datetime, fcntl, hashlib, json, subprocess, sys, tomllib, uuid
import kani, native_callbacks, native_witness, run_receipt

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/sparse-callbacks'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES = {'constructed-read': ('direct.rs', {'memory::proofs::actual_sparse_direct_read_owner'}),
          'supplied-read': ('direct.rs', {'memory::proofs::supplied_sparse_direct_read_owner'})}
SCOPE = ('native64 little-endian; complete actual VecMemory/VecBounds/Pool source; '
         'five real preallocated pages; supplied reviewed saved-image format unless constructed-read; '
         'fixed-image direct-byte callbacks; no growth/release/reentry, Wasm, arbitrary histories '
         'or general Rust provenance theorem')

def register():
    for name, (_, harnesses) in SUITES.items():
        kani.EXPECTED_HARNESSES['sparse-callbacks-' + name] = harnesses

def inputs():
    return list(dict.fromkeys([*native_callbacks.sources(), Path(__file__), MANIFEST,
        *[p for p in PROOFS.rglob('*') if p.is_file()]]))

def snapshot(paths):
    return {str(p.relative_to(ROOT)): kani.sha(p) for p in paths}

def stage(output, suite):
    files = {}
    for source in native_callbacks.COMPONENTS[1:]:
        files['memory/' + source.name] = source.read_bytes()
    files['main.rs'] = b'#![allow(dead_code,unexpected_cfgs)]\nmod memory;fn main() {}\n'
    tail = ('\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(native_callbacks.SUPPORT))
        + '); include!(' + json.dumps(str(PROOFS / 'kani' / SUITES[suite][0])) + '); }\n')
    files['memory.rs'] = native_callbacks.MEMORY.read_bytes() + tail.encode()
    for name, data in files.items():
        path = output / name; path.parent.mkdir(parents=True, exist_ok=True); path.write_bytes(data)
    return {name: kani.sha(output / name) for name in files}

def verify_stage(output, suite):
    # Reconstruct exact expected source bytes independently of the staged receipt.
    import tempfile
    with tempfile.TemporaryDirectory() as directory:
        expected = stage(Path(directory), suite)
        kani.require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
                         for name, digest in expected.items()), 'Sparse callback exact source changed')

def run(suite):
    register(); run_receipt.checkout(ROOT)
    manifest_bytes = MANIFEST.read_bytes(); manifest = tomllib.loads(manifest_bytes.decode())
    key = 'sparse-callbacks-' + suite
    kani.kani_obligations.required(key, SUITES[suite][1], manifest=manifest)
    paths = inputs(); before = snapshot(paths)
    kani.require(hashlib.sha256(manifest_bytes).hexdigest() == before[str(MANIFEST.relative_to(ROOT))],
                 'Sparse callback manifest changed')
    tools = kani.kani_install.capture(kani.TEMP)
    output = kani.TEMP / ('sparse-callbacks-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                          + '-' + suite + '-' + uuid.uuid4().hex[:8]); output.mkdir()
    files = stage(output, suite)
    env = kani.environment(); env['CARGO_HOME'] = str(kani.TEMP / 'sparse-callbacks-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
        '-Z', 'unstable-options', '--exact', '--harness-timeout', '90s', '--export-json', output / 'result.json']
    for harness in sorted(SUITES[suite][1]): command += ['--harness', harness]
    command += ['--cbmc-args', '--unwindset', native_callbacks.INITIALIZE_LOOP + ':50,' + native_callbacks.FIXTURE_LOOP + ':50']
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files,
        'toolIdentity': tools, 'scope': SCOPE, 'suite': key, 'command': list(map(str, command))})
    print('Sparse callbacks', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, command)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    receipt.verify(); kani.require(snapshot(paths) == before, 'Sparse callback inputs changed')
    kani.kani_install.verify(tools, kani.TEMP); verify_stage(output, suite)
    kani.require(all(run_receipt.regular(output / name) for name in ('run.log', 'result.json')), 'Missing sparse reports')
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = kani.validate_report(json.loads((output / 'result.json').read_text()), key, result.returncode, manifest=manifest)
    print(json.dumps({'suite': key, 'summary': summary, 'output': str(output)}), flush=True)
    return output

def root_frontend():
    import creusot, native_callback_frontend as frontend
    run_receipt.checkout(ROOT); creusot.validate_source(); tools=creusot.validate_binaries()
    paths=list(dict.fromkeys([*inputs(),Path(frontend.__file__),*creusot.proof_inputs()]))
    before=snapshot(paths)
    out=kani.TEMP/('sparse-root-frontend-'+uuid.uuid4().hex[:8]);out.mkdir()
    (out/'src/memory').mkdir(parents=True)
    (out/'src/lib.rs').write_text('#![feature(const_destruct,allocator_api)]\n#![allow(dead_code,unexpected_cfgs)]\n#[cfg(not(all(target_pointer_width="64",target_endian="little")))]\ncompile_error!("root callback proof requires native64 little-endian");\nmod stdlib;mod memory;\n')
    (out/'src/stdlib.rs').write_bytes((PROOFS/'creusot/stdlib.rs').read_bytes())
    import provider_resource
    item=provider_resource.complete_item; memory=native_callbacks.MEMORY.read_text()
    trait=item(memory,'pub unsafe trait Memory')
    implementation=item(memory,'unsafe impl Memory for VecMemory')
    names=('with_retained_bytes','with_retained_bytes_mut')
    narrowed_trait='pub unsafe trait Memory {\n'+'\n'.join(item(trait,'fn '+n+'<T>') for n in names)+'\n}'
    narrowed_impl='unsafe impl Memory for VecMemory {\n'+'\n'.join(item(implementation,'fn '+n+'<T>') for n in names)+'\n}'
    helpers='impl VecMemory {\n'+item(memory,'fn bounds(&self)')+'\n'+item(memory,'fn check_range(&self,')+'\n}'
    declarations=item(memory,'pub struct VecMemory')+'\n#[derive(Clone, Copy)]\n'+item(memory,'struct VecBounds')
    bounds='\n'.join(item(memory,anchor) for anchor in ('unsafe impl page_pool::Backing for VecBounds','impl VecBounds {','unsafe impl RetainedBounds for VecBounds','fn native_pool_config()'))
    retained=item((native_callbacks.MEMORY.parent/'memory/region.rs').read_text(),'pub unsafe trait RetainedBounds')
    prefix='mod error;pub mod page_pool;use error::{MemoryError as Error,MemoryResult as Result};use core::ops::Range;\n'
    (out/'src/memory.rs').write_text(prefix+declarations+'\n'+frontend.annotate(retained+'\n'+narrowed_trait+'\n'+narrowed_impl+'\n'+helpers+'\n'+bounds)+'\n#[path="root.rs"] mod sparse_root;\n')
    (out/'src/root.rs').write_bytes((PROOFS/'creusot/root.rs').read_bytes())
    for source in native_callbacks.COMPONENTS[1:]:
        if source.name!='region.rs':(out/'src/memory'/source.name).write_text(frontend.annotate(source.read_text()))
    for name in ('Cargo.toml','Cargo.lock','why3find.json'):(out/name).write_bytes((creusot.PROOF_DIR/name).read_bytes())
    staged={str(p.relative_to(out)):kani.sha(p) for p in out.rglob('*') if p.is_file()}
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':staged,'binaries':tools,'scope':'root/extent source-contract frontend only; no physical callback theorem'})
    command=[creusot.TOOL/'bin/cargo-creusot','creusot','--erasure-check=error','--only=coma','memory/sparse_root','--','--locked','--offline']
    print('ROOT_FRONTEND',out,flush=True)
    with(out/'run.log').open('w') as log:
        result=subprocess.run(list(map(str,command)),cwd=out,env=creusot.environment(out),stdout=log,stderr=subprocess.STDOUT)
    receipt.verify();kani.require(snapshot(paths)==before,'Root frontend inputs changed')
    kani.require(creusot.validate_binaries()==tools,'Root frontend tools changed')
    kani.require(result.returncode==0,'Root frontend boundary: '+str(out/'run.log'))
    print('ROOT_FRONTEND_ONLY_PASS',out,flush=True)
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=(*SUITES,'root-frontend'), nargs='?', default='constructed-read')
    args = parser.parse_args()
    with (kani.TEMP / '.sparse-callbacks.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite=='root-frontend':root_frontend()
        else:run(args.suite)

if __name__ == '__main__':
    try: main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print('Sparse callbacks refused:', error, file=sys.stderr); sys.exit(1)
