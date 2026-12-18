"""Finite graph admission controls. No verifier or compiler is launched here."""
import io
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import reducer_graph as rg

ROWS = [
    'RG|initial|<<0>>|2',
    'RG|action|<<1,0>>',
    'RG|action|<<1,1>>',
    'RG|step|<<0>>|<<1,0>>|commit|<<>>|<<1>>',
    'RG|step|<<0>>|<<1,1>>|refusal|<<2>>|<<0>>',
    'RG|step|<<1>>|<<1,0>>|busy|<<>>|<<1>>',
    'RG|step|<<1>>|<<1,1>>|trap|<<>>|<<1>>',
]


def log(rows=ROWS):
    return ('Semantic processing of module Rule\nSemantic processing of module ReducerGraph\n'
            + '\n'.join('"' + row.replace(',', ', ') + '"' for row in rows) +
            '\nModel checking completed. No error has been found.\n'
            '5 states generated, 2 distinct states found, 0 states left on queue.\n')


def observed(rows=ROWS):
    return '\n'.join(['RG|begin|challenge', *rows, 'RG|end|challenge'])


class ReducerGraphTests(unittest.TestCase):
    def test_installed_path_requires_continuity_replies_and_outcomes(self):
        graph = rg.model_graph(log())
        denied = dict(action=[1, 1], kind='refusal', reply=[2], after=[0])
        commit = dict(action=[1, 0], kind='commit', reply=[], after=[1])
        busy = dict(commit, kind='busy')
        trace = dict(initial=[0], steps=[denied, denied, commit, busy])
        result = rg.compare_trace(graph, trace, ['commit', 'refusal'])
        self.assertEqual((result['steps'], result['distinctTransitions']), (4, 3))
        with self.assertRaisesRegex(ValueError, 'Unobserved'):
            rg.compare_trace(graph, trace, ['trap'])
        for row in (dict(denied, reply=[1]), dict(denied, after=[1]),
                    dict(denied, kind='commit'), commit):
            with self.subTest(row=row), self.assertRaises(rg.Mismatch) as mismatch:
                # The last row has to start where the previous one ended.
                prior = commit if row == commit else denied
                rg.compare_trace(graph, dict(initial=[0], steps=[prior, row]), [])
            self.assertEqual(mismatch.exception.details['stage'], 'installed')
            self.assertEqual(mismatch.exception.details['prefix'], [tuple(prior['action'])])
        with self.assertRaises(rg.Mismatch):
            rg.compare_trace(graph, dict(trace, initial=[1]), [])

    def test_invalid_installed_observations_cannot_count_as_refutations(self):
        graph = rg.model_graph(log())
        good = dict(action=[1, 0], kind='commit', reply=[], after=[1])
        for row in (None, {}, dict(good, kind='unknown'), dict(good, before=[1]),
                    dict(good, action=[1, 2]), dict(good, after=[True]),
                    dict(good, action=[1, 0.0]), dict(good, reply=[2**31])):
            with self.subTest(row=row), self.assertRaises(ValueError) as error:
                rg.compare_trace(graph, dict(initial=[0], steps=[dict(good, reply=[9]), row]), [])
            self.assertNotIsInstance(error.exception, rg.Mismatch)
        with self.assertRaisesRegex(ValueError, 'Missing installed'):
            rg.compare_trace(graph, dict(initial=[0], steps=[]), [])

    def test_inventory_uses_stable_sdk_labels_and_real_application_paths(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)
            for name in ('tool.jar', 'MyRule.tla', 'MyDesign.tla', 'owner.rs', 'Cargo.lock'):
                (path / name).write_text(name)
            args = SimpleNamespace(example=False, target=None, standard=[], installed_report=None,
                                   jar=path / 'tool.jar', model=path / 'MyRule.tla',
                                   module=[path / 'MyDesign.tla'], input=[path / 'owner.rs', path / 'Cargo.lock'])
            self.assertEqual(rg.target_inputs(args), ('ic', []))
            files = rg.source_hashes(args)
            self.assertIn('verification/tools/reducer_graph.py', files)
            self.assertIn('verification/proofs/app-kit/Rechain.tla', files)
            self.assertIn('verification/proofs/reducer-graph/reducer_graph.rs', files)
            self.assertEqual({name for name in files if Path(name).is_absolute()},
                             {str(p.resolve()) for p in path.iterdir()})
            args.model.write_text('changed')
            self.assertNotEqual(files, rg.source_hashes(args))
            with patch.object(rg, 'run', side_effect=lambda *_: args.input[0].write_text('drift')), \
                    self.assertRaisesRegex(ValueError, 'Input changed'):
                rg.check(args, path)
            alias = path / 'alias.rs'
            alias.symlink_to(args.input[0])
            for duplicate in (alias, args.input[1], args.model, args.module[0], args.jar, path / 'missing'):
                args.input.append(duplicate)
                with self.subTest(duplicate=duplicate), self.assertRaisesRegex(ValueError, 'duplicate input'):
                    rg.source_hashes(args)
                args.input.pop()

    def test_incompatible_targets_exit_before_creating_output_or_running_commands(self):
        with tempfile.TemporaryDirectory() as temp, patch.object(rg, 'execute') as execute:
            out = Path(temp) / 'results'
            for options in (['--target', 'missing'], ['--sibling', 'Extra.tla'],
                            ['--target', 'portable', '--standard', 'icrc'],
                            ['--target', 'portable', '--installed-report', 'install.json']):
                argv = ['compare', '--output', str(out), '--jar', 'tool.jar', '--model', 'Rule.tla',
                        *options, '--', 'app-driver']
                with self.subTest(options=options), patch('sys.argv', argv), \
                        patch('sys.stderr', new_callable=io.StringIO):
                    with self.assertRaises(SystemExit) as caught:
                        rg.main()
                    self.assertEqual(caught.exception.code, 2)
                    self.assertFalse(out.exists())
            execute.assert_not_called()

    def test_adjacent_sources_are_hashed_but_installed_checks_use_only_build_inputs(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            model, rule, other, jar, report = (root / name for name in (
                'App.tla', 'Rule.tla', 'Other.tla', 'tlc.jar', 'installed.json'))
            for path in (model, rule, jar, report):
                path.write_text(path.name)
            args = SimpleNamespace(example=False, target='ic', standard=[], model=model, module=[],
                                   input=[], jar=jar, installed_report=None, sibling=[])
            native = rg.source_hashes(args)
            self.assertIn(str(rule.resolve()), native)
            args.input = [rule]
            self.assertEqual(native, rg.source_hashes(args))
            args.input = []
            args.module = [rule]
            self.assertEqual(native, rg.source_hashes(args))
            self.assertEqual(rg.adjacent_modules(args), [])
            args.module = []
            with patch.object(rg, 'run', side_effect=lambda *_: rule.write_text('drift')), \
                    self.assertRaisesRegex(ValueError, 'Input changed'):
                rg.check(args, root)
            args.installed_report = report
            self.assertNotIn(str(rule.resolve()), rg.source_hashes(args))
            args.sibling = [rule]
            installed = rg.source_hashes(args)
            self.assertEqual(installed[str(rule.resolve())], rg.digest(rule))
            other.write_text('unrecorded')
            self.assertEqual(installed, rg.source_hashes(args))
            self.assertEqual(rg.adjacent_modules(args), [rule])

    def test_comparison_stages_and_hashes_only_the_selected_projection(self):
        def replay(_command, path, *, env, cwd=None):
            if cwd:
                path.write_text(log())
            else:
                rows = observed().replace('challenge', env['CDK_RSX_GRAPH_NONCE'])
                Path(env['CDK_RSX_GRAPH_OUT']).write_text(rows)

        with tempfile.TemporaryDirectory() as temp, patch.object(rg, 'execute', replay):
            root = Path(temp)
            model, custom, jar = (root / f for f in ('Rule.tla', 'MyLibrary.tla', 'tool.jar'))
            for path in (model, custom):
                path.write_text(f'---- MODULE {path.stem} ----\n====\n')
            jar.write_text('jar')
            for target in ('portable', 'ic'):
                ic = target == 'ic'
                report_dir = root / target
                out = report_dir / 'comparison' if ic else report_dir
                argv = ['compare', '--output', str(out), '--jar', str(jar), '--model', str(model),
                        '--module', str(custom), '--target', target]
                if ic:
                    installed = root / 'installed.json'
                    step = dict(action=[1, 0], kind='commit', reply=[], after=[1])
                    steps = [step, dict(step, kind='busy'), dict(step, kind='busy')]
                    installed.write_text(json.dumps(dict(status='PASS', assertionsPassed=True,
                                                         graph=dict(initial=[0], steps=steps))))
                    argv.extend(['--standard', 'icrc', '--installed-report', str(installed)])
                argv.extend(['--', 'app-driver'])
                kit, _ = rg.app_kit.audit_source(target)
                with self.subTest(target=target), patch('sys.argv', argv), \
                        patch('sys.stdout', new_callable=io.StringIO), \
                        patch.object(rg.app_kit, 'audit_source', return_value=(kit, rg.digest(jar))) as audit:
                    rg.main()
                    audit.assert_called_once_with(target)
                    result = json.loads((out / ('pending.json' if ic else 'report.json')).read_text())
                    self.assertEqual(result['target'], target)
                    self.assertEqual(result['status'], 'pending' if ic else 'bounded')
                    self.assertIs(result['final'], not ic)
                    self.assertEqual(result['phase'], 'installed' if ic else 'native')
                    self.assertEqual(result['native']['status'], 'matched')
                    self.assertEqual(result['loadedModules'], ['ReducerGraph', 'Rule'])
                    exports = result['matchedEdges']
                    self.assertEqual((exports['schema'], exports['initial']), (1, [0]))
                    self.assertEqual('installed' in exports, ic)
                    for kind in (['native', 'installed'] if ic else ['native']):
                        path = out / f'{kind}.ndjson'
                        rows = [json.loads(row) for row in path.read_bytes().splitlines()]
                        self.assertEqual(exports[kind], dict(file=path.relative_to(report_dir).as_posix(),
                                                             rows=len(rows), sha256=rg.digest(path)))
                        if kind == 'native':
                            self.assertEqual(rows, [
                                dict(before=[0], action=[1, 0], kind='commit', reply=[], after=[1]),
                                dict(before=[0], action=[1, 1], kind='refusal', reply=[2], after=[0]),
                                dict(before=[1], action=[1, 0], kind='busy', reply=[], after=[1]),
                                dict(before=[1], action=[1, 1], kind='trap', reply=[], after=[1]),
                            ])
                        else:
                            self.assertEqual(rows, [dict(before=[v], **row)
                                                    for v, row in zip((0, 1, 1), steps, strict=True)])
                    if ic:
                        self.assertEqual(result['installed']['status'], 'matched')
                        self.assertIn(str(installed.resolve()), result['files'])
                        self.assertFalse((out / 'report.json').exists())
                    staged = {p.name for p in (out / 'model').glob('*.tla')}
                    self.assertEqual(result['stagedModules'], sorted(Path(p).stem for p in staged))
                    hashed = {Path(p).name for p in result['files']}
                    for names in (staged, hashed):
                        self.assertTrue({'Rechain.tla', 'Rule.tla', 'MyLibrary.tla'} <= names)
                        for name in ('ICCall.tla', 'ICRules.tla', 'ICClock.tla', 'ICRCLedger.tla'):
                            self.assertEqual(name in names, ic, name)
                    self.assertFalse({'Notices.tla', 'Market.tla', 'LedgerDesk.tla'} & staged)

    def test_installed_failures_keep_the_matched_native_graph_and_bound_inputs(self):
        graph = rg.model_graph(log())
        valid = dict(action=[1, 0], kind='commit', reply=[], after=[1])
        different = dict(action=[1, 0], kind='busy', reply=[7], after=[1])
        with tempfile.TemporaryDirectory() as temp, patch.object(rg, 'check_model', return_value=graph), \
                patch.object(rg, 'observe', return_value=(graph, False)):
            root = Path(temp)
            model, custom, jar, driver, observed = (root / f for f in (
                'Rule.tla', 'Extra.tla', 'tool.jar', 'driver.rs', 'installed-test.json'))
            for path in (model, custom, jar, driver):
                path.write_text(path.name)
            for case, trace, status in (
                ('mismatch', dict(initial=[0], steps=[valid, different]), 'refuted'),
                ('initial', dict(initial=[1], steps=[valid]), 'refuted'),
                ('malformed', dict(initial=[0], steps=[dict(valid, reply=[True])]), 'unresolved'),
                ('incomplete', dict(initial=[0], steps=[valid]), 'unresolved'),
            ):
                out = root / case
                observed.write_text(json.dumps(dict(status='PASS', assertionsPassed=True,
                                                     phase='observation', comparison='not-run', graph=trace)))
                argv = ['compare', '--output', str(out), '--jar', str(jar), '--model', str(model),
                        '--module', str(custom), '--standard', 'icrc', '--input', str(driver),
                        '--installed-report', str(observed), '--require-outcome', 'busy', '--', 'app-driver']
                with self.subTest(case=case), patch('sys.argv', argv):
                    with self.assertRaises(SystemExit) as caught:
                        rg.main()
                    self.assertEqual(caught.exception.code, 1)
                    self.assertFalse((out / 'report.json').exists())
                    result = json.loads((out / 'pending.json').read_text())
                    self.assertIs(result['final'], False)
                    self.assertEqual(result['status'], status)
                    self.assertNotIn('matchedEdges', result)
                    self.assertFalse(list(out.glob('*.ndjson')))
                    self.assertEqual(result['phase'], 'installed')
                    self.assertEqual(result['installed']['status'], status)
                    self.assertEqual(result['native']['status'], 'matched')
                    self.assertEqual(result['graphSha256'], graph.fingerprint())
                    self.assertEqual((result['states'], result['actions'], result['transitions']), (2, 2, 4))
                    self.assertEqual(result['outcomes'], dict.fromkeys(rg.KINDS, 1))
                    self.assertEqual(result['standards'], ['icrc'])
                    self.assertEqual(result['loadedModules'], ['ReducerGraph', 'Rule'])
                    self.assertEqual(result['requiredOutcomes'], ['busy'])
                    for path in (model, custom, jar, driver, observed):
                        self.assertEqual(result['files'][str(path.resolve())], rg.digest(path))
                    self.assertEqual('counterexample' in result, status == 'refuted')
                    if case == 'mismatch':
                        self.assertEqual(result['counterexample']['prefix'], [[1, 0]])
                        self.assertEqual(result['counterexample']['observed']['reply'], [7])

    def test_drift_overrides_a_counterexample_and_incomplete_search_is_unresolved(self):
        graph = rg.model_graph(log())
        fault = rg.parse([row.replace('<<2>>', '<<3>>') for row in ROWS])
        missing = rg.model_graph(log().replace('module Rule', 'module Other'))
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            model, jar = root / 'Rule.tla', root / 'tool.jar'
            jar.write_text('jar')
            for case, phase, status in (('drift', 'verification', 'unresolved'),
                                        ('missing', 'model', 'unresolved'),
                                        ('mismatch', 'native', 'refuted'),
                                        ('failed', 'native', 'unresolved')):
                model.write_text('model')
                out = root / case

                def native(*_):
                    if case == 'drift':
                        model.write_text('changed')
                    if case == 'failed':
                        raise ValueError('native test failed')
                    return fault, False

                argv = ['compare', '--output', str(out), '--jar', str(jar), '--model', str(model),
                        '--', 'app-driver']
                with self.subTest(case=case), patch('sys.argv', argv), \
                        patch.object(rg, 'check_model', return_value=missing if case == 'missing' else graph), \
                        patch.object(rg, 'observe', native):
                    with self.assertRaises(SystemExit):
                        rg.main()
                    result = json.loads((out / 'report.json').read_text())
                    self.assertIs(result['final'], True)
                    self.assertEqual((result['phase'], result['status']), (phase, status))
                    self.assertNotIn('matchedEdges', result)
                    self.assertFalse(list(out.glob('*.ndjson')))
                    self.assertEqual('counterexample' in result, status == 'refuted')
                    self.assertNotIn('installed', result)
                    if phase == 'native':
                        self.assertEqual(result['native']['status'], status)
                    else:
                        self.assertNotIn('native', result)

    def test_ic_source_drift_only_invalidates_ic_comparison(self):
        args = SimpleNamespace(example=True, jar=Path(__file__), standard=[], installed_report=None,
                               target='portable')
        original = rg.digest

        def digest(path):
            return 'changed' if run.called and path.name == 'ICClock.tla' else original(path)

        with tempfile.TemporaryDirectory() as temp, patch.object(rg, 'digest', digest), \
                patch.object(rg, 'run', return_value=(rg.model_graph(log()), None)) as run:
            rg.check(args, Path(temp))
            run.reset_mock()
            args.target = 'ic'
            out = Path(temp) / 'ic'
            out.mkdir()
            with self.assertRaisesRegex(ValueError, 'Input changed'):
                rg.check(args, out)
            self.assertFalse(list(out.iterdir()))

    def test_native_export_is_canonical_and_lossless(self):
        bounds = '<<-2147483648,2147483647>>'
        rows = [row.replace('<<2>>', bounds) for row in ROWS]
        with tempfile.TemporaryDirectory() as temp:
            out = Path(temp)
            graph = rg.parse(rows)
            first = rg.export_edges(out, graph, None)
            path = out / first['native']['file']
            self.assertEqual(json.loads(path.read_bytes().splitlines()[1])['reply'], [-2**31, 2**31 - 1])
            with self.assertRaises(FileExistsError):
                rg.export_edges(out, graph, None)
            path.unlink()
            self.assertEqual(first, rg.export_edges(out, rg.parse(reversed(rows)), None))

    def test_changed_target_invalidates_even_identical_file_hashes(self):
        args = SimpleNamespace(example=True, jar=Path(__file__), standard=[], installed_report=None,
                               target='portable')
        with patch.object(rg.app_kit, 'inputs', return_value=[]), \
                patch.object(rg, 'run', side_effect=lambda *_: setattr(args, 'target', 'ic')), \
                self.assertRaisesRegex(ValueError, 'Input changed'):
            rg.check(args, None)

    def test_exact_correspondence_ignores_enumeration_order(self):
        actual = rg.native_graph(observed(ROWS[::-1]), 'challenge')
        rg.compare(rg.model_graph(log()), *actual)
        self.assertEqual(rg.model_graph(log()).fingerprint(), actual[0].fingerprint())
        self.assertEqual(rg.vector('<<-7, 0, 3>>'), (-7, 0, 3))

    def test_wrong_outcome_refusal_reply_and_write(self):
        model = rg.model_graph(log())
        for wrong in ('busy|<<2>>|<<0>>', 'refusal|<<1>>|<<0>>', 'refusal|<<2>>|<<1>>'):
            native = observed().replace('refusal|<<2>>|<<0>>', wrong)
            with self.subTest(wrong=wrong), self.assertRaisesRegex(rg.Mismatch, 'for action'):
                rg.compare(model, *rg.native_graph(native, 'challenge'))

    def test_exchange_labels_with_identical_census(self):
        raw = observed().replace('<<1,0>>', 'tmp').replace('<<1,1>>', '<<1,0>>').replace('tmp', '<<1,1>>')
        self.assertNotEqual(rg.model_graph(log()).fingerprint(), rg.native_graph(raw, 'challenge')[0].fingerprint())
        with self.assertRaisesRegex(rg.Mismatch, 'action'):
            rg.compare(rg.model_graph(log()), *rg.native_graph(raw, 'challenge'))

    def test_prefix_reaches_changed_observation_even_on_overflow(self):
        changed = observed().replace('busy|<<>>|<<1>>', 'commit|<<>>|<<2>>').replace('end|', 'overflow|')
        with self.assertRaisesRegex(rg.Mismatch, r'After \(\(1, 0\),\), at \(1,\)') as caught:
            rg.compare(rg.model_graph(log()), *rg.native_graph(changed, 'challenge'))
        self.assertEqual(caught.exception.details['prefix'], ((1, 0),))
        self.assertEqual(caught.exception.details['observed']['after'], (2,))
        with self.assertRaisesRegex(ValueError, 'exceeded'):
            rg.compare(rg.model_graph(log()), rg.parse(ROWS), overflow=True)

    def test_native_test_failure_keeps_partial_diagnostic_unresolved(self):
        def fail(_command, _log, *, env):
            data = observed().replace('challenge', env['CDK_RSX_GRAPH_NONCE'])
            Path(env['CDK_RSX_GRAPH_OUT']).write_text(data.split('RG|end|')[0].replace('<<2>>', '<<3>>'))
            raise ValueError('native test failed')

        with tempfile.TemporaryDirectory() as temp, patch.object(rg, 'execute', fail), \
                self.assertRaisesRegex(ValueError, 'Partial native graph') as caught:
            rg.observe([], Path(temp), 'native', rg.model_graph(log()), {})
        self.assertNotIsInstance(caught.exception, rg.Mismatch)

    def test_reject_stale_truncated_or_ambiguous_evidence(self):
        for raw in (observed().replace('challenge', 'old'), observed().split('RG|end')[0],
                    observed(ROWS[:-1]), observed(ROWS + [ROWS[1]]), observed(ROWS + [ROWS[3]]),
                    observed().replace('<<1,1>>', '<<1,2>>'), observed().replace('trap', 'other'),
                    observed().replace('<<2>>', '<<2147483648>>'), observed().replace('<<2>>', '<<0,>>')):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                rg.compare(rg.model_graph(log()), *rg.native_graph(raw, 'challenge'))

    def test_model_must_be_total_reachable_and_nonvacuous(self):
        extra = ['RG|step|<<2>>|<<1,0>>|commit|<<>>|<<2>>']
        stutter = [ROWS[0], ROWS[1], ROWS[2], ROWS[4], ROWS[4].replace('1,1', '1,0')]
        vacuous = log(stutter).replace('5 states', '3 states').replace('2 distinct', '1 distinct')
        self.assertEqual(len(rg.model_graph(vacuous, ['refusal'], min_states=1).edges), 2)
        with self.assertRaisesRegex(ValueError, 'Unreachable required outcomes'):
            rg.model_graph(vacuous, ['commit'], min_states=1)
        with self.assertRaisesRegex(ValueError, 'expected at least 3'):
            rg.model_graph(log(), min_states=3)
        with self.assertRaisesRegex(ValueError, 'must be positive'):
            rg.model_graph(log(), min_states=0)
        total = log().replace('refusal', 'commit').replace('busy', 'commit').replace('trap', 'commit')
        self.assertEqual(len(rg.model_graph(total).edges), 4)
        with self.assertRaisesRegex(ValueError, 'Unreachable required outcomes'):
            rg.model_graph(total, ['refusal'])
        self.assertEqual(len(rg.model_graph(log(), rg.KINDS).edges), 4)
        for raw in (vacuous, log(ROWS + extra), log(ROWS[:-1]),
                    log().replace('2 distinct', '3 distinct'), log().replace('0 states left', '1 states left'),
                    log().replace('5 states generated', '6 states generated'),
                    log().replace('<<2>>|<<0>>', '<<2>>|<<1>>'), 'Error: aborted\n' + log()):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                rg.model_graph(raw)

    def test_staged_names_cannot_shadow_the_sdk_or_tlc(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)
            kit = {'Rechain.tla': b'', 'ICRules.tla': b''}
            with patch.object(rg, 'execute', side_effect=AssertionError('unexpected command')), \
                    patch.object(rg.app_kit, 'audit_source', return_value=(kit, 'pinned')), \
                    patch.object(rg.app_kit, 'libraries', return_value=set(kit)), \
                    patch.object(rg, 'digest', return_value='pinned'):
                for name in ('ReducerGraph', 'Rechain', 'ICRules', 'Sequences', 'TLC', 'Bad-Name'):
                    output = path / name
                    output.mkdir()
                    module = path / (name + '.tla')
                    module.write_text('skip')
                    with self.subTest(name=name), self.assertRaisesRegex(ValueError, 'Invalid or duplicate'):
                        rg.check_model(module, [], path, output)
