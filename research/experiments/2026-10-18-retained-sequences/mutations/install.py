#!/usr/bin/env python3
from pathlib import Path
import sys,shutil
fixture=Path(__file__).resolve().parent
root=Path(sys.argv[1])
for suffix,target in [('endpoint.rs','canister/src/lib.rs'),('service.rs','canister/src/service/mod.rs')]:
 p=root/'bench/retained-native'/target
 s=p.read_text(); assert 'fn hash_mutation(' not in s
 p.write_text(s+(fixture/suffix).read_text())
shutil.copy2(fixture/'hash-mutations.rs',root/'bench/retained-native/runner/src/bin/hash-mutations.rs')
