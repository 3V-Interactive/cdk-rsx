"""Check index laws, witness mutation paths and optionally compare Ashroot natively."""
import argparse
import json
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
VERIFICATION = HERE.parents[1]
sys.path.insert(0, str(VERIFICATION / 'tools'))
import app_kit
from tlc_result import digest, require, validate

WITNESSES = ('NeverAdded', 'NeverEdited', 'NeverDeleted', 'NeverBlocked',
             'NeverDuplicate', 'NeverOrphan')
FAULTS = {'SkipEdit': 'Indexes', 'Collision': 'Integrity', 'Orphan': 'Integrity',
          'Neighbor': 'Frames', 'RefusedWrite': 'Frames', 'PartialClear': 'Integrity'}


def compare(jar, output):
    root = VERIFICATION.parent
    app = root / 'tests/canisters/nested-owner'
    nested = HERE.parent / 'nested-owner'
    require(app.is_dir() and (nested / 'nested.rs').is_file(),
            'Use --native only from a provisioned SDK checkout')
    files = [nested / 'nested.rs', root / 'tests/Cargo.toml', root / 'tests/Cargo.lock',
             app / 'Cargo.toml', *sorted((app / 'src').rglob('*.rs'))]
    subprocess.run([
        sys.executable, '-B', VERIFICATION / 'tools/reducer_graph.py', '--target', 'portable',
        '--model', HERE / 'StreetRows.tla', '--module', nested / 'Nested.tla',
        '--min-states', '74', '--require-outcome', 'commit', '--require-outcome', 'refusal',
        '--jar', jar, '--output', output, *[arg for path in files for arg in ('--input', path)],
        '--', 'cargo', 'test', '--locked', '--offline', '--manifest-path', app / 'Cargo.toml',
        '--lib', 'notices::nested::nested_graph', '--', '--ignored', '--exact',
    ], cwd=root, check=True, timeout=600)
    report = json.loads((output / 'report.json').read_text())
    require(report['status'] == 'bounded' and report['importable'] is False
            and report['native']['status'] == 'matched' and 'OwnerIndexes' in report['loadedModules']
            and (report['states'], report['actions'], report['transitions']) == (74, 20, 1480)
            and report['outcomes'] == {'commit': 220, 'refusal': 1260},
            'Unexpected native directory coverage')
    return {name: report[name] for name in ('graphSha256', 'transitions', 'outcomes')}


def snapshot():
    target = None if (VERIFICATION / 'contracts/selected-target.txt').is_file() else 'portable'
    modules, pin, name, config = app_kit.design(HERE / 'Directory.tla', None, target=target)
    require(name == 'Directory' and 'OwnerIndexes.tla' in modules, 'Missing directory rules')
    tools = {**app_kit.tool_hashes(target), 'check.py': digest(Path(__file__).read_bytes())}
    return modules, pin, config.decode(), tools


def run(jar, output, native):
    modules, pin, config, tools = snapshot()
    require(digest(jar.read_bytes()) == pin, 'Wrong TLC jar')
    require(config.count('Fault = "None"') == 1, 'Expected one fault selector')
    output.mkdir(parents=True, exist_ok=False)
    results = []
    for case in ('Safety', *WITNESSES, *FAULTS):
        if case in FAULTS:
            settings = config.replace('Fault = "None"', f'Fault = "{case}"')
            expected, outcome = FAULTS[case], 'control'
        elif case in WITNESSES:
            settings, expected, outcome = config + case + '\n', case, 'witness'
        else:
            settings, expected, outcome = config, None, 'bounded'
        code, log = app_kit.execute(jar, output, modules, 'Directory', case, settings)
        row = validate(case, expected, code, log)
        require('Finished in ' in log and 'OwnerIndexes' in app_kit.loaded_modules(log),
                f'{case}: incomplete check or missing index module')
        if case == 'Safety':
            require((row['statesGenerated'], row['distinctStates']) == (323, 46),
                    'Directory state or action coverage changed')
        results.append({**row, 'outcome': outcome, 'configSha256': digest(settings.encode())})
        print(f"{case}: {outcome}, {row['distinctStates']} distinct states", flush=True)
    observed = compare(jar, output / 'native') if native else None
    require((modules, pin, config, tools) == snapshot() and digest(jar.read_bytes()) == pin,
            'Index models, kit or tools changed during execution')
    report = dict(schema=1, status='bounded', scope='finite directory and optional native register',
                  importable=False, results=results, native=observed, jarSha256=pin,
                  sourceSha256={k: digest(v) for k, v in modules.items()},
                  toolSha256=tools)
    (output / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--native', action='store_true', help='Compare the real nested owner in a source checkout')
    args = parser.parse_args()
    try:
        run(args.jar.resolve(), args.output.resolve(), args.native)
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'Index check failed: {error}. See {args.output}\n')
