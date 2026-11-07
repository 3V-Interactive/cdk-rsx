#!/usr/bin/env python3
"""Actual Nyxus intrusive slab headers and supplied-span slot ownership joins."""
from pathlib import Path
import argparse,datetime,fcntl,hashlib,json,subprocess,sys,tomllib,uuid
import kani,kani_obligations,checkpoint_seal,run_receipt,nyxus_histories,minima_wrappers,native_witness,slab_release_fragment,slab_allocation_fragment

ROOT=kani.ROOT;SOURCE=kani.PLATFORM/'transient.rs';ALLOCATION=SOURCE.with_name('allocation.rs')
PROOFS=ROOT/'verification/proofs/nyxus-slabs';MANIFEST=Path(__file__).with_suffix('.toml')
SUITES={
    'link-heap':('heap_prepend_actual_populated_header','prepend'),
    'link-hinted':('hinted_prepend_actual_populated_header','prepend'),
    'unlink-heap':('heap_unlink_actual_head_middle_tail','unlink'),
    'unlink-hinted':('hinted_unlink_actual_head_middle_tail','unlink'),
    'head-negative':('negative_prepend_forgets_existing_head','prepend'),
    'middle-negative':('negative_unlink_retains_middle_edge','unlink'),
    'owned-heap':('heap_full_partial_reuse_actual_owned_slot','owned_cycle'),
    'owned-hinted':('hinted_full_partial_reuse_actual_owned_slot','owned_cycle'),
    'owned-negative':('negative_full_partial_keeps_prior_head','owned_cycle'),
}
NEGATIVES={'head-negative':'NEGATIVE_CONTROL_NYXUS_SLAB_OLD_HEAD','middle-negative':'NEGATIVE_CONTROL_NYXUS_SLAB_MIDDLE_EDGE',
    'owned-negative':'NEGATIVE_CONTROL_NYXUS_SLAB_FULL_PARTIAL_HEAD'}
SCOPE=('native64 actual unchanged production Heap/HintedHeap link_slab/unlink_slab; four real distinct owned typed headers, '
    'arbitrary framed payload fields, all77 classes, ordinary domain0/all3 hinted domains, '
    'empty/populated prepend and singleton/head/middle/tail removal; symbolic queried exterior bins/reserved bytes; '
    'structural local header theorem, not a valid whole-Heap/page/slot census, physical span authority, arbitrary history, Rust alias or Wasm theorem')

def register():
    for suite,(name,_) in SUITES.items():kani.EXPECTED_HARNESSES['nyxus-slabs-'+suite]={'transient::proofs::'+name}
    for suite,marker in NEGATIVES.items():kani.NEGATIVE_CONTROLS['nyxus-slabs-'+suite]=marker

def manifest():
    data=tomllib.loads(MANIFEST.read_text())
    files={str(p.relative_to(ROOT/'verification/proofs')):p for p in PROOFS.glob('*.rs')}
    kani.require(set(data['files'])==set(files),'slab authored file membership changed')
    for name,path in files.items():
        kani.require(kani.sha(path)==data['files'][name],'slab authored file changed: '+name)
        kani.require(not any(t in path.read_text() for t in ('kani::assume','kani::stub','#[trusted]','#[ignore]','external_body','admit!')),'unchecked slab proof premise')
    return data

def inputs():
    return list(dict.fromkeys([SOURCE,ALLOCATION,MANIFEST,*[p for p in PROOFS.glob('*.rs')],
        *[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.patch','.nix')]]))

def snapshot():return {str(p.relative_to(ROOT)):kani.sha(p) for p in inputs()}

def sources():
    original=SOURCE.read_bytes();released,_=slab_release_fragment.nonfinal(original);allocated,_=slab_allocation_fragment.stage(original)
    tail=('\npub mod proofs { use super::*;\ninclude!('+json.dumps(str(PROOFS/'headers.rs'))+');\n'
        'include!('+json.dumps(str(PROOFS/'owned.rs'))+');\n'
        '#[cfg(kani)] include!('+json.dumps(str(PROOFS/'kani.rs'))+');\n}\n')
    return {'main.rs':('extern crate core;mod allocation;mod transient;fn main(){}\n').encode(),
        'allocation.rs':ALLOCATION.read_bytes(),'transient.rs':original+released+allocated+tail.encode()}

def verify_stage(output):
    kani.require(all(run_receipt.regular(output/name) and (output/name).read_bytes()==data for name,data in sources().items()),'Nyxus slab canonical complete source changed')

def output_dir(action):
    out=kani.TEMP/('nyxus-slabs-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+action+'-'+uuid.uuid4().hex[:8]);out.mkdir();return out

def environment(output):
    base=kani.environment();env=dict(minima_wrappers.BASE_ENVIRONMENT)
    env.update({name:base[name] for name in ('KANI_HOME','RUSTUP_HOME','RUSTUP_AUTO_INSTALL','RUSTC','CARGO','RUSTUP_TOOLCHAIN','PYTHONDONTWRITEBYTECODE')})
    env.update(PATH=str(kani.KANI/'toolchain/bin')+':'+minima_wrappers.BASE_ENVIRONMENT['PATH'],CARGO_HOME=str(kani.TEMP/'nyxus-slabs-kani-cargo-home'),
        RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)',TMPDIR=str(output/'temp'),CARGO_NET_OFFLINE='true')
    return env

def command(output,suite):
    return list(map(str,[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target','-Z','unstable-options',
        '--harness-timeout','90s','--exact','--export-json',output/'result.json','--harness','transient::proofs::'+SUITES[suite][0]]))

@minima_wrappers.controlled_helpers
def run(suite):
    register();original=run_receipt.checkout(ROOT);spec=manifest();before=snapshot();tools=kani.kani_install.capture(kani.TEMP)
    kani_obligations.required('nyxus-slabs-'+suite,{'transient::proofs::'+SUITES[suite][0]},manifest=spec)
    output=output_dir(suite);files=sources()
    for name,data in files.items():(output/name).write_bytes(data)
    (output/'temp').mkdir();env=environment(output);cmd=command(output,suite)
    receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':{name:kani.sha(output/name) for name in files},
        'binaries':tools,'suite':suite,'scope':SCOPE,'command':cmd,'environment':env,'cwd':str(output),
        'helper_environment':minima_wrappers.BASE_ENVIRONMENT})
    print('NYXUS_SLABS_RUN',suite,output,flush=True)
    code=minima_wrappers.process(output,'run',cmd,env,120)
    receipt.verify();verify_stage(output);kani.require(snapshot()==before,'slab input drift');kani.kani_install.verify(tools,kani.TEMP)
    summary=kani.validate_run(output,'nyxus-slabs-'+suite,code,manifest=spec)
    seal=checkpoint_seal.capture(output,kind='nyxus-slabs',qualification={'suite':suite,'summary':summary,'actual_exit':code})
    print('NYXUS_SLABS_PASS',output,seal,json.dumps(summary),flush=True);return output,seal

def main(argv=None):
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('action',choices=tuple(SUITES)+('all',));args=p.parse_args(argv)
    with (kani.TEMP/'.nyxus-slabs.lock').open('a') as lease:
        fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
        for suite in SUITES if args.action=='all' else (args.action,):run(suite)

if __name__=='__main__':
    try:main()
    except (RuntimeError,OSError,subprocess.CalledProcessError) as error:print(error,file=sys.stderr);sys.exit(1)
