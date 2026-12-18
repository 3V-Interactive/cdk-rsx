#!/usr/bin/env python3
"""Check initialization, observation and inductive steps of one Hylix map shape."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib

import checkpoint_seal
import hylix_map_laws as laws
import kani
import owner_collections as owner
import recorded_process
import run_receipt
import source_kani
from kani import require
from rust_source import complete_item

COMPONENT = 'hylix-induction'
ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs' / COMPONENT
MANIFEST = Path(__file__).with_suffix('.toml')
MODEL = (owner.PROOF / 'OwnerCollections.smt2', owner.PROOF / 'Ledger.smt2', PROOFS / 'projection.smt2')
SOURCE = (Path(laws.__file__), laws.MANIFEST, *MODEL)
QUERIES = (('(not editLaw)', 'unsat'), ('(not transferLaw)', 'unsat'),
           ('hitZero', 'sat'), ('sent', 'sat'), ('depleted', 'sat'))
SUITES = {
    'proof': {'base', 'observe', 'replace', 'transfer'},
    'base-negative': {'base'},
    'read-negative': {'observe'},
    'edit-negative': {'replace'},
    'transfer-negative': {'transfer'},
}
NEGATIVE = {
    'base-negative': 'serializer establishes the induction representation',
    'read-negative': 'fresh lookup refines logical selection',
    'edit-negative': 'edit preserves the next induction representation',
    'transfer-negative': 'transfer preserves the next induction representation',
}
SCOPE = ('Native64 Map<u64,u64>, three ordered keys and arbitrary values. Serializer, '
         'observation and one universally quantified edit or transfer step on the same '
         'canonical leaf representation. Supplied live block, successful scopes, fresh '
         'loans and normal drops. No structural changes, physical provider, Wasm or IC claim.')
CBMC = ('--unwindset', 'memcmp.0:57')
SECONDS = 210


def inputs():
    return (*laws.inputs(), Path(__file__), MANIFEST, Path(owner.__file__),
            Path(owner.tlc_result.__file__), *MODEL, *sorted(PROOFS.glob('*.rs')))


def stage(suite):
    require(suite in SUITES, 'Unknown Hylix induction suite')
    tree = laws.MAP.read_text()
    writer = laws.items(tree, ['struct Node<K, V>', 'impl<K, V> Node<K, V>'])
    methods = laws.items(tree, ['fn encoded_size(', 'fn write_node('])
    transfer = complete_item((laws.PROOFS / 'leaf.rs').read_text(), 'fn partial(')
    code = '\n'.join([
        'include!(' + json.dumps(str(laws.PROOFS / 'storage.rs')) + ');',
        laws.selection(), writer,
        'impl<K: HylixValue, V: HylixValue> Map<K, V> {', methods, '}',
        transfer, 'include!(' + json.dumps(str(PROOFS / 'cases.rs')) + ');', '',
    ])
    if suite == 'base-negative':
        code = laws.once(code, 'value.encode(&mut bytes[value_at..value_at + V::SIZE]);',
                         'value.encode(&mut bytes[key_at..key_at + V::SIZE]);')
    elif suite == 'read-negative':
        code = laws.once(code, 'Self::value_in(bytes, count, index)?', 'Self::value_in(bytes, count, 0)?')
    elif suite == 'edit-negative':
        code = laws.once(code, 'Edit::new(value, block, at)',
                         'Edit::new(value, block, if at == 40 { 32 } else { at })')
    elif suite == 'transfer-negative':
        code = laws.once(code, 'edit(map, dst, credit).unwrap()', 'edit(map, src, credit).unwrap()')
    return {'main.rs': code.encode()}


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    laws.audit_source()
    require(manifest['source'] == source_kani.snapshot(SOURCE),
            'Hylix map source selection or projection changed')
    require(manifest['files'] == {p.relative_to(PROOFS.parent).as_posix(): kani.sha(p)
                                  for p in PROOFS.glob('*.rs')}, 'Hylix induction proof drift')
    require(set(manifest['suites']) == {f'{COMPONENT}-{s}' for s in SUITES},
            'Hylix induction suite drift')
    for suite, harnesses in SUITES.items():
        stage(suite)
        inventory = kani.kani_obligations.required(f'{COMPONENT}-{suite}', harnesses,
                                                  manifest=manifest)
        for rows in inventory.values():
            require(any(item.category == 'cover' for item in rows), 'Missing induction witness')
            if suite in NEGATIVE:
                marker = kani.kani_obligations.normalized(json.dumps(NEGATIVE[suite]))
                require(sum(item.description == marker and item.category == 'assertion'
                            for item in rows) == 1, 'Missing induction control assertion')
    return manifest


def projection_bytes():
    model = '\n'.join(path.read_text() for path in MODEL)
    queries = ''.join(f'\n(push)\n(assert {term})\n(check-sat)\n(pop)\n' for term, _ in QUERIES)
    return (model + queries).encode()


def validate_projection(code, stdout, stderr):
    require(code == 0 and not stderr and stdout.splitlines() == [answer for _, answer in QUERIES],
            'Unexpected Hylix projection result')


def projection():
    checkout = run_receipt.checkout(ROOT)
    before = source_kani.snapshot(inputs())
    audit_source()
    solver = owner.solver_identity(native=True)
    out = Path(tempfile.mkdtemp(prefix=COMPONENT + '-projection-', dir=kani.TEMP))
    print('HYLIX_INDUCTION_RUN projection', out, flush=True)
    path = out / 'projection.smt2'
    path.write_bytes(projection_bytes())
    command = [solver['path'], '-smt2', str(path)]
    env = {'LC_ALL': 'C', 'HOME': str(out), 'TMPDIR': str(out)}
    key = COMPONENT + '-projection'
    receipt = run_receipt.write(ROOT, out, {
        **checkout, 'sources': before, 'staged': {path.name: kani.sha(path)}, 'binaries': solver,
        'suite': key, 'scope': 'Three logical map slots, OCEdit and restricted ocTransfer',
        'command': command, 'environment': env, 'timeout_seconds': 60,
    })
    code = recorded_process.run(out, 'run', command, env, 60, description=key)
    receipt.verify()
    require(source_kani.snapshot(inputs()) == before and path.read_bytes() == projection_bytes()
            and solver == owner.solver_identity(native=True), 'Projection inputs changed')
    require(recorded_process.verify(out, 'run', command, 60, env, description=key) == code,
            'Projection exit changed')
    validate_projection(code, (out / 'run.stdout').read_text(), (out / 'run.stderr').read_text())
    seal = checkpoint_seal.capture(out, kind=key, qualification={'queries': list(QUERIES), 'exit': code})
    print('HYLIX_INDUCTION PASS projection', out, seal, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('audit', 'projection', 'all', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    if args.suite == 'audit':
        audit_source()
        return
    checkout = run_receipt.checkout(ROOT)
    if args.suite in ('all', 'projection'):
        projection()
        if args.suite == 'projection':
            return
    for suite in SUITES if args.suite == 'all' else (args.suite,):
        source_kani.run(COMPONENT, suite, SUITES[suite], scope=SCOPE, inputs=inputs,
                        audit=audit_source, stage=stage, negative=NEGATIVE.get(suite),
                        cbmc_args=CBMC, seconds=SECONDS)
    require(checkout == run_receipt.checkout(ROOT), 'Checkout changed between Hylix obligations')


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, ValueError, OSError, KeyError, subprocess.CalledProcessError) as error:
        print('Hylix induction refused:', error, file=sys.stderr)
        sys.exit(1)
