#!/usr/bin/env python3
"""Run the standalone neutral-protocol oracle checks, without Cargo or Store."""
from pathlib import Path
import os, shutil, subprocess, tempfile
ROOT=Path(__file__).resolve().parents[4]
HERE=Path(__file__).resolve().parent
with tempfile.TemporaryDirectory(prefix='host-oracle-',dir=HERE) as directory:
    work=Path(directory)
    (work/'api_cases').mkdir()
    for name in ('main.rs','api.rs'):shutil.copyfile(HERE/'host-probe'/name,work/name)
    for name in subprocess.check_output(['git','ls-tree','-r','--name-only','d8635bf','bench/runner/src/api_cases'],cwd=ROOT).decode().splitlines():
        (work/'api_cases'/Path(name).name).write_bytes(subprocess.check_output(['git','show','d8635bf:'+name],cwd=ROOT))
    for source in (HERE/'tooling-overlay/bench/runner/src/api_cases').glob('*.rs'):
        shutil.copyfile(source,work/'api_cases'/source.name)
    compiler=os.environ.get('RUSTC','rustc')
    subprocess.run([compiler,'--edition=2024','--test',str(work/'main.rs'),'-o',str(work/'tests')],check=True)
    subprocess.run([str(work/'tests')],check=True)
    subprocess.run([compiler,'--edition=2024',str(work/'main.rs'),'-o',str(work/'catalog')],check=True)
    (HERE/'host-probe/catalog.tsv').write_bytes(subprocess.check_output([str(work/'catalog')]))
