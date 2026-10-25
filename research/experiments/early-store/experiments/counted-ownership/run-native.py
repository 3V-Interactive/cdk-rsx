#!/usr/bin/env python3
"""Matched native whole-sequence mechanism screen; not IC instructions."""
import argparse, gzip, hashlib, json, os, statistics, subprocess, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]

def sha(data): return hashlib.sha256(data).hexdigest()
def snapshot(root):
    paths=set()
    for directory in ['ver1/crates/cdk-rsx-store','ver1/crates/cdk-rsx-store-derive','ver1/research/experiments/counted-ownership']:
        paths.update(p for p in (root/directory).rglob('*') if p.is_file() and p.suffix in {'.rs','.toml','.lock'})
    paths.update(root/p for p in ['ver1/rust-toolchain.toml','ver1/.cargo/config.toml','ver1/tools/env.sh'])
    return {str(p.relative_to(root)):p.read_text() for p in sorted(paths)}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--baseline',type=Path,required=True)
    parser.add_argument('--target',type=Path,required=True)
    parser.add_argument('--out',type=Path,required=True)
    parser.add_argument('--trials',type=int,default=5)
    parser.add_argument('--updates',type=int,default=512)
    args=parser.parse_args();out=args.out.resolve();out.mkdir(parents=True,exist_ok=True)
    roots={'baseline':args.baseline.resolve(),'candidate':ROOT}
    env=dict(os.environ,CARGO_TARGET_DIR=str(args.target.resolve()),CARGO_BUILD_JOBS='16',CARGO_INCREMENTAL='0',CARGO_UNSTABLE_CHECKSUM_FRESHNESS='true',CARGO_BUILD_FINGERPRINT='content')
    receipt={'scope':'Matched native raw-Store mechanism screen with complete populate/update/cleanup sequences; not IC/cycles/throughput.','target':str(args.target.resolve()),'environment':{k:env.get(k) for k in ['RUSTC','RUSTUP_HOME','CARGO_HOME','CARGO_BUILD_TARGET','CARGO_UNSTABLE_CHECKSUM_FRESHNESS','CARGO_BUILD_FINGERPRINT']},'builds':{},'runs':[]}
    sources={};binaries={}
    for label,root in roots.items():
        sources[label]=snapshot(root);blob=gzip.compress(json.dumps(sources[label],sort_keys=True).encode(),mtime=0);(out/f'{label}-source.json.gz').write_bytes(blob)
        command=['cargo','build','--manifest-path','ver1/research/experiments/counted-ownership/Cargo.toml','--release','--locked','--offline','--message-format=json']
        start=time.monotonic()
        with (out/f'{label}-build.jsonl').open('w') as stdout,(out/f'{label}-build.log').open('w') as stderr:
            subprocess.run(command,cwd=root,env=env,stdout=stdout,stderr=stderr,check=True)
        wall=time.monotonic()-start;assert sources[label]==snapshot(root)
        artifacts=[json.loads(line) for line in (out/f'{label}-build.jsonl').read_text().splitlines() if line.startswith('{')]
        artifact=next(row for row in artifacts if row.get('reason')=='compiler-artifact' and row.get('executable') and row['target']['name']=='counted-ownership-probe')
        original=Path(artifact['executable']);data=original.read_bytes();binary=out/f'{label}-probe';binary.write_bytes(data);binary.chmod(0o755);binaries[label]=binary
        log=(out/f'{label}-build.log').read_text()
        receipt['builds'][label]={'root':str(root),'revision':subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(),'command':command,'wall_seconds':wall,'source_files':len(sources[label]),'source_sha256':sha(blob),'binary_sha256':sha(data),'binary_bytes':len(data),'sources_unchanged':True,'cache_wait_messages':log.count('Blocking waiting for file lock'),'cargo_artifact_fresh':artifact['fresh']}
        (out/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
    cases=[(case,n) for case in ['new','existing'] for n in [1,3,8,32]]+[('unchanged',32)]
    started=time.monotonic()
    for trial in range(args.trials):
        for case,n in cases:
            pair={}
            for label in (['baseline','candidate'] if trial%2==0 else ['candidate','baseline']):
                command=[str(binaries[label]),case,str(n),str(args.updates)]
                raw=subprocess.check_output(command,text=True);row=json.loads(raw);row.update(label=label,trial=trial,command=command);receipt['runs'].append(row);pair[label]=row
            for field in ['case','multiplicity','anchors','updates','head_bytes','reclaim_units','final_resources']:
                assert pair['baseline'][field]==pair['candidate'][field],(field,pair)
            (out/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
    receipt['execution_wall_seconds']=time.monotonic()-started
    receipt['source_unchanged_after_runs']=all(sources[label]==snapshot(root) for label,root in roots.items());assert receipt['source_unchanged_after_runs']
    comparisons=[]
    for case,n in cases:
        rows=[row for row in receipt['runs'] if row['case']==case and row['multiplicity']==n];pairs=[{label:next(row for row in rows if row['trial']==trial and row['label']==label) for label in roots} for trial in range(args.trials)]
        comparisons.append({'case':case,'multiplicity':n,'trials':args.trials,'complete_sequence_median_paired_ratio':statistics.median(p['candidate']['total_nanos']/p['baseline']['total_nanos'] for p in pairs),'update_median_paired_ratio':statistics.median(p['candidate']['phases']['updates']['nanos']/p['baseline']['phases']['updates']['nanos'] for p in pairs),'update_read_bytes':{label:[p[label]['phases']['updates']['read_bytes'] for p in pairs] for label in roots},'update_write_bytes':{label:[p[label]['phases']['updates']['write_bytes'] for p in pairs] for label in roots},'reclaim_units':pairs[0]['candidate']['reclaim_units']})
    receipt.update(passed=True,trials=args.trials,updates=args.updates,comparisons=comparisons)
    (out/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');(out/'comparison.json').write_text(json.dumps(comparisons,indent=2)+'\n')
    print(json.dumps({'passed':True,'build_seconds':{label:r['wall_seconds'] for label,r in receipt['builds'].items()},'execution_wall_seconds':receipt['execution_wall_seconds'],'processes':len(receipt['runs']),'comparisons':comparisons},indent=2))

if __name__=='__main__':main()
