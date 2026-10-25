from pathlib import Path
import argparse, hashlib, json, subprocess

parser = argparse.ArgumentParser()
parser.add_argument('--canonical', required=True)
parser.add_argument('--out', required=True)
parser.add_argument('--app', choices=['fourcans', 'chat'], required=True)
args = parser.parse_args()
repo = Path(__file__).resolve().parents[3]
canonical = Path(args.canonical).resolve()
out = Path(args.out).resolve()
out.mkdir(parents=True, exist_ok=True)
name = 'reactor_cell' if args.app == 'fourcans' else 'chat'
instrument = repo / 'rrt/tmp/instruction-profile'

def record(path):
    path = path.resolve()
    data = path.read_bytes()
    return {'path': str(path), 'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest()}

def run(argv):
    return subprocess.run([str(a) for a in argv], cwd=repo, capture_output=True,
                          text=True, check=True).stdout

source_receipt = json.loads((canonical / 'source-build-receipt.json').read_text())
assert source_receipt['source_unchanged_during_build']
source_manifest = json.loads((canonical / 'manifest.json').read_text())
assert source_receipt['wasm_sha256'] == record(canonical / f'{name}.wasm')['sha256']
run([instrument / 'instrument-target/x86_64-unknown-linux-gnu/release/rrt-message-instrument',
     canonical / f'{name}.wasm', out / f'{name}.wasm', out / 'observer-receipt.json'])
tool = instrument / 'app-target/x86_64-unknown-linux-gnu/release/cdk-rsx-wasm'
(out / 'inspect.json').write_text(run([tool, 'inspect', out / f'{name}.wasm']))
(out / 'check-candid.txt').write_text(run([tool, 'check-candid', out / f'{name}.wasm',
                                        out / f'{name}.did']))
(out / f'{name}.idl.mjs').write_text(run(['didc', 'bind', out / f'{name}.did', '--target', 'js']))
manifest = {
    'format': 'rrt-diagnostic-instrumented-v1',
    'implementation': 'cdk-rsx native retained, outer observer only',
    'provenance': 'Exact guarded canonical artifact plus benchmark-only returning-message observer; original business function bodies and data/import/memory/table definitions unchanged. Only diagnostic Candid query and observer wrappers/globals added; SDK inspect and check-candid pass.',
    'baselineManifest': record(canonical / 'manifest.json'),
    'baseline': source_manifest,
    'observer': record(out / 'observer-receipt.json'),
    'observerSources': [record(instrument / 'instrument' / p) for p in
                        ['Cargo.toml', 'Cargo.lock', 'src/lib.rs', 'src/main.rs']],
    'inspection': record(out / 'inspect.json'),
    'candidCheck': record(out / 'check-candid.txt'),
    'outputs': [record(out / p) for p in
                [f'{name}.wasm', f'{name}.did', f'{name}.idl.mjs']],
    'server': record(repo / 'ver1/tmp/pocketic16/pocket-ic'),
    'wasmSha256': record(out / f'{name}.wasm')['sha256'],
}
(out / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
print(json.dumps({'out': str(out), 'artifact': record(out / f'{name}.wasm'),
                  'sourceHead': source_receipt.get('gitHead')}, indent=2))
