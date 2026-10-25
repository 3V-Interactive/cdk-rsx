from pathlib import Path
import hashlib,json,subprocess,time,os,shutil
root=Path.cwd();sdk=root/'ver1';out=Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round8/combined-candid-wire-admission/codec-lifecycle');artifacts=out/'artifacts/ic-apps';artifacts.mkdir(parents=True,exist_ok=True)
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
files=subprocess.check_output(['git','ls-files','ver1/crates','ver1/canisters','ver1/examples','ver1/tools','ver1/tests/apps','ver1/Cargo.toml','ver1/Cargo.lock','ver1/rust-toolchain.toml','ver1/.cargo/config.toml'],text=True).splitlines();inputs={p:sha(root/p) for p in files if(root/p).is_file()};(out/'inputs.json').write_text(json.dumps(inputs,indent=2)+'\n')
assert subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()=='5c5ca0b725e6d7a733cecfcb914f40a1fdd11a3f'
freeze=Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round8/combined-candid-wire-admission/source-freeze.json'); frozen=json.loads(freeze.read_text())['source_hashes']; assert all(sha(root/p)==h for p,h in frozen.items())
subprocess.run(['python3',str(sdk/'tools/source-manifest.py'),str(artifacts/'source-before-build.sha256')],check=True)
commands=[];started=time.monotonic()
for revision in [1,2]:
 command=['python3',str(sdk/'tools/build-app.py'),'--manifest-path',str(sdk/'canisters/async-probe/Cargo.toml'),'--out-dir',str(artifacts),'--name',f'async-probe-v{revision}','--locked','--offline']
 if revision==2:command+=['--features','revision-two']
 commands.append(command)
 with(out/f'build-v{revision}.log').open('xb')as log:subprocess.run(command,stdout=log,stderr=subprocess.STDOUT,check=True)
shutil.copy2(artifacts/'async-probe-v1.toolchain.txt',artifacts/'toolchain.txt')
paths=sorted([*artifacts.glob('async-probe-v*.wasm'),*artifacts.glob('async-probe-v*.did'),*artifacts.glob('async-probe-v*.memory.json'),*artifacts.glob('async-probe-v*.inspect.json'),artifacts/'toolchain.txt'])
(artifacts/'SHA256SUMS').write_text(''.join(f'{sha(p)}  target/ic-apps/{p.name}\n'for p in paths))
subprocess.run(['python3',str(sdk/'tools/source-manifest.py'),str(artifacts/'source-after-build.sha256')],check=True)
assert(artifacts/'source-before-build.sha256').read_bytes()==(artifacts/'source-after-build.sha256').read_bytes()
command=['cargo','build','--manifest-path',str(sdk/'tests/apps/Cargo.toml'),'--release','--locked','--offline','--bin','cdk-rsx-app-tests'];commands.append(command)
with(out/'runner-build.log').open('xb')as log:subprocess.run(command,stdout=log,stderr=subprocess.STDOUT,check=True)
exe=Path(os.environ['CARGO_TARGET_DIR'])/os.environ['ICRUSTMEM_HOST_TARGET']/'release/cdk-rsx-app-tests';shutil.copy2(exe,out/'codec-runner')
command=[str(out/'codec-runner'),'--source-root',str(root),'--codec-only'];commands.append(command)
with(out/'run.log').open('xb')as log:subprocess.run(command,stdout=log,stderr=subprocess.STDOUT,check=True)
report=sdk/'tests/apps/codec-report.json';shutil.copy2(report,out/'codec-report.json')
changed=[p for p,h in inputs.items()if sha(root/p)!=h];assert not changed
(out/'receipt.json').write_text(json.dumps({'source':subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),'runtime_source':'5c5ca0b725e6d7a733cecfcb914f40a1fdd11a3f','owner_frozen_inputs':len(frozen),'owner_frozen_unchanged':all(sha(root/p)==h for p,h in frozen.items()),'commands':commands,'seconds':time.monotonic()-started,'source_unchanged':True,'inputs':len(inputs),'runner_sha256':sha(out/'codec-runner'),'report_sha256':sha(out/'codec-report.json'),'scope':'Existing codec-only real IC fixture: generated argument survives await, concurrent pressure/query/traps, general fallback, realloc/drop, changed-binary KEEP and post-KEEP call; explicit runtime source root. No full app/lifecycle matrix.'},indent=2)+'\n')
print((out/'receipt.json').read_text(),flush=True)
