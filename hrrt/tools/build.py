#!/usr/bin/env python3
"""Build plain HRRT heap Wasm and fresh endpoint-derived bounded Wire.

Run after sourcing tools/env.sh. CARGO_TARGET_DIR must name an exclusively
leased target. This deliberately does not invoke build-app.py or prepare.
"""
import argparse, hashlib, json, os, pathlib, shutil, subprocess, sys, time
p=argparse.ArgumentParser()
p.add_argument('--app',required=True,choices=['fourcans','chat'])
p.add_argument('--output',required=True,type=pathlib.Path)
p.add_argument('--target-dir',required=True,type=pathlib.Path)
p.add_argument('--pocket-ic',required=True,type=pathlib.Path)
p.add_argument('--features',default='')
p.add_argument('--page-profile',action='store_true',help='Enable page-profile source markers and instrument this diagnostic artifact')
p.add_argument('--block-verifier',type=pathlib.Path,help='Pinned typed Wire block verifier; required for Fourcans')
a=p.parse_args()
requested_features=set(a.features.replace(',', ' ').split())
if 'page-profile' in requested_features and not a.page_profile:
    p.error('the page-profile Cargo feature requires --page-profile artifact instrumentation')
if a.page_profile and 'page-profile' not in requested_features:
    a.features=','.join(filter(None,[a.features,'page-profile']))
root=pathlib.Path(__file__).resolve().parents[2]
sdk=root/'cdk-rsx/ver1'
sys.path.insert(0,str(sdk/'tools'))
from wire_runtime import node_identity, transform as transform_wire_runtime
hrrt=root/'hrrt'
app_package=f'hrrt-{a.app}-canister'
stem='reactor_cell' if a.app=='fourcans' else 'chat'
selected=hrrt/('bench/fourcans/Cargo.toml' if a.app=='fourcans' else 'examples/chat/Cargo.toml')
output=a.output.resolve(); target=a.target_dir.resolve()
if a.app=='fourcans' and not a.block_verifier:
    p.error('--block-verifier is required for Fourcans Wire blocks')
if a.block_verifier and not a.block_verifier.is_file():
    p.error('--block-verifier must name an existing executable')
if output.exists() and any(output.iterdir()):
    p.error('Output directory must be absent or empty; preserve failed builds under their original path')
output.mkdir(parents=True,exist_ok=True)
assert output.is_relative_to(root/'rrt/tmp/hrrt'), 'Keep HRRT artifacts inside newstack/rrt/tmp/hrrt'
assert os.environ.get('CARGO_UNSTABLE_CHECKSUM_FRESHNESS')=='true'
assert os.environ.get('CARGO_BUILD_FINGERPRINT')=='content'
env={**os.environ,'CARGO_TARGET_DIR':str(target)}
env.pop('RUSTFLAGS',None)
env.pop('CARGO_ENCODED_RUSTFLAGS',None)
runtime_node=node_identity()
def run(args,**kwargs):return subprocess.run(args,cwd=hrrt,env=env,check=True,**kwargs)
def record(path):
    data=path.read_bytes();return {'path':str(path),'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()}
# Resolve complete graphs, including target-specific and transitive path crates,
# before freezing. Native path manifests also inherit their owning workspace.
metadata=[]
for manifest in [hrrt/'Cargo.toml',hrrt/'tools/wasm/Cargo.toml',sdk/'crates/cdk-rsx-wasm/Cargo.toml']:
    reply=run(['cargo','metadata','--manifest-path',str(manifest),'--format-version','1','--locked','--offline'],stdout=subprocess.PIPE,text=True)
    metadata.append(json.loads(reply.stdout))
local_roots=set()
for graph,selected in zip(metadata,[selected,hrrt/'tools/wasm/Cargo.toml',sdk/'crates/cdk-rsx-wasm/Cargo.toml']):
    packages={package['id']:package for package in graph['packages']}
    dependencies={node['id']:node['dependencies'] for node in graph['resolve']['nodes']}
    pending=[package['id'] for package in graph['packages'] if pathlib.Path(package['manifest_path'])==selected]
    reached=set()
    while pending:
        package_id=pending.pop()
        if package_id in reached:continue
        reached.add(package_id);pending.extend(dependencies[package_id])
        package=packages[package_id]
        if package['source'] is None:local_roots.add(pathlib.Path(package['manifest_path']).parent)
def source_records():
    paths=set()
    for base in local_roots:
        for path in base.rglob('*'):
            if path.is_file() and 'target' not in path.parts and '.git' not in path.parts and path.suffix!='.pyc':
                paths.add(path)
    for relative in ['hrrt/Cargo.toml','hrrt/Cargo.lock','hrrt/.cargo/config.toml','rrt/Cargo.toml','rrt/Cargo.lock','hrrt/tools/build.py','tools/env.sh']:
        paths.add(root/relative)
    for relative in ['rust-toolchain.toml','tools/env.sh','tools/wire_runtime.py','Cargo.toml','Cargo.lock','.cargo/config.toml']:
        paths.add(sdk/relative)
    return [record(path) for path in sorted(paths)]
before=source_records();started=time.monotonic();commands=[]
verifier_before=record(a.block_verifier.resolve()) if a.block_verifier else None
def logged(args,**kwargs):commands.append(args);return run(args,**kwargs)
features=['--features',a.features] if a.features else []
with (output/f'{stem}.wire.json').open('w') as interface:
    logged(['cargo','run','--locked','--offline','-p',app_package,'--bin','wire-interface','--release',*features],stdout=interface)
logged(['cargo','build','--locked','--offline','-p',app_package,'--lib','--release','--target','wasm64-unknown-unknown','-Zbuild-std=std,panic_abort',*features])
raw=target/f'wasm64-unknown-unknown/release/{app_package.replace("-","_")}.wasm'
shutil.copyfile(raw,output/f'{stem}.raw.wasm')
logged(['cargo','run','--manifest-path',str(hrrt/'tools/wasm/Cargo.toml'),'--locked','--offline','--',str(raw),str(output/f'{stem}.wire.json'),str(output/f'{stem}.wasm'),*(['--page-profile'] if a.page_profile else [])])
logged(['cargo','run','--manifest-path',str(sdk/'crates/cdk-rsx-wasm/Cargo.toml'),'--locked','--offline','--','wire-bindings',str(output/f'{stem}.wire.json'),str(output/f'{stem}.wire.ts')])
runtime_sources=[output/f'{stem}.wire.runtime.mts',output/f'{stem}.wire.codec.mts']
runtime_javascript=transform_wire_runtime(runtime_sources,runtime_node)
assert node_identity(runtime_node['path'])==runtime_node,'Node changed during Wire client generation'
wire_tool=output/f'{stem}.wasm-tool'
shutil.copy2(target/env.get('CARGO_BUILD_TARGET','')/'release/cdk-rsx-wasm',wire_tool)
logged([sys.executable,str(sdk/'tools/wire_runtime.py'),'--wasm-tool',str(wire_tool),'--out-dir',str(root/'tests/pocketic/.generated')])
after=source_records();assert before==after,'Source changed during heap build; do not publish this artifact'
block_verifier=None
if a.block_verifier:
    assert record(a.block_verifier.resolve())==verifier_before,'Block verifier changed during build'
    shutil.copy2(a.block_verifier.resolve(),output/'fourcans-wire-verify')
    block_verifier=record(output/'fourcans-wire-verify')
manifest={'format':'hrrt-heap-artifacts-v1','app':a.app,'implementation':'hrrt-ordinary-heap','stateLoss':'Upgrades are unsupported and discard heap state; reinstall initializes a fresh application.',
    'provenance':'Pinned content/checksum Cargo freshness; unmodified plain Wasm startup; only generated Wire metadata appended and validated.',
    'commands':commands,'buildSeconds':time.monotonic()-started,'sourceUnchangedDuringBuild':True,'sources':before,
    'compiler':subprocess.check_output([os.environ.get('RUSTC','rustc'),'-vV'],text=True),
    'outputs':[record(output/name) for name in [f'{stem}.{suffix}' for suffix in ['wasm','raw.wasm','wire.json','wire.ts']]],
    'server':record(a.pocket_ic.resolve()),'tools':{'wireMetadata':'cdk-rsx-wire-v1',
        'wireRuntimeTransform':{'implementation':'node:module.stripTypeScriptTypes',**runtime_node}}}
manifest['outputs'].extend(record(path) for path in runtime_sources+runtime_javascript)
manifest['outputs'].append(record(wire_tool))
if block_verifier:
    manifest['blockVerifier']=block_verifier
    manifest['outputs'].append(block_verifier)
if a.page_profile:
    pages=output/f'{stem}.pages.json'
    metadata=json.loads(pages.read_text())
    assert metadata['output_sha256']==record(output/f'{stem}.wasm')['sha256'],'Page receipt uses another artifact'
    manifest['pageProfile']={'receipt':record(pages),'metadata':metadata}
    manifest['outputs'].append(record(pages))
    manifest['provenance']='Pinned content/checksum Cargo freshness; plain heap startup plus opt-in source markers and page-touch artifact instrumentation. Private helpers perturb real IC work; counts are diagnostic, not production throughput.'
(output/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
print(output/f'{stem}.wasm')
