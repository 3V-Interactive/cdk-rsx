"""Finite graph admission controls. No verifier or compiler is launched here."""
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
    return ('\n'.join('"' + row.replace(',', ', ') + '"' for row in rows) +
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
            args = SimpleNamespace(example=False, jar=path / 'tool.jar', model=path / 'MyRule.tla',
                                   module=[path / 'MyDesign.tla'], input=[path / 'owner.rs', path / 'Cargo.lock'])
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
                    patch.object(rg, 'digest', return_value='pinned'):
                for name in ('ReducerGraph', 'Rechain', 'ICRules', 'Sequences', 'TLC', 'Bad-Name'):
                    output = path / name
                    output.mkdir()
                    module = path / (name + '.tla')
                    module.write_text('skip')
                    with self.subTest(name=name), self.assertRaisesRegex(ValueError, 'Invalid or duplicate'):
                        rg.check_model(module, [], path, output)
