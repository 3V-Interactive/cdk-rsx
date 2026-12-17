#!/usr/bin/env python3
"""Exercise two installed controls on independent paths in one faulty image."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

from nested_owner import FIXTURE, PROOF, ROOT, copy_fixture, require


SCENARIO = ROOT / 'tests/pocketic/nested-owner/graph.mjs'
PAIRS = SCENARIO.with_name('rehearse.mjs')
HELPER = ROOT / 'verification/proofs/reducer-graph/reducer_graph.rs'
MODEL = PROOF / 'Nested.tla'
DRIVER = PROOF / 'nested.rs'


def compare(cli, jar, root, manifest, out, faulty=False):
    app = root / FIXTURE / 'Cargo.toml'
    proc = subprocess.run([
        cli, 'model', 'compare', '--target', 'ic', '--tlc-jar', jar, '--model', MODEL, '--input', DRIVER,
        '--input', HELPER, '--build-manifest', manifest, '--installed-scenario', SCENARIO,
        '--offline', '--require-outcome', 'commit', '--require-outcome', 'refusal',
        '--min-states', '74', '--out-dir', out, '--',
        'cargo', 'test', '--offline', '--locked', '--manifest-path', app, '--lib',
        'notices::nested::nested_graph', '--', '--ignored', '--exact',
    ], cwd=ROOT)
    report = json.loads((out / 'report.json').read_text())
    receipt = out / 'installed-test.json'
    observation = json.loads(receipt.read_text())
    require(observation['status'] == 'PASS' and observation['phase'] == 'observation'
            and observation['comparison'] == 'not-run', 'Expected a separate observation receipt')
    wasm = json.loads(manifest.read_text())['wasmSha256']
    require(report['target'] == 'ic' and report['importable'] is False
            and report['installation']['wasmSha256'] == wasm
            and report['installation']['receipt']['sha256'] == hashlib.sha256(receipt.read_bytes()).hexdigest(),
            'Expected an observation of this exact image')
    require(report['final'] is True and report['phase'] == 'installed'
            and report['native']['status'] == 'matched'
            and (report['states'], report['actions'], report['transitions']) == (74, 20, 1480)
            and report['outcomes'] == {'commit': 220, 'refusal': 1260}
            and report['standards'] == [] and MODEL.stem in report['loadedModules'],
            'Missing native evidence in final installed comparison')
    for path in (MODEL, DRIVER, HELPER, jar, receipt):
        require(report['files'][str(path.resolve())] == hashlib.sha256(path.read_bytes()).hexdigest(),
                f'Missing or stale comparison input {path}')
    if faulty:
        require(proc.returncode != 0 and report['status'] == report['installed']['status'] == 'refuted',
                'Expected a semantic divergence on the installed path')
        require('matchedEdges' not in report, 'A refuted comparison advertised matched edges')
        edge = report['counterexample']
        require(edge['stage'] == 'installed' and edge['prefix'] == [] and edge['action'] == [0, 0, 1]
                and edge['expected']['after'][2] == 1 and edge['observed']['after'] == edge['before']
                and edge['observed']['kind'] == edge['expected']['kind'] == 'commit'
                and edge['observed']['reply'] == edge['expected']['reply'] == [-1],
                f'Expected a lost setting at the endpoint, saw {edge}')
    else:
        require(proc.returncode == 0 and report['status'] == 'bounded'
                and report['installed']['status'] == 'matched'
                and report['installed']['steps'] == report['installed']['distinctTransitions'] == 8
                and report['installed']['outcomes'] == {'commit': 4, 'refusal': 4},
                'Missing native or installed coverage')
        exports = report['matchedEdges']
        observed = observation['graph']
        require(exports['schema'] == 1 and exports['initial'] == observed['initial'],
                'Wrong exported initial state')
        rows = {}
        for name, count in [('native', report['transitions']), ('installed', report['installed']['steps'])]:
            identity = exports[name]
            body = (out / identity['file']).read_bytes()
            rows[name] = [json.loads(line) for line in body.splitlines()]
            require(hashlib.sha256(body).hexdigest() == identity['sha256']
                    and len(rows[name]) == identity['rows'] == count, f'Invalid {name} export')
        before = observed['initial']
        for step, edge in zip(observed['steps'], rows['installed'], strict=True):
            require(edge == dict(before=before, **step) and edge in rows['native'],
                    'Installed path diverged from readback or native graph')
            before = edge['after']
    return wasm, report['graphSha256']


def reject_hidden_payload(cli, manifest, out, wasm):
    # This path starts from genesis with the default preference and checks
    # the paired dispatches before invoking the mutated setting endpoint.
    proc = subprocess.run([cli, 'test', '--artifact', manifest, '--scenario', PAIRS,
                           '--output', out], cwd=ROOT, capture_output=True, text=True)
    require(out.exists(), f'No paired dispatch observation: {proc.stderr[-1000:]}')
    observation = json.loads(out.read_text())
    require(proc.returncode != 0 and observation['status'] == 'FAIL'
            and observation['assertionsPassed'] is False and 'cleanupError' not in observation
            and observation['scenario']['sha256'] == hashlib.sha256(PAIRS.read_bytes()).hexdigest()
            and observation['artifact']['sha256'] == hashlib.sha256(manifest.read_bytes()).hexdigest()
            and observation['installedWasmSha256'] == wasm
            and observation['error'].startswith(
                'AssertionError [ERR_ASSERTION]: original reason at block 2: hidden display'),
            f'Expected only the reason mismatch after the second dispatch: {observation}')
    print('Detected a display dependency visible only in the second recorded payload', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('cli', 'jar', 'manifest', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args()
    cli, jar, out = args.cli.resolve(), args.jar.resolve(), args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    good, graph = compare(cli, jar, ROOT, args.manifest.resolve(), out / 'normal')
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        copy_fixture(root)
        file = root / FIXTURE / 'src/lib.rs'
        source = file.read_text()
        site = 'app.notices().set_compact(value)'
        require(source.count(site) == 1, 'Expected one preference endpoint')
        file.write_text(source.replace(site, 'app.notices().set_compact(!value)'))
        # The graph never calls publish_pair. In the separate pair scenario
        # change only a field absent from the serial, rows and both indexes.
        pair = root / FIXTURE / 'src/notices/mod.rs'
        source = pair.read_text()
        reason = 'format!("Detour after {last}, prior count {count}")'
        require(source.count(reason) == 1, 'Expected one derived detour reason')
        pair.write_text(source.replace(reason, '''
            if count == 2 && !self.service.totals.view(self.memory.access()).read()?.1 {
                "hidden display".into()
            } else { ''' + reason + ' }'))
        images = root / 'images'
        extras = [v for path in (MODEL, DRIVER, HELPER, SCENARIO, PAIRS,
                                 ROOT / 'tests/pocketic/package-lock.json',
                                 ROOT / 'tests/pocketic/generated-artifact.mjs',
                                 ROOT / 'tests/pocketic/rechain-verification.mjs')
                  for v in ('--source-file', path)]
        subprocess.run([cli, 'build', '--manifest-path', root / FIXTURE / 'Cargo.toml',
                        '--name', 'wrong-setting', '--out-dir', images,
                        '--offline', '--locked', *extras], cwd=ROOT, check=True)
        print('Expecting the installed endpoint to diverge despite a matching native graph', flush=True)
        bad, fault_graph = compare(cli, jar, root, images / 'wrong-setting.manifest.json', out / 'mutation', True)
        require(good != bad, 'Expected distinct Wasm images')
        require(graph == fault_graph, 'Expected the same projected graph for both installed images')
        reject_hidden_payload(cli, images / 'wrong-setting.manifest.json', out / 'payload.json', bad)


if __name__ == '__main__':
    main()
