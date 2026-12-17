#!/usr/bin/env python3
"""Compare Store's symbolic transfer entry with fresh native and installed executions."""
import argparse
import json
from pathlib import Path
import subprocess

import run_receipt
import sdk_contracts
import source_kani
import transfer_wasm
import typed_dispatch as typed
from tlc_result import digest, require

ROOT = typed.ROOT
PROOF = ROOT / 'verification/proofs/installed-transfer'
DRIVER = PROOF / 'driver.rs'
CANISTER = ROOT / 'tests/canisters/rrt-typed-dispatch'
POCKET = ROOT / 'tests/pocketic/typed-dispatch.mjs'
BUILDER = ROOT / 'cdk-rsx/tools/build-app.py'
CONFIG = ROOT / 'benches/ci/config.json'
ACCOUNT = typed.PROOFS / 'accounts.rs'
FIELDS = ('from', 'to', 'fromTag', 'toTag')
MAX = 2**64 - 1
TARGETS = ('wasm64-unknown-unknown', 'wasm32-unknown-unknown')


def inputs():
    return (Path(__file__), *transfer_wasm.INPUTS,
            DRIVER, POCKET, CONFIG, BUILDER, ROOT / 'tests/Cargo.lock',
            ROOT / 'tests/Cargo.toml', CANISTER / 'Cargo.toml', *sorted(CANISTER.rglob('*.rs')),
            *(POCKET.parent / name for name in ('generated-artifact.mjs', 'verify-build.mjs',
                                                'session.mjs', 'strict-tick.mjs', 'package-lock.json')),
            *typed.inputs(), *sdk_contracts.inputs())


def native_stage():
    # Keep both the readback and transaction bodies verbatim. Exclude only the
    # symbolic harnesses, which rely on Kani intrinsics unavailable to rustc.
    files = typed.staged_sources('proof')
    cases = typed.PROOFS / 'cases.rs'
    common, marker, _ = cases.read_bytes().partition(b'#[kani::proof]')
    require(marker and b'fn execute(' in common and b'fn readback(' in common,
            'Cannot identify shared transfer code')
    footer = ('include!(' + json.dumps(str(cases)) + ');\nfn main() {}\n').encode()
    require(files['main.rs'].endswith(footer) and files['accounts.rs'] == ACCOUNT.read_bytes(),
            'Unexpected typed dispatch entry')
    files['main.rs'] = files['main.rs'][:-len(footer)] + common + DRIVER.read_bytes()
    return files


def audit_source():
    typed.audit_source()
    native_stage()
    module = CANISTER / 'src/accounts/mod.rs'
    include = '../../../../../verification/proofs/typed-dispatch/accounts.rs'
    require((module.parent / include).resolve() == ACCOUNT and
            module.read_text().count(f'include!("{include}");') == 1, 'Expected the shared account module')


def vectors():
    # Negative requests instruct the host to trap after a successful dispatch.
    def case(x, y, a, b, *requests):
        return dict(initial=dict(zip(FIELDS, map(str, (x, y, a, b)), strict=True)),
                    steps=[dict(amount=str(abs(q)), trap=q < 0) for q in requests])
    return {'cases': [
        case(11, 1, 0, MAX, 0, -4, 4, 8, 7, 1),
        case(MAX, 0, MAX, 0, -MAX, MAX, 1),
        case(3, MAX - 2, 5, 6, 4, 3, -2, 2, 1, 0),
        case(MAX, MAX, 1, 1, 0, 1, MAX),
        case(MAX, 1, 2**53 + 1, 2**63 + 1, 2**53 + 1, -2**63, 2**63, MAX),
    ]}


def expected(cases):
    """Use unbounded integers, with error precedence independent of the Rust methods."""
    rows = []
    for index, case in enumerate(cases['cases']):
        before = case['initial']
        for i, step in enumerate(case['steps']):
            x, y = int(before['from']), int(before['to'])
            q = int(step['amount'])
            outcome = ('Zero' if q == 0 else 'Insufficient' if x < q else
                       'Overflow' if y + q > MAX else 'Success')
            applied = before.copy()
            if outcome == 'Success':
                applied.update({'from': str(x - q), 'to': str(y + q)})
            if step['trap']:
                require(outcome == 'Success', 'Trap control must follow an accepted change')
                outcome = 'Trap'
            after = before if step['trap'] else applied
            rows.append(dict(case=index, step=i, before=before, **step,
                             outcome=outcome, applied=applied, after=after))
            before = after
    return rows


def line(state):
    return ' '.join(state[field] for field in FIELDS)


def native(stage, rows):
    files = native_stage()
    stage.mkdir()
    for name, body in files.items():
        path = stage / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(body)
    program = stage / 'driver'
    subprocess.run(['rustc', '--edition=2024', '-O', stage / 'main.rs', '-o', program], check=True)
    requests = ''.join(line(r['before']) + ' ' + r['amount'] + '\n' for r in rows)
    result = subprocess.run([program], input=requests, text=True, stdout=subprocess.PIPE,
                            check=True, timeout=60)
    want = [('Success' if r['trap'] else r['outcome']) + ' ' + line(r['applied']) for r in rows]
    require(result.stdout.splitlines() == want, 'Native transfer or pre-trap state differs from oracle')
    (stage / 'observed.txt').write_text(result.stdout)
    return dict(binary=digest(program.read_bytes()), sources=source_kani.hashes(files),
                observations=digest(result.stdout.encode()))


def validate_report(actual, rows, target, wasm, pocket):
    # Python equates True with 1. Compare canonical JSON to keep the Wire
    # observation types exact, along with order, length and every field.
    want = dict(schema=1, target=target, wasmSha256=wasm, pocketicSha256=pocket, observations=rows)
    require(json.dumps(actual, sort_keys=True) == json.dumps(want, sort_keys=True),
            f'{target}: installed trace, target or artifact identity mismatch')


def verify_build(stem, target, checkout):
    build = json.loads(stem.with_suffix('.manifest.json').read_text())
    wasm = digest(stem.with_suffix('.wasm').read_bytes())
    require(build['sourceUnchangedDuringBuild'] is True and build['commit'] == checkout['factory']
            and build['canonicalBuild']['target'] == target and build['wasmSha256'] == wasm
            and build['canonicalBuild']['manifest_path'] == str(CANISTER / 'Cargo.toml'),
            'Wrong build identity')
    for path in (ACCOUNT, *typed.SDK, *CANISTER.rglob('*.rs')):
        entries = [row for row in build['sources'] if row['path'] == str(path)]
        require(len(entries) == 1 and entries[0]['sha256'] == digest(path.read_bytes()),
                f'{target}: unbound source {path}')
    return wasm


def installed(scratch, out, vectors_path, rows, binary, target, checkout):
    out.mkdir()
    folder = scratch / target
    stem = folder / 'typed-dispatch'
    subprocess.run(['python3', '-B', BUILDER, '--manifest-path', CANISTER / 'Cargo.toml',
                    '--source-file', ACCOUNT, '--name', stem.name, '--out-dir', folder,
                    '--wasm-target', target, '--locked', '--offline'], cwd=ROOT, check=True)
    wasm = verify_build(stem, target, checkout)
    decisions = transfer_wasm.prove(stem, target, out)
    result = out / 'trace.json'
    subprocess.run(['node', POCKET, stem, vectors_path, result, binary, target], cwd=ROOT, check=True)
    pocket = json.loads(CONFIG.read_text())['pocketIcSha256']
    validate_report(json.loads(result.read_text()), rows, target, wasm, pocket)
    require(verify_build(stem, target, checkout) == wasm, 'Build changed during observation')
    return dict(target=target, wasm=wasm, pocketIc=pocket, trace=digest(result.read_bytes()),
                arithmetic=decisions, manifest=digest(stem.with_suffix('.manifest.json').read_bytes()))


def check(scratch, out, binary):
    checkout = run_receipt.checkout(ROOT)
    before = source_kani.snapshot(inputs())
    audit_source()
    sdk_contracts.check_toolchain(sdk_contracts.read_manifest())
    scratch.mkdir(parents=True, exist_ok=True)
    out.mkdir(parents=True, exist_ok=False)
    cases = vectors()
    vectors_path = out / 'vectors.json'
    vectors_path.write_text(json.dumps(cases, indent=2) + '\n')
    rows = expected(cases)
    require(all(int(row['amount']) != transfer_wasm.SKIP_AMOUNT for row in rows),
            'The caller control must exercise an amount outside the installed histories')
    native_info = native(scratch / 'native', rows)
    images = [installed(scratch, out / target, vectors_path, rows, binary, target, checkout)
              for target in TARGETS]
    require(run_receipt.checkout(ROOT) == checkout and source_kani.snapshot(inputs()) == before,
            'Transfer inputs changed during comparison')
    report = dict(schema=1, checkout=checkout, status='checked', importable=False,
                  scope='Decision arithmetic, ordered caller stores under the fixture ABI, '
                        'and finite installed transfer histories',
                  sources=before, native=native_info, images=images,
                  installsPerTarget=len(cases['cases']), stepsPerTarget=len(rows),
                  trapsPerTarget=sum(row['trap'] for row in rows))
    (out / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')
    print(f'Checked two decisions, their caller and {len(rows)} installed steps '
          f'per target on {len(images)} targets')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--scratch', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--pocket-ic', required=True, type=Path)
    args = parser.parse_args()
    check(args.scratch.resolve(), args.output.resolve(), args.pocket_ic.absolute())
