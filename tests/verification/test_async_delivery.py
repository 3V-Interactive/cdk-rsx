"""Admission and report checks for the finite two-canister TLC model."""
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import async_delivery as model
import checks
import tlc_result


class DeliveryChecks(unittest.TestCase):
    def test_tlc_uses_only_the_pinned_jar_and_no_java_overrides(self):
        with tempfile.TemporaryDirectory() as work:
            output = Path(work)
            jar = output / 'cached.jar'
            jar.write_bytes(b'pinned')
            (output / 'CommunityModules.jar').write_bytes(b'neighbor')
            stage = output / 'stage'
            stage.mkdir()
            (stage / 'CommunityModules.jar').write_bytes(b'model-neighbor')
            with self.assertRaisesRegex(ValueError, 'digest mismatch'):
                tlc_result.stage_jar(stage, jar, 'wrong')
            tlc_result.stage_jar(stage, jar, model.digest(b'pinned'))
            jar.write_bytes(b'changed')
            with patch.dict(os.environ, JAVA_TOOL_OPTIONS='-Xmx9g', CLASSPATH='neighbor'), \
                    patch.object(tlc_result.subprocess, 'run') as launch:
                _, log = tlc_result.search(stage, output, 'Safety', 'Model.tla', 'settings', timeout=60)
                with self.assertRaises(FileExistsError):
                    tlc_result.search(stage, output, 'Safety', 'Model.tla')
            launch.assert_called_once()
            args, options = launch.call_args
            command, = args
            self.assertEqual(options['cwd'], stage)
            self.assertEqual(options['env'], {'PATH': os.environ['PATH']})
            self.assertEqual(options['timeout'], 60)
            copy = stage / command[command.index('-cp') + 1]
            self.assertEqual(copy.read_bytes(), b'pinned')
            self.assertEqual(list(copy.parent.iterdir()), [copy])
            self.assertEqual(command[-3:], ['-config', 'Safety.cfg', 'Model.tla'])
            self.assertEqual(log, output / 'Safety.txt')
            self.assertEqual((output / 'Safety.cfg').read_text(), 'settings')
            self.assertEqual((stage / 'Safety.cfg').read_text(), 'settings')

    def test_registered_source_and_offline_tasks(self):
        checks.audit('async-delivery')
        tasks = {t['id']: t for t in checks.descriptors()}
        self.assertEqual(tasks['tla:async-delivery']['inputs'],
                         tasks['proof-audit:async-delivery']['inputs'])
        for name in ('tla:reactor', 'tla:async-delivery'):
            task = tasks[name]
            self.assertEqual(task['suite'], 'tla')
            command, = task['commands']
            self.assertEqual(task['paths'], [command[command.index('--jar') + 1]])
            self.assertIn('{run}', command[-1])

    def test_inventory_and_mutants(self):
        files, _ = model.audit_source()
        cases = {name: (module, cfg, failure) for name, module, cfg, failure in model.cases(files)}
        self.assertEqual(len(cases), 21)
        self.assertEqual(cases['NeverRetryRace'][2], 'NeverRetryRace')
        self.assertEqual(cases['Overtake'][2], 'RequestOrder')
        self.assertIn('RequestOrder', cases['Safety'][1].split())
        self.assertEqual({name for name, (_, _, fail) in cases.items() if not fail},
                         {'Safety', 'Order', 'Progress'})
        self.assertEqual(cases['ShipOnAck'][1].replace('ShipOnAck = TRUE', 'ShipOnAck = FALSE'),
                         cases['Order'][1])
        self.assertEqual(cases['NoAckFairness'][1].replace('Scheduled', 'FairSpec'),
                         cases['Progress'][1])
        for bug, expected in model.MUTANTS.items():
            _, cfg, failure = cases[bug]
            self.assertEqual(failure, expected)
            self.assertEqual(cfg.replace(f'"{bug}"', '"None"'), cases['Safety'][1])

    def test_changed_source_and_missing_control_refused(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for path in model.inputs():
                if path.parent == model.PROOFS:
                    (root / path.name).write_bytes(path.read_bytes())
            with patch.object(model, 'PROOFS', root):
                model.audit_source()
                config = root / 'AsyncDelivery.cfg'
                config.write_text(config.read_text().replace('NoBlindRetry', ''))
                with self.assertRaisesRegex(ValueError, 'hashes'):
                    model.audit_source()

    def test_unpinned_tool_refused_before_execution(self):
        with tempfile.TemporaryDirectory() as d, patch.object(model.subprocess, 'run') as run:
            with self.assertRaisesRegex(ValueError, 'digest mismatch'):
                model.run(Path(__file__), Path(d) / 'new')
            run.assert_not_called()

    def test_an_incomplete_search_is_not_a_pass(self):
        ok = ('Model checking completed. No error has been found.\n'
              '7 states generated, 6 distinct states found, 0 states left on queue.\n')
        model.validate('Safety', None, 0, ok)
        warning = ('Warning: The EXCEPT was applied to non-existing fields of the value at\n'
                   'line 4, col 15 to line 4, col 15 of module Example\n')
        with self.assertRaisesRegex(ValueError, 'line 4, col 15'):
            model.validate('Safety', None, 0, warning + ok)
        for name, code, output in [('Progress', 0, ok), ('Safety', 1, ok),
                                   ('Safety', 0, ok.replace('0 states left', '1 states left')),
                                   ('Safety', 0, ok + 'Error: Deadlock reached.\n')]:
            with self.subTest(name=name, code=code), self.assertRaises(ValueError):
                model.validate(name, None, code, output)

    def test_counterexample_requires_named_violation_and_trace(self):
        fail = ('Error: Invariant NoBlindRetry is violated.\n'
                'Error: The behavior up to this point is:\n'
                'State 1: <Initial predicate>\nState 2: <ManualRetry line 44>\n'
                '7 states generated, 6 distinct states found, 1 states left on queue.\n')
        row = model.validate('BlindRetry', 'NoBlindRetry', 12, fail)
        self.assertEqual(row['actions'], ['ManualRetry'])
        for code, text in [(0, fail), (12, fail.replace('NoBlindRetry', 'AtMostOnce')),
                           (12, fail.replace('State 2:', '')), (12, fail + 'Error: extra\n')]:
            with self.assertRaises(ValueError):
                model.validate('BlindRetry', 'NoBlindRetry', code, text)

    def test_removing_ack_fairness_must_produce_an_infinite_behavior(self):
        prefix = ('Error: Temporal properties were violated.\n'
                  'Error: The following behavior constitutes a counter-example:\n'
                  'State 1: <Initial predicate>\nState 2: <Receive line 32>\n')
        counts = '6 states generated, 4 distinct states found, 0 states left on queue.\n'
        for loop in ['State 3: Stuttering\n', 'Back to state 2: <Receive line 32>\n']:
            model.validate('NoAckFairness', 'EventuallyClassified', 13, prefix + loop + counts)
        with self.assertRaises(ValueError):
            model.validate('NoAckFairness', 'EventuallyClassified', 13, prefix + counts)


if __name__ == '__main__':
    unittest.main()
