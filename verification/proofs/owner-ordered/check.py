#!/usr/bin/env python3
"""Check composite-key pages, with optional direct Nyxus and Hylix observations."""
import argparse
import itertools
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
TOOLS = HERE.parents[1] / 'tools'
sys.path.insert(0, str(TOOLS))
import app_kit
from tlc_result import digest, require, validate

WITNESSES = {'NeverFull': 4, 'NeverStoredZero': 1, 'NeverClaimed': 1, 'NeverRefused': 1}
CONTROLS = {'LateTie': 2, 'RepeatCursor': 1, 'SkipTail': 2, 'MissingZero': 1}


def snapshot(native):
    files = [HERE / 'BookPages.tla', HERE / 'BookPages.cfg',
             HERE.parent / 'app-kit/OwnerOrdered.tla', HERE / 'check.py',
             TOOLS / 'app_kit.py', TOOLS / 'tlc_result.py', TOOLS / 'app_kit.toml']
    if native:
        files += [HERE / 'native.rs', HERE / 'NativePages.tla', TOOLS / 'sdk_contracts.py']
    return {f.name: f.read_bytes() for f in files}


def laws(jar, output, files):
    modules = {k: files[k] for k in ('OwnerOrdered.tla', 'BookPages.tla')}
    checks = []
    for name, depth in {'Safety': 0, **WITNESSES, **CONTROLS}.items():
        config = files['BookPages.cfg'].decode()
        if depth:
            config += f'\nINVARIANT {name}\n'
        code, transcript = app_kit.execute(jar, output, modules, 'BookPages', name, config)
        row = validate(name, name if depth else None, code, transcript)
        if depth:
            require(len(row['actions']) == depth, f'{name}: wrong path length')
        else:
            require((row['statesGenerated'], row['distinctStates']) == (973, 81),
                    'Wrong map state or action census')
        checks.append(row)
        print(f"{name}: {row['distinctStates']} states", flush=True)
    return checks


def literal(x):
    if isinstance(x, list):
        return '<<' + ','.join(map(literal, x)) + '>>'
    require(type(x) is int and 0 <= x < (1 << 31), 'Invalid numeric observation')
    return str(x)


def compare(jar, output, files, engine):
    data = (output / f'{engine}.jsonl').read_bytes()
    lines = [json.loads(line) for line in data.splitlines()]
    queries = [list(q) for q in itertools.product((0, 4, 9, 44), (0, 7), (0, 2, 17))]
    queries.append([0, 0, 50])
    expected = [[phase, *q] for phase in range(4) for q in queries]
    require(len(lines) == len(expected) + 1 and all(
        isinstance(row, list) and len(row) == 6 and
        all(isinstance(part, list) and all(isinstance(item, list) and len(item) == width
                                           for item in part)
            for part, width in zip(row[4:], (3, 2))) for row in lines),
            'Missing native observations')
    bad = lines.pop(2 * len(queries))
    require([row[:4] for row in lines] == expected and bad[:4] == [1, 4, 0, 2]
            and len(bad[4]) == len(bad[5]) == 2
            and bad[4][0] == [9, 4, 8] and bad[5][0] == [9, 4], 'Wrong queries or cursor control')
    # Inject exactly one wrong field per comparison. Use the actual inclusive
    # scan to challenge both trees. A value-only error keeps both orders.
    good = lines[expected.index(bad[:4])]
    require(good[4] and good[5], 'Missing positive cursor observation')
    wrong = [*good[4][0][:2], good[4][0][2] + 1]
    controls = {
        'MapCursor': [*good[:4], bad[4], good[5]],
        'SetCursor': [*good[:4], good[4], bad[5]],
        'Value': [*good[:4], [wrong, *good[4][1:]], good[5]],
    }
    modules = {k: files[k] for k in ('OwnerOrdered.tla', 'NativePages.tla')}
    results = []
    for suffix, rows in [('Pages', lines), *((name, [row]) for name, row in controls.items())]:
        modules['Observations.tla'] = (
            '---- MODULE Observations ----\nObserved == ' + literal(rows) + '\n====\n').encode()
        name = engine + suffix
        cfg = 'INIT Init\nNEXT Next\nINVARIANT Agreement\n'
        code, transcript = app_kit.execute(jar, output, modules, 'NativePages', name, cfg)
        row = validate(name, 'Agreement' if suffix in controls else None, code, transcript)
        require(row['distinctStates'] == len(rows) + 1, f'{name}: incomplete scan')
        results.append(row)
        print(f'{name}: {len(rows)} queries', flush=True)
    return dict(observationSha256=digest(data), checks=results)


def native(jar, output, files):
    import sdk_contracts as sdk
    spec = sdk.audit_source()
    sdk.check_toolchain(spec)
    name = 'owner-ordered-native'
    with tempfile.TemporaryDirectory(dir=output) as temp:
        stage = Path(temp)
        env = dict(os.environ, RUSTUP_AUTO_INSTALL='0', CARGO_NET_OFFLINE='true',
                   RUSTC=shutil.which('rustc'), CARGO_TARGET_DIR=str(stage / 'target'),
                   TMPDIR=temp, OWNER_OBSERVATIONS=str(output))
        for key in list(env):
            if key in ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER') or (
                    key.startswith(('CARGO_TARGET_', 'CARGO_PROFILE_')) and key != 'CARGO_TARGET_DIR'):
                env.pop(key)
        manifest = sdk.stage_caller(spec, env, output, stage / name, name, HERE / 'native.rs',
                                    ('cdk-rsx-collections', 'cdk-rsx-engine-hylix', 'cdk-rsx-platform'))
        lock = manifest.with_name('Cargo.lock')
        resolution = digest(lock.read_bytes())
        sdk.run_cases(dict(package=name, target='lib', tests=['pages']),
                      manifest, spec['target'], env, output)
        require(digest(lock.read_bytes()) == resolution and manifest.with_name('lib.rs').read_bytes()
                == files['native.rs'], 'Native consumer changed during execution')
    reports = {engine: compare(jar, output, files, engine) for engine in ('nyxus', 'hylix')}
    sdk.check_toolchain(spec)
    require(spec == sdk.audit_source(), 'SDK inputs changed during execution')
    return dict(engines=reports, target=spec['target'], toolchain=spec['toolchain'],
                sdkSha256=spec['sdkSha256'], callerLockSha256=resolution)


def run(jar, output, with_native):
    files = snapshot(with_native)
    pins = tomllib.loads(files['app_kit.toml'].decode())
    pin = pins['jar_sha256']
    require(digest(files['OwnerOrdered.tla']) == pins['libraries']['proofs/app-kit/OwnerOrdered.tla'],
            'Unreviewed OwnerOrdered library')
    require(digest(jar.read_bytes()) == pin, 'Wrong TLC jar')
    output.mkdir(parents=True, exist_ok=False)
    report = dict(schema=1, status='bounded', importable=False, jarSha256=pin,
                  sourceSha256={k: digest(v) for k, v in files.items()}, model=laws(jar, output, files))
    if with_native:
        report['native'] = native(jar, output, files)
    require(snapshot(with_native) == files and digest(jar.read_bytes()) == pin,
            'Inputs changed during execution')
    (output / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--native', action='store_true')
    args = parser.parse_args()
    try:
        run(args.jar.resolve(), args.output.resolve(), args.native)
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'Ordered page check failed: {error}. See {args.output}\n')
