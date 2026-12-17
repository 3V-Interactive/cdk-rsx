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


def check_private(app, relative, attempt, code, diagnostic):
    # Compile each bypass separately. An unrelated failure cannot satisfy
    # either control. The original fixture already compiled in compare().
    file = app / relative
    source = file.read_text()
    file.write_text(source + '\n' + attempt + '\n')
    result = subprocess.run([
        'cargo', 'test', '--locked', '--offline', '--lib', '--no-run',
        '--manifest-path', app / 'Cargo.toml', '--message-format=json',
    ], cwd=ROOT, text=True, capture_output=True)
    file.write_text(source)
    messages = [json.loads(line) for line in result.stdout.splitlines()]
    errors = [row['message'] for row in messages if row['reason'] == 'compiler-message'
              and row['message']['level'] == 'error']
    require(result.returncode == 101 and len(errors) == 1
            and (errors[0].get('code') or {}).get('code') == code
            and diagnostic in errors[0]['message']
            and any(span['is_primary'] and span['file_name'].endswith(relative)
                    and span['line_start'] > len(source.splitlines())
                    for span in errors[0]['spans']),
            f'Expected only {code} at {relative} for {diagnostic}, saw {errors}\n{result.stderr[-2000:]}')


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


def copy_fixture(root):
    # Keep the canonical workspace and lock. Only the test canister will change.
    for name in ('cdk-rsx', 'verification'):
        (root / name).symlink_to(ROOT / name, target_is_directory=True)
    shutil.copytree(ROOT / 'tests/canisters', root / 'tests/canisters',
                    ignore=shutil.ignore_patterns('target', 'tmp', 'node_modules', '.git'))
    for name in ('Cargo.toml', 'Cargo.lock'):
        shutil.copyfile(ROOT / 'tests' / name, root / 'tests' / name)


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
        copy_fixture(root)
        file = root / FIXTURE / 'src/notices/totals/mod.rs'
        source = file.read_text()
        site = 'data.count.checked_add(1)'
        require(source.count(site) == 1, 'Expected one counter increment')
        file.write_text(source.replace(site, 'data.count.checked_add(if data.compact { 2 } else { 1 })'))
        print('Expecting a replay divergence after an unlogged preference change', flush=True)
        compare(root, jar, out / 'mutation', mutation=True)
        file.write_text(source)
        app = root / FIXTURE
        check_private(app, 'src/notices/mod.rs', 'use directory::memory::current::KEY as _;',
                      'E0603', '`KEY` is private')
        check_private(app, 'src/lib.rs', '''fn bypass() {
    root::with(|app| {
        let _ = app.notices().reducer();
        Ok(())
    })
}''', 'E0624', '`reducer` is private')
    print('Local and recorded trees matched. The dependency mutation and both privacy controls were detected.')


if __name__ == '__main__':
    main()
