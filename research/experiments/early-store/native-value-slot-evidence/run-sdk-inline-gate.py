from pathlib import Path
import time,subprocess,json,os,re
p=Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round1');root=p/'worktrees/sdk-inline'
env=os.environ.copy();env['CARGO_TARGET_DIR']=str(p/'sdk-inline-native-target');env['CARGO_BUILD_JOBS']='4'
cmd=['cargo','test','--manifest-path',str(root/'ver1/Cargo.toml'),'--package','cdk-rsx-store','--package','cdk-rsx-collections','--locked','--offline']
start=time.monotonic();first_test=None;compile_report=None;waiting=[];results=[]
with (p/'sdk-inline-full-tests.log').open('w') as log:
 proc=subprocess.Popen(cmd,cwd=root,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
 for line in proc.stdout:
  log.write(line);log.flush()
  elapsed=time.monotonic()-start
  if 'Blocking waiting' in line:waiting.append(line.strip())
  if 'Running ' in line and first_test is None:first_test=elapsed
  if 'Finished `test` profile' in line:compile_report=line.strip()
  m=re.search(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',line)
  if m:results.append(tuple(map(int,m.groups())))
 code=proc.wait()
result={'exit':code,'wall_seconds':time.monotonic()-start,'initial_compilation_seconds':first_test,'tests_and_doctest_compilation_seconds':None if first_test is None else time.monotonic()-start-first_test,'cargo_compilation_report':compile_report,'target_wait_messages':waiting,'groups':len(results),'passed':sum(r[0] for r in results),'failed':sum(r[1] for r in results),'ignored':sum(r[2] for r in results)}
(p/'sdk-inline-full-tests.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result),flush=True)
raise SystemExit(code)
