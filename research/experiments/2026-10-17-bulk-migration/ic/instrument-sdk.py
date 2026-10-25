#!/usr/bin/env python3
"""Materialize a separate frozen SDK and patch research-only high-water/reuse hooks."""
import argparse,difflib,hashlib,json,shutil,subprocess
from pathlib import Path
lane=Path(__file__).resolve().parent
parser=argparse.ArgumentParser();parser.add_argument('mode');parser.add_argument('--sdk',type=Path,required=True);args=parser.parse_args()
sdk=args.sdk.resolve();out=lane/'artifacts'/args.mode/'ver1';out.mkdir(parents=True,exist_ok=True)
assert not (out/'RESEARCH_SDK.json').exists(),'never overwrite a frozen instrumented snapshot'
for name in ('crates','canisters','examples','tools','.cargo'):
 shutil.copytree(sdk/name,out/name,copy_function=shutil.copyfile)
for name in ('Cargo.toml','Cargo.lock','rust-toolchain.toml'):shutil.copyfile(sdk/name,out/name)
for name in ('.cargo-home','.rustup'):(out/name).symlink_to((sdk/name).resolve(),target_is_directory=True)
evidence=lane/'evidence/instrumentation'/args.mode;evidence.mkdir(parents=True,exist_ok=True)
subprocess.run(['python3',out/'tools/source-manifest.py',evidence/'before.sha256'],check=True)
changes=[]
def edit(relative,transform):
 p=out/relative;old=p.read_text();new=transform(old);assert new!=old,relative;p.write_text(new)
 changes.append(''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),fromfile=str(relative),tofile=str(relative))))
def storage(text):
 text=text.replace('mod pool;','mod pool;\npub mod research;')
 old='    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {\n        self.store.memory.write(offset, bytes)\n    }'
 new='    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {\n        self.store.memory.write(offset, bytes)?;\n        research::header_write(offset,bytes);\n        Ok(())\n    }'
 assert old in text;text=text.replace(old,new)
 old='        self.add_counters(H_BLOCKS, 1, MIN_BLOCK << order)?;\n        Ok(BlockId {\n            offset,\n            incarnation,\n        })'
 new='        self.add_counters(H_BLOCKS, 1, MIN_BLOCK << order)?;\n        let id=BlockId {offset,incarnation};\n        research::allocation(resource,id,order);\n        Ok(id)'
 assert old in text;text=text.replace(old,new)
 old='        self.sub_counters(H_BLOCKS, 1, MIN_BLOCK << b.order)?;'
 assert old in text;text=text.replace(old,old+'\n        research::source_free(resource,id,b.order,b.flags);')
 return text
edit(Path('crates/cdk-rsx-store/src/storage.rs'),storage)
for name in ('actor','consuming'):
 p=Path(f'crates/cdk-rsx-store/src/module/{name}.rs')
 if not (out/p).exists():continue
 def actor(text):
  pos=text.index('pub fn upgrade_actor<');at=text.index('    store.operation(|store| {',pos)
  return text[:at]+'    let counters=store.stats()?;\n    crate::storage::research::begin(counters.allocated_bytes,counters.group_reserved_bytes);\n'+text[at:]
 edit(p,actor)
module=out/'crates/cdk-rsx-store/src/storage/research.rs';shutil.copyfile(lane/'instrumentation/research.rs',module)
(evidence/'research.patch').write_text(''.join(changes))
shutil.copyfile(module,evidence/'research.rs')
subprocess.run(['python3',out/'tools/source-manifest.py',evidence/'after.sha256'],check=True)
provenance={'base_sdk':str(sdk),'base_git_head':subprocess.check_output(['git','-C',sdk,'rev-parse','HEAD'],text=True).strip(),
 'base_inventory_sha256':hashlib.sha256((evidence/'before.sha256').read_bytes()).hexdigest(),
 'instrumented_inventory_sha256':hashlib.sha256((evidence/'after.sha256').read_bytes()).hexdigest(),
 'patch_sha256':hashlib.sha256((evidence/'research.patch').read_bytes()).hexdigest(),
 'added_research_module_sha256':hashlib.sha256(module.read_bytes()).hexdigest(),
 'scope':'research-only allocator high-water/reuse; instruction/cycle comparisons forbidden; not replica/Rust-heap peak'}
(out/'RESEARCH_SDK.json').write_text(json.dumps(provenance,indent=2)+'\n');(evidence/'provenance.json').write_text(json.dumps(provenance,indent=2)+'\n');print(out)
