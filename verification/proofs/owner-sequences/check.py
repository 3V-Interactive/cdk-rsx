#!/usr/bin/env python3
"""Check receipt expiry, suffix induction and the finite Vec/Queue graph."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / 'tools'))
import app_kit
import reducer_graph as graph
from tlc_result import digest, require, validate


def receipts(jar, out):
    files, pin, module, config = app_kit.design(HERE / 'ReceiptQueue.tla', None)
    require(digest(jar.read_bytes()) == pin, 'Expected the pinned TLC jar')
    goals = ['NeverFull', 'NeverConflict', 'NeverReplay', 'NeverReuse', 'NeverExpired',
             'NeverBlockedTail', 'NeverFifoReuse']
    checks = list(app_kit.cases(config.decode(), goals))
    for fault, law in [('Late', 'NoExpired'), ('Repeat', 'NoRepeat'),
                       ('Evict', 'Retention'), ('Recompute', 'Replies'), ('Compact', 'Replies')]:
        checks.append((fault, config.decode().replace('"None"', f'"{fault}"'), law))
    results = []
    for name, cfg, expected in checks:
        code, log = app_kit.execute(jar, out, files, module, name, cfg)
        results.append(validate(name, expected, code, log))
    require(results[0]['queuedAtExit'] == 0 and results[0]['distinctStates'] == 2946,
            'Incomplete receipt search or changed policy census')
    return results


def native(out, model):
    import sdk_contracts as sdk
    spec = sdk.audit_source()
    sdk.check_toolchain(spec)
    source = HERE / 'native.rs'
    with tempfile.TemporaryDirectory(dir=out) as temp:
        stage = Path(temp)
        env = dict(os.environ, RUSTUP_AUTO_INSTALL='0', CARGO_NET_OFFLINE='true',
                   CARGO_TARGET_DIR=str(stage / 'target'), TMPDIR=str(stage),
                   CDK_RSX_GRAPH_HELPER=str(graph.HELPER))
        manifest = sdk.stage_caller(spec, env, out, stage / 'consumer', 'owner-sequences',
                                    source, ('cdk-rsx-collections', 'cdk-rsx-engine-hylix',
                                             'cdk-rsx-platform'))
        lock = manifest.with_name('Cargo.lock')
        resolution = sdk.sha(lock)
        cmd = ['cargo', 'test', '--offline', '--locked', '--manifest-path', str(manifest),
               '--target', spec['target'], '--lib', '--', '--exact', 'compare_sequences']
        graph.compare(model, *graph.observe(cmd, out, 'sdk', model, dict(env, SEQUENCE_WRONG_END='0')))
        wrong = graph.observe(cmd, out, 'wrong-end', model, dict(env, SEQUENCE_WRONG_END='1'))
        try:
            graph.compare(model, *wrong)
        except graph.Mismatch as error:
            details = error.details
            require(details.get('action') == (9, 0)
                    and details['expected']['after'] != details['observed']['after']
                    and details['expected']['reply'] != details['observed']['reply'],
                    'Unexpected wrong-end counterexample')
        else:
            raise ValueError('Wrong-end mutation escaped')
        require(sdk.sha(lock) == resolution and sdk.sha(source) == sdk.sha(manifest.with_name('lib.rs'))
                and spec == sdk.audit_source(), 'Native inputs changed')
    return dict(status='matched', sdk=spec['sdkSha256'], lock=resolution, wrongEnd=details)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--native', action='store_true', help='Requires a provisioned SDK checkout')
    args = parser.parse_args()
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    files = [HERE / name for name in ('SequenceGraph.tla', 'ReceiptQueue.tla', 'ReceiptQueue.cfg',
                                       'Window.smt2', 'native.rs', 'check.py')]
    files.extend([graph.HELPER, HERE.parent / 'app-kit/OwnerSequences.tla'])
    hashes = {p.name: graph.digest(p) for p in files}
    version = subprocess.check_output(['z3', '-version'], text=True, timeout=30).strip()
    require(version == 'Z3 version 4.15.4 - 64 bit', 'Expected Z3 4.15.4')
    answers = subprocess.check_output(['z3', HERE / 'Window.smt2'], text=True, timeout=30).splitlines()
    require(answers == ['unsat'] * 3 + ['sat'] * 2, 'Suffix induction or control failed')
    cases = receipts(args.jar, out)
    model = graph.check_model(HERE / 'SequenceGraph.tla', (), args.jar, out,
                              ('commit', 'refusal', 'busy'), min_states=15)
    require(len(model.edges) == 390 and len(model.actions) == 26, 'Sequence graph census changed')
    comparison = native(out, model) if args.native else None
    require(hashes == {p.name: graph.digest(p) for p in files}, 'Sequence inputs changed')
    report = dict(status='bounded', importable=False, files=hashes, receipts=cases,
                  suffixInduction=answers, graphSha256=model.fingerprint(), native=comparison,
                  states=len(model.paths()), actions=len(model.actions), transitions=len(model.edges))
    (out / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')
    print(f"Checked {len(cases)} receipt cases, suffix induction and {len(model.edges)} edges"
          + (' against Nyxus and Hylix' if args.native else ' in the model only'))


if __name__ == '__main__':
    main()
