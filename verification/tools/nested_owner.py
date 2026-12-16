"""Check the real nested owner, then inject a dependency on an unrecorded setting."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
PROOF = ROOT / 'verification/proofs/nested-owner'
FIXTURE = Path('tests/canisters/nested-owner')


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def compare(root, jar, out, *, mutation=False):
    app = root / FIXTURE
    inputs = [Path(__file__), PROOF / 'nested.rs', root / 'tests/Cargo.toml',
              root / 'tests/Cargo.lock', app / 'Cargo.toml', *sorted((app / 'src').rglob('*.rs'))]
    flags = [arg for path in inputs for arg in ('--input', path)]
    run = subprocess.run([
        sys.executable, '-B', Path(__file__).with_name('reducer_graph.py').resolve(),
        '--model', PROOF / 'Nested.tla', '--jar', jar, '--output', out,
        '--min-states', '74', '--require-outcome', 'commit', '--require-outcome', 'refusal',
        *flags, '--', 'cargo', 'test', '--locked', '--offline', '--manifest-path',
        app / 'Cargo.toml', '--lib', 'notices::nested::nested_graph', '--', '--ignored', '--exact',
    ], cwd=ROOT)
    report = json.loads((out / 'report.json').read_text())
    require(report['importable'] is False, 'A finite native graph must remain bounded')
    if mutation:
        require(run.returncode != 0 and report['status'] == 'refuted',
                'Expected a semantic disagreement for an unlogged dependency')
        edge = report['counterexample']
        require(edge['prefix'] == [[0, 0, 1]] and edge['action'] == [1, 1, 1]
                and edge['expected']['after'][1] == 1 and edge['observed']['after'][1] == 2,
                f'Unexpected counterexample: {edge}')
    else:
        require(run.returncode == 0 and report['status'] == 'bounded'
                and (report['states'], report['actions'], report['transitions']) == (74, 20, 1480)
                and report['outcomes'] == {'commit': 220, 'refusal': 1260},
                'Unexpected coverage for the nested owner')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    out, jar = args.output.resolve(), args.jar.resolve()
    out.mkdir(parents=True, exist_ok=False)
    compare(ROOT, jar, out / 'normal')
    # Preserve the locked workspace and actual SDK. Only the test canister's
    # decision changes. No alternate write implementation ships in the Wasm.
    with tempfile.TemporaryDirectory(dir=out) as directory:
        root = Path(directory)
        for name in ('cdk-rsx', 'verification'):
            (root / name).symlink_to(ROOT / name, target_is_directory=True)
        shutil.copytree(ROOT / 'tests/canisters', root / 'tests/canisters')
        for name in ('Cargo.toml', 'Cargo.lock'):
            shutil.copyfile(ROOT / 'tests' / name, root / 'tests' / name)
        file = root / FIXTURE / 'src/notices/totals/mod.rs'
        source = file.read_text()
        site = 'data.count.checked_add(1)'
        require(source.count(site) == 1, 'Expected one counter increment')
        file.write_text(source.replace(site, 'data.count.checked_add(if data.compact { 2 } else { 1 })'))
        print('Expecting a replay divergence after an unlogged preference change', flush=True)
        compare(root, jar, out / 'mutation', mutation=True)
    print('Nested owner matched. The control changed only the recorded count after a local preference update.')


if __name__ == '__main__':
    main()
