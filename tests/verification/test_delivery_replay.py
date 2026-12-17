"""Admission, trace reduction and host correspondence without running TLC or PocketIC."""
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import checks
import delivery_replay as runner


def chat_state(attempts=1):
    blocked = attempts == 1
    return [1, False, 'blocked' if blocked else 'calling', attempts, not blocked, blocked,
            1, 1, 1, int(not blocked), 0, 0, 0, 0, int(not blocked), 0, 1, 1, 0, 1, 0, 1, 0]


class DeliveryReplay(unittest.TestCase):
    def test_preflight_uses_the_host_library_selection_and_checks_hash_first(self):
        with tempfile.TemporaryDirectory() as d:
            binary, pin = Path(d) / 'server', Path(d) / 'pin'
            binary.write_bytes(b'local stub')
            pin.write_text(json.dumps({'pocketIcSha256': runner.digest(binary.read_bytes())}))
            with patch.object(runner, 'PINS', pin), patch.object(runner.subprocess, 'run') as invoke, \
                    patch.dict(os.environ, {'LD_LIBRARY_PATH': 'host'}, clear=True):
                runner.preflight(binary)
                self.assertNotIn('LD_LIBRARY_PATH', invoke.call_args.kwargs['env'])
                os.environ['POCKET_IC_LIBRARY_PATH'] = 'server'
                runner.preflight(binary)
                self.assertEqual(invoke.call_args.kwargs['env']['LD_LIBRARY_PATH'], 'server')
                binary.write_bytes(b'another build')
                with self.assertRaisesRegex(ValueError, 'PocketIC binary'):
                    runner.preflight(binary)
                self.assertEqual(invoke.call_count, 2)

    def test_registered_source_and_changed_projection(self):
        checks.audit('delivery-replay')
        self.assertIn('verification/proofs/delivery-replay/Replay.tla', runner.audit_source())
        with tempfile.TemporaryDirectory() as d:
            manifest = Path(d) / 'changed.toml'
            manifest.write_text(runner.MANIFEST.read_text().replace('Replay.tla', 'Other.tla'))
            with patch.object(runner, 'MANIFEST', manifest):
                with self.assertRaisesRegex(ValueError, 'review replay'):
                    runner.audit_source()

    def test_fresh_output_and_pinned_jar(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'other.jar'
            path.write_bytes(b'wrong')
            with self.assertRaisesRegex(ValueError, 'digest mismatch'):
                runner.run({}, path, Path(d) / 'untouched')
            self.assertFalse((Path(d) / 'untouched').exists())

    def test_trace_admits_only_complete_ordered_states(self):
        text = ('State 1: <Initial predicate>\n/\\ pc = 0\n/\\ view = <<>>\n'
                'State 2: <Next line 8>\n/\\ pc = 2\n/\\ view = << 1,\n TRUE, "ok" >>\n')
        self.assertEqual(runner.trace(text, ['one', 'two']), [('two', [1, True, 'ok'])])
        for bad in [text.replace('pc = 0', 'pc = 2'), text.replace('pc = 2', 'pc = 1'),
                    text.replace('State 2:', 'State 4:'), text.replace('view', 'wrong'),
                    text + '/\\ pc = 2\n']:
            with self.assertRaises(ValueError):
                runner.trace(bad, ['one', 'two'])

    def test_reduction_preserves_fault_and_installed_prefix(self):
        full = [(s, chat_state(2 if s == 'retryDenied' else 1)) for s in runner.CONTROL]
        reduced = full[:3] + full[-1:]
        actual = full[:3] + [('retryDenied', chat_state())]
        traces = {'BlindRetry': full, 'Reduce': reduced}
        result = runner.reduction(traces, actual)
        self.assertEqual(len(result['reduced']), 4)
        self.assertEqual(result['installedError'], 'UnsafeRetry')
        for bad in (full, reduced[1:], actual,
                    [(reduced[0][0], chat_state(2))] + reduced[1:]):
            with self.assertRaises(ValueError):
                runner.reduction({**traces, 'Reduce': bad}, actual)

    def test_exact_wire_image_and_retired_task(self):
        reports = {'chat': {'operation': {'requestHex': '00af'}},
                   'callback': {'snapshots': {'exchangeCleanup': {'packet': {'0': 0, '1': 255}}}}}
        for step in runner.ACK:
            expected = {}
            runner.bind_inputs(step, expected, reports)
            self.assertEqual(expected, {'kind': 'reactorAck', 'packetHex': '00ff'})
        for step, pending in [('malformed', 1), ('reconciled', 0)]:
            expected = {'pending': pending}
            runner.bind_inputs(step, expected, reports)
            self.assertEqual(expected['requestHex'], '00af' if pending else None)
        with self.assertRaises(ValueError):
            runner.raw_bytes({'0': 1, '2': 2})

    def test_handler_keys_belong_to_their_own_execution_without_a_saved_request(self):
        callback = {'source': 'sender', 'peer': 'echo'}
        reports = {'chat': {'operation': {}}, 'callback': callback}
        for scenario, step, execution, value, pending in [
                ('handler', 'handlerBlocked', '2', '3', 1),
                ('early', 'earlySucceeded', '3', '4', 0),
                ('missing', 'missingBlocked', '4', '5', 1)]:
            row = {'pending': pending}
            runner.bind_inputs(step, row, reports)
            self.assertEqual(row, dict(pending=pending, kind='handlerTakt', input=value,
                                       execution=execution, requestHex='',
                                       key=['1', execution, '0', '0', '1'] if pending else []))
            identity = runner.probe_identity(callback, scenario)
            self.assertEqual(identity.get('key', []), row['key'])
            self.assertEqual(identity['rustBinding'], 'Flow::handler')
            self.assertEqual(identity['method'], 'native_echo')
            self.assertNotIn('route', identity)

    def test_mutant_must_match_the_prefix_and_only_the_expected_fault(self):
        fixture = [
            ('handlerCalling', [1, 1, 1, 0, 1, 2, 0, 1, 'Running', 'Calling', 1, False, 0]),
            ('handlerBlocked', [1, 0, 0, 0, 0, 0, 0, 1, 'Running', 'Blocked(Unknown)', 1, True, 1]),
            ('handlerReconciled', [0, 0, 0, 0, 0, 0, 0, 1, 'Succeeded(103)', '', 0, False, 1]),
            ('earlySucceeded', [0, 0, 1, 0, 1, 2, 0, 1, 'Succeeded(104)', '', 0, False, 1]),
        ]
        bad = [0, 0, 0, 0, 0, 0, 0, 1, 'Succeeded(104)', '', 0, False, 1]
        mutant = fixture[:-1] + [('earlySucceeded', bad)]
        result = runner.handler_fault('ReleaseOnSink', mutant, fixture)
        self.assertEqual(result['changed'], {'physical': 0, 'permits': 0, 'callbackUnits': 0})
        for wrong in (fixture, mutant[1:], mutant[:-1] + [('earlyCleanup', bad)],
                      mutant[:-1] + [('earlySucceeded', bad[:-1] + [2])]):
            with self.assertRaises(ValueError):
                runner.handler_fault('ReleaseOnSink', wrong, fixture)

    def test_every_observable_is_checked_at_its_own_step(self):
        examples = [
            ('malformed', chat_state(), 'requestHex', 'ff'),
            ('ackReplay', [0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 1, 1], 'effects', 2),
            ('nativeBlocked', [1, 0, 0, 0, 0, 0, 0, 1, 'Running', 'Blocked(Unknown)', 1, True, 0],
             'physical', 1),
            ('handlerBlocked', [1, 0, 0, 0, 0, 0, 0, 1, 'Running', 'Blocked(Unknown)', 1, True, 1],
             'sentinel', 48879),
            ('earlySucceeded', [0, 0, 1, 0, 1, 2, 0, 1, 'Succeeded(104)', '', 0, False, 1],
             'physical', 0),
            ('earlyKeepDenied', [0, 0, 1, 0, 1, 2, 0, 1, 'Succeeded(104)', '', 0, False, 1],
             'logical', 1),
            ('earlyCleanup', [0, 0, 0, 0, 0, 0, 0, 1, 'Succeeded(104)', '', 0, False, 2],
             'status', 'Running'),
            ('missingBlocked', [1, 0, 0, 0, 0, 0, 0, 1, 'Running', 'Blocked(Unknown)', 1, True, 2],
             'handlerCleanups', 3),
            ('nativeRecovered', [0, 0, 0, 0, 0, 0, 0, 2, 'Succeeded(102)', '', 0, False, 2],
             'effects', 1),
            ('serialTrap', [0, 0, 0, 1, 0], 'counts', [0, 0, 0, 1, 1]),
        ]
        for step, vector, field, bad in examples:
            with self.subTest(step=step):
                reports = {'chat': {'operation': {'requestHex': '00af'}},
                           'callback': {'snapshots': {'exchangeCleanup': {'packet': {'0': 0}}}},
                           'timer': {'observations': [{'source': 'a', 'peer': 'b'}] * 8}}
                row = runner.visible(step, vector)
                runner.bind_inputs(step, row, reports)
                row['step'] = step
                runner.check_step(reports, step, vector, row)
                row[field] = bad
                with self.assertRaisesRegex(ValueError, f'{step}.{field}'):
                    runner.check_step(reports, step, vector, row)

    def test_duplicate_keys_and_boolean_disguised_as_count_are_refused(self):
        with self.assertRaisesRegex(ValueError, 'duplicate JSON key'):
            json.loads('{"pending":1,"pending":0}', object_pairs_hook=runner.unique)
        with self.assertRaises(ValueError):
            runner.same([False], [0], 'count')


if __name__ == '__main__':
    unittest.main()
