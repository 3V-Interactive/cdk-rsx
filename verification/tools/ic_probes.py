"""Fresh installed evidence for the IC service and cycle model checks."""
import json
from pathlib import Path
import subprocess

from tlc_result import digest, require

ROOT = Path(__file__).resolve().parents[2] / 'tests/pocketic'


def add_coverage(parser):
    parser.add_argument('--coverage', choices=('full', 'projection'), default='full',
                        help='Use projection only alongside a full TLC task. Requires --pocket-ic.')


def select(cases, coverage, binary):
    # Still enumerate and validate every named obligation. A combined plan
    # runs the controls and witnesses in its dedicated TLA+ task.
    cases = list(cases)
    if coverage == 'full':
        return cases
    require(coverage == 'projection' and binary, 'Projection coverage requires PocketIC')
    safety = [case for case in cases if case[2] is None]
    require(len(safety) == 1 and safety[0][0] == 'Safety', 'Expected one installed safety projection')
    return safety


def observe(binary, out, directory, source='desk.wat', *, timeout=180):
    root = ROOT / directory
    paths = dict(serverSha256=binary, watSha256=root / source, runnerSha256=root / 'run.mjs',
                 helperSha256=ROOT / 'ic-probe.mjs', sessionSha256=ROOT / 'session.mjs')
    before = {name: digest(path.read_bytes()) for name, path in paths.items()}
    path = out / 'installed.json'
    require(not path.exists() and not path.is_symlink(), 'Expected a fresh PocketIC receipt')
    subprocess.run(['node', paths['runnerSha256'], binary, path], check=True, timeout=timeout)
    body = path.read_bytes()
    report = json.loads(body)
    require(all(report.get(k) == before[k] == digest(p.read_bytes()) for k, p in paths.items()),
            'PocketIC or application probe changed')
    return report, dict(receiptSha256=digest(body), wasmSha256=report['wasmSha256'], **before)
