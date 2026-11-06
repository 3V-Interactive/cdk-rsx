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

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=tuple(SUITES), nargs='?', default='constructed-read')
    args = parser.parse_args()
    with (kani.TEMP / '.sparse-callbacks.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB); run(args.suite)

if __name__ == '__main__':
    try: main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print('Sparse callbacks refused:', error, file=sys.stderr); sys.exit(1)
