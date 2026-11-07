#!/usr/bin/env python3
"""Source-preserving planner transitions and grouped nullable-row deletion cuts."""
from pathlib import Path
import argparse
import fcntl
import hashlib
import json
import re
import stat
import subprocess
import sys
import tomllib
import uuid

import kani
import run_receipt
from provider_resource import complete_item
import ashroot_planner

ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/relationship-delete'
MANIFEST=Path(__file__).with_suffix('.toml')
PLANNER=ROOT/'ashroot/src/planner.rs'
SUITES={'null-step':('transition.rs','actual_second_null_intent_preserves_frontier_union'),
 'cascade-step':('transition.rs','actual_later_cascade_filters_nulls_without_refunding_work')}
NEGATIVES={}
BASE_PATH='/run/current-system/sw/bin:/usr/bin:/bin'
SCOPES={suite:('Native64 exact plan incoming callback body with reversible explicit state binding, '
 'unchanged actual admit/charge bodies and exact final intent filter; supplied coherent frontier, '
 'visited/nullable union, logical byte charge and prior presence premises; actual std Vec/BTreeSet '
 'over two full table-key identities sharing one arbitrary u8 primary byte, at most two null intents; '
 'lawful immutable finite Graph observation; '+suite+' local transition, no complete planner/Graph '
 'enumeration bridge, arbitrary-history/graph induction, grouped commit, owning backend, IC or rollback theorem; unwind4.') for suite in SUITES}


def require(ok,message):kani.require(ok,'Relationship deletion: '+message)


def strict_file(path):
 path=Path(path)
 require(stat.S_ISREG(path.lstat().st_mode) and all(not p.is_symlink() for p in path.parents),'nonregular/symlink input '+str(path))


def sources():
 paths=[*sorted((ROOT/'ashroot/src').rglob('*.rs')),
  *[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')],
  *sorted(p for p in PROOFS.rglob('*') if p.is_file()),ROOT/'cdk-rsx/ver1/rust-toolchain.toml']
 for path in paths:strict_file(path)
 return list(dict.fromkeys(paths))


def snapshot(paths):return {str(p.relative_to(ROOT)):kani.sha(p) for p in paths}


def selected():
 source=PLANNER.read_text();plan=complete_item(source,'pub fn plan<K: Copy + Ord>(')
 callback=complete_item(plan,'graph.incoming(row, |dependent| {')
 original=callback[callback.index('{'):]
 # Only lexical bindings move to explicit state fields. The inverse must
 # recover the complete original callback bytes, including all error paths.
 names=('rows','visited','null_rows','nullifies','affected','bytes','edges','refusal')
 tokens=kani.kani_obligations.tokens(original)
 edits=[(t.offset,t.offset+len(t.text),'state.'+t.text) for i,t in enumerate(tokens)
  if t.text in names and (i==0 or tokens[i-1].text!='.')]
 projected=original
 for begin,end,replacement in reversed(edits):projected=projected[:begin]+replacement+projected[end:]
 projected=projected.replace('<K>','<u8>')
 restored=projected.replace('<u8>','<K>')
 for name in names:restored=restored.replace('state.'+name,name)
 require(restored==original,'callback state projection changed original bytes')
 start=plan.index('let nullifies = nullifies\n');end=plan.index(';\n    Ok(Plan',start)+1
 filtering=plan[start:end]
 fragments=[callback,filtering,*[complete_item(source,'fn '+name+'(' if name=='charge' else 'fn admit<K: Copy + Ord>(') for name in ('charge','admit')]]
 context=ashroot_planner.context((ROOT/'ashroot/src/lib.rs').read_text())
 declarations='\n'.join(ashroot_planner.declaration(source,marker) for marker in ('pub struct Dependent<K> {','pub struct Nullify<K> {'))
 graph=complete_item(source,'pub trait Graph<K: Copy + Ord> {')
 state='struct StepState {rows:Vec<RowId<u8>>,visited:BTreeSet<RowId<u8>>,null_rows:BTreeSet<RowId<u8>>,nullifies:BTreeSet<Nullify<u8>>,affected:usize,bytes:usize,edges:usize,refusal:Option<Error>}'
 step='fn selected_incoming(graph:&impl Graph<u8>,dependent:Dependent<u8>,state:&mut StepState,limits:Limits)->Result<()>'+projected
 final='fn selected_filter(nullifies:BTreeSet<Nullify<u8>>,visited:&BTreeSet<RowId<u8>>)->Vec<Nullify<u8>>{'+filtering+'\nnullifies\n}'
 program='#![allow(dead_code,unexpected_cfgs)]\nuse std::collections::BTreeSet;\n'+context+declarations+'\n'+graph+'\n'+state+'\n'+step+'\n'+final+'\n'+'\n'.join(fragments[2:])
 return program,fragments


def staged(suite):
 source,fragments=selected()
 source+='\ninclude!('+json.dumps(str(PROOFS/'kani/support.rs'))+');\n'
 source+='#[cfg(kani)] mod proofs {use super::*;include!('+json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+');}\nfn main(){}\n'
 return {'main.rs':source.encode()},fragments


def stage(output,suite):
 files,fragments=staged(suite)
 for name,data in files.items():(output/name).write_bytes(data)
 return {n:kani.sha(output/n) for n in files},fragments


def verify_stage(output,suite):
 files,_=staged(suite)
 require({p.name for p in output.glob('*.rs')}==set(files) and all(run_receipt.regular(output/n) and (output/n).read_bytes()==data for n,data in files.items()),'exact source specialization changed')


def environment(output):
 kani.environment() # readiness only; no ambient values are passed to children
 tool=kani.KANI/'toolchain/bin'
 return {'PATH':str(tool)+':'+BASE_PATH,'LANG':'C','LC_ALL':'C','TZ':'UTC','RUSTUP_AUTO_INSTALL':'0','PYTHONDONTWRITEBYTECODE':'1',
  'RUSTUP_HOME':str(kani.TEMP/'rustup'),'RUSTUP_TOOLCHAIN':kani.PIN['rust_toolchain'],'KANI_HOME':str(kani.TEMP/kani.PIN['home_dir']),
  'RUSTC':str(tool/'rustc'),'CARGO':str(tool/'cargo'),'CARGO_HOME':str(kani.TEMP/'relationship-delete-kani-cargo-home'),
  'CARGO_TARGET_DIR':str(output/'target'),'TMPDIR':str(output/'temp'),'CARGO_NET_OFFLINE':'true','CARGO_BUILD_JOBS':'1',
  'RUSTFLAGS':'--edition=2024 -A dead_code --check-cfg=cfg(test)'}


def command(output,suite):return list(map(str,[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',output/'result.json','--harness','proofs::'+SUITES[suite][1]]))


def profile(suite):return {'target':kani.PIN['target'],'harness_timeout':'90s','global_unwind':4}


def register():
 for suite,(_,name) in SUITES.items():kani.EXPECTED_HARNESSES['relationship-delete-'+suite]={'proofs::'+name}
 for suite,marker in NEGATIVES.items():kani.NEGATIVE_CONTROLS['relationship-delete-'+suite]=marker


def validate(report,suite,code):
 manifest=tomllib.loads(MANIFEST.read_text());summary=kani.validate_report(report,'relationship-delete-'+suite,code,manifest=manifest)
 if suite in NEGATIVES:
  required=kani.kani_obligations.required('relationship-delete-'+suite,kani.EXPECTED_HARNESSES['relationship-delete-'+suite],manifest=manifest)
  designated=[o for items in required.values() for o in items if o.description==kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))]
  failed=[c for r in report['verification_results']['results'] for c in r['checks'] if c['status']=='Failure']
  require(len(designated)==len(failed)==1 and kani.kani_obligations.check_identity(failed[0])==designated[0],'negative failed away from designated assertion')
 return summary


def directory(label):
 out=kani.TEMP/('relationship-delete-'+label+'-'+uuid.uuid4().hex[:8]);out.mkdir();return out


def seal(output,record):
 require(not (output/'completed.json').exists(),'completion already exists')
 files={p.name:kani.sha(p) for p in output.iterdir() if p.is_file()}
 (output/'completed.json').write_text(json.dumps({**record,'artifacts':files},indent=2)+'\n')
 return kani.sha(output/'completed.json')


def run(suite):
 register();checkout=run_receipt.checkout(ROOT);paths=sources();before=snapshot(paths)
 kani.kani_obligations.required('relationship-delete-'+suite,kani.EXPECTED_HARNESSES['relationship-delete-'+suite],manifest=tomllib.loads(MANIFEST.read_text()))
 tools=kani.kani_install.capture(kani.TEMP)
 require(run_receipt.checkout(ROOT)==checkout,'checkout changed during authentication')
 out=directory(suite);files,fragments=stage(out,suite);(out/'temp').mkdir();env=environment(out);argv=command(out,suite)
 receipt=run_receipt.write(ROOT,out,{**checkout,'sources':before,'staged':files,'tools':tools,'scope':SCOPES[suite],'suite':suite,
  'fragments':[hashlib.sha256(f.encode()).hexdigest() for f in fragments],'manifest_sha256':kani.sha(MANIFEST),
  'command':argv,'environment':env,'cwd':str(ROOT),'execution_profile':profile(suite)})
 print('Relationship deletion',suite,out,flush=True)
 with (out/'run.log').open('w') as log:child=subprocess.run(argv,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
 (out/'process.json').write_text(json.dumps({'command':argv,'cwd':str(ROOT),'child_exit_code':child.returncode})+'\n')
 receipt.verify();require(snapshot(paths)==before,'source changed');verify_stage(out,suite);kani.kani_install.verify(tools,kani.TEMP)
 kani.validate_diagnostics((out/'run.log').read_text());summary=validate(json.loads((out/'result.json').read_text()),suite,child.returncode)
 digest=seal(out,{'kind':'kani','suite':suite,'status':kani.result_status('relationship-delete-'+suite),'child_exit_code':child.returncode,'summary':summary})
 print(json.dumps({'output':str(out),'seal_sha256':digest,'child_exit_code':child.returncode,'summary':summary}),flush=True)
 return out,digest


def audit(output,digest):
 output=Path(output);require(run_receipt.regular(output/'completed.json') and kani.sha(output/'completed.json')==digest,'completion seal changed')
 record=json.loads((output/'completed.json').read_text());data=json.loads((output/'inputs.json').read_text());suite=data['suite'];register()
 require(set(record['artifacts'])=={'inputs.json','main.rs','run.log','result.json','process.json'} and all(run_receipt.regular(output/n) and kani.sha(output/n)==h for n,h in record['artifacts'].items()),'artifact population changed')
 require(run_receipt.checkout(ROOT)=={k:data[k] for k in ('factory','sdk','factory_status','sdk_status')} and snapshot(sources())==data['sources'],'source/checkout changed')
 _,fragments=staged(suite)
 require(data['scope']==SCOPES[suite] and data['fragments']==[hashlib.sha256(f.encode()).hexdigest() for f in fragments] and data['manifest_sha256']==kani.sha(MANIFEST),'scope/fragment/inventory changed')
 require(data['command']==command(output,suite) and data['cwd']==str(ROOT) and data['execution_profile']==profile(suite) and data['environment']==environment(output),'canonical invocation changed')
 verify_stage(output,suite);kani.kani_install.verify(data['tools'],kani.TEMP)
 require(json.loads((output/'process.json').read_text())=={'command':data['command'],'cwd':str(ROOT),'child_exit_code':record['child_exit_code']},'actual process changed')
 kani.validate_diagnostics((output/'run.log').read_text());summary=validate(json.loads((output/'result.json').read_text()),suite,record['child_exit_code'])
 require(record['kind']=='kani' and record['suite']==suite and record['status']==kani.result_status('relationship-delete-'+suite) and record['summary']==summary,'result metadata changed')
 return summary


def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('suite',choices=('all','audit',*SUITES),nargs='?',default='all');p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');a=p.parse_args()
 with (kani.TEMP/'.relationship-delete.lock').open('w') as lease:
  fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
  if a.suite=='audit':require(a.output is not None and a.seal_sha256 is not None,'audit requires output+seal');print(audit(a.output,a.seal_sha256));return
  results=[run(s) for s in SUITES] if a.suite=='all' else [run(a.suite)]
  print(json.dumps([{'output':str(o),'seal_sha256':h} for o,h in results],indent=2))

if __name__=='__main__':
 try:main()
 except (RuntimeError,ValueError,KeyError,subprocess.SubprocessError,BlockingIOError) as error:print('Relationship deletion refused:',error,file=sys.stderr);sys.exit(1)
