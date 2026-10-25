#!/usr/bin/env python3
"""Observe actual descendants' inherited advisory-lock FDs during a real build."""
import json, os, subprocess, sys, time
from pathlib import Path
lane=Path(__file__).resolve().parent
label=sys.argv[1]
command=sys.argv[2:]
events=[]
seen=set()
def children(pid):
    found=set()
    try:
        for task in Path(f'/proc/{pid}/task').iterdir():
            try:found.update(int(v) for v in (task/'children').read_text().split())
            except (OSError,ValueError):pass
    except OSError:pass
    return sorted(found)
def descendants(pid):
    found=[];todo=children(pid)
    while todo:
        q=todo.pop();found.append(q);todo.extend(children(q))
    return found
with (lane/f'{label}-build.log').open('w') as log:
    child=subprocess.Popen(command,stdout=log,stderr=subprocess.STDOUT)
    while child.poll() is None:
        for pid in descendants(child.pid):
            try:
                argv=Path(f'/proc/{pid}/cmdline').read_bytes().decode().rstrip('\0').split('\0')
                exe=os.readlink(f'/proc/{pid}/exe')
                role=Path(exe).name
                if role not in ('cargo','rustc','cdk-rsx-wasm'):continue
                fds=[]
                for q in Path(f'/proc/{pid}/fd').iterdir():
                    try:
                        target=os.readlink(q)
                        if '.cdk-rsx-build-locks/' not in target:continue
                        info=Path(f'/proc/{pid}/fdinfo/{q.name}').read_text()
                        st=q.stat()
                        fds.append(dict(fd=int(q.name),target=target,inode=st.st_ino,fdinfo=info))
                    except OSError:pass
                key=(pid,tuple(argv),tuple(v['target'] for v in fds))
                if key not in seen:
                    seen.add(key);events.append(dict(pid=pid,executable=exe,argv=argv,gates=fds))
            except (OSError,UnicodeError):pass
        time.sleep(0.001)
    result=child.wait()
summary={
    'label':label,'exit_code':result,'observer':'/proc descendants across all parent threads, no compiler wrappers',
    'events':events,'observed_roles':sorted({Path(v['executable']).name for v in events}),
    'observed_prepare_gates':any(Path(v['executable']).name=='cdk-rsx-wasm' and 'prepare' in v['argv'] and len(v['gates'])>=2 for v in events),
    'observed_cargo_build_gates':any(Path(v['executable']).name=='cargo' and 'build' in v['argv'] and len(v['gates'])>=2 for v in events),
    'observed_rustc_gates':any(Path(v['executable']).name=='rustc' and len(v['gates'])>=2 for v in events),
}
(lane/f'{label}-inherited-fds.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps({k:v for k,v in summary.items() if k!='events'},indent=2))
sys.exit(result)
