#!/usr/bin/env python3
import argparse,json,subprocess
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('roles',nargs='+');a=p.parse_args()
root=Path('/dev/shm/newstack-compat-qualification-20261028')
logs=Path('/srv/shared/code/newstack/playground/compat-qualification-20261028/logs')
for role in a.roles:
 source_role = 'candidate' if role == 'unqualified' else role
 sdk = (root/source_role/'cdk-rsx').resolve()
 output = root/'artifacts'/role
 command=['python3',str(sdk/'ver1/tools/build-app.py'),'--manifest-path',str(root/source_role/'tests/Cargo.toml'),
          '--package','engine-composition-probe-canister','--name','composition','--out-dir',str(output),'--offline','--locked']
 if role in ('layout','meaning','trap'):
  command += ['--compatibility-candidate',str(root/'plan/aliases.json')]
 print('Building',role,flush=True)
 with (logs/f'build-{role}.log').open('w') as log:
  subprocess.run(command,check=True,stdout=log,stderr=subprocess.STDOUT)
 print('Prepared',output/'composition.wasm',flush=True)
