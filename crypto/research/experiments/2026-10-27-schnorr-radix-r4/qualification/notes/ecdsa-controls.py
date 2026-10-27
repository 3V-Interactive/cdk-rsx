import os,subprocess,json,time
from pathlib import Path
b=Path('/dev/shm/newstack-schnorr-radix-r4-20261027');cwd=b/'integration';env=dict(os.environ,CDK_RSX_BENCH_TMPDIR='/dev/shm/radix-pic');rows=[]
for label,artifact in [('control',Path('/dev/shm/newstack-schnorr-radix-r3-20261027/artifacts/xyzz')),('selected',b/'artifacts/selected')]:
 out=b/(label+'-ecdsa');cmd=['node','crypto/bench/fresh-wire.mjs','--artifact',str(artifact),'--out',str(out),'--pocket-ic',str(b/'frozen/pocket-ic'),'--batches','100','--populations','many-keys-distinct','--backends','direct,packed-simd4-dense-g12','--encodings','uncompressed','--hints','hinted','--patterns','valid,mixed','--samples','1','--profiles','0','--symbolize','none']
 if label=='selected':cmd+=['--corpus',str(b/'control-ecdsa/generated-corpus.json')]
 start=time.time()
 with open(b/(label+'-ecdsa.log'),'w')as f:r=subprocess.run(cmd,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT)
 rows.append({'name':label+'-ecdsa','exitCode':r.returncode,'seconds':time.time()-start});print(rows[-1],flush=True)
 if r.returncode:break
(b/'ecdsa-executions.json').write_text(json.dumps(rows,indent=2)+'\n');raise SystemExit(any(r['exitCode']for r in rows))
