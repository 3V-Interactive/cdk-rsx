"""Offline controls for IC rule coverage and TLC trace correspondence."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import checks
import ic_protocol as model


def refusal_log(body):
    """Two hand-authored states in the pinned TLC syntax."""
    line = body.decode().splitlines().index('Entry(mode) ==') + 2
    initial = dict(path='"none"', phase='"entry"', image='<<0, 0, FALSE>>', intervened='FALSE',
                   response='"none"', peer='"idle"', effects=0, late='FALSE', callbacks=0, alarm='FALSE',
                   funded='"empty"', started=0, completed=0)
    final = dict(initial, path='"Refused"', phase='"finished"', image='<<1, 0, FALSE>>')

    def assignments(values):
        return ''.join(f'/\\ {key} = {value}\n' for key, value in values.items())

    return ('Error: Invariant NeverRefused is violated.\n'
            'Error: The behavior up to this point is:\n'
            f'State 1: <Initial predicate>\n{assignments(initial)}\n'
            f'State 2: <Entry line {line}, col 5 to line {line + 1}, col 1 of module CallTurns>\n'
            f'{assignments(final)}\n'
            '5 states generated, 5 distinct states found, 3 states left on queue.\n')


class ProtocolChecks(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.files, cls.manifest = model.audit_source()

    def test_registered_audit_and_model_inputs_match(self):
        checks.audit('ic-protocol')
        tasks = {t['id']: t for t in checks.descriptors()}
        item = tasks['tla:ic-protocol']
        self.assertEqual(item['suite'], 'tla')
        self.assertEqual(item['inputs'], tasks['proof-audit:ic-protocol']['inputs'])
        self.assertIn('verification/proofs/ic-protocol/ICRules.tla', item['inputs'])
        for module in ('NativeCallbacks', 'PriorityAcks'):
            for suffix in ('cfg', 'tla'):
                self.assertIn(f'verification/proofs/ic-protocol/{module}.{suffix}', item['inputs'])
        self.assertIn('verification/tools/ic_protocol.toml', item['inputs'])
        self.assertIn('{run}', item['commands'][0][-1])

    def test_case_inventory_and_negative_controls(self):
        cases = {n: (m, cfg, err) for n, m, cfg, err in model.cases(self.files)}
        self.assertEqual(len(cases), 88)
        self.assertEqual({n for n, (_, _, err) in cases.items() if not err},
                         {'CallTurnsSafety', 'DeliveryClusterSafety', 'ContentionSafety',
                          'NativeCallbacksSafety', 'PriorityAcksSafety', 'AvailableProgress'})
        for prop, expected in (('AvailableProgress', None), ('SkippedDrain', 'SkippedDrain')):
            module, config, violation = cases[prop]
            self.assertEqual((module, violation), ('NativeCallbacks', expected))
            self.assertEqual(config, cases['NativeCallbacksSafety'][1].replace(
                'SPECIFICATION Spec', 'SPECIFICATION FairSpec') + f'PROPERTY {prop}\n')
        for module, controls in model.MUTANTS.items():
            for bug, prop in controls.items():
                m, config, expected = cases[bug]
                self.assertEqual((m, expected), (module, prop))
                base = 'ContentionSafety' if bug == 'Overbook' else module + 'Safety'
                self.assertEqual(config.replace(f'"{bug}"', '"None"'), cases[base][1])
        for name in ('NeverFullCycle', 'NeverContended', 'NeverLateAfterRestore',
                     'NeverRefusedUncertain', 'NeverEffectAfterCallback', 'NeverDoubleTrap',
                     'NeverPeerCallbackTrap', 'NeverExpiredContext', 'NeverSkippedCallback',
                     'NeverStuck', 'NeverOldWins', 'NeverLosingEffect', 'NeverDiscardedInner',
                     'NeverInnerWins', 'NeverDelayedWake', 'NeverMixedDrain',
                     'NeverShorterRetry', 'NeverPartialTrap'):
            self.assertEqual(cases[name][-1], name)
            self.assertTrue(cases[name][1].endswith(name + '\n'))
        rules = self.manifest['rules']
        self.assertEqual(len(rules), 25)
        self.assertEqual({r['file'] for r in rules.values() if 'source' not in r},
                         set(self.manifest['spec']['sha256']))
        self.assertEqual({name for name, rule in rules.items() if rule.get('source') == 'replica'},
                         {'pendingPeer', 'skippedCallback'})

    def test_changed_sources_and_unreviewed_rule_mapping_fail(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for name, body in self.files.items():
                (root / name).write_bytes(body)
            path = root / 'DeliveryCluster.cfg'
            path.write_text(path.read_text().replace('SafeUpgrade', ''))
            with patch.object(model, 'PROOFS', root), self.assertRaisesRegex(ValueError, 'hashes'):
                model.audit_source()
            manifest = root / 'other.toml'
            manifest.write_text(model.MANIFEST.read_text().replace('NeverDroppedCall', 'NeverReady'))
            with patch.object(model, 'MANIFEST', manifest), self.assertRaisesRegex(ValueError, 'pin'):
                model.audit_source()

    def test_spec_bytes_are_optional_and_exact(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            spec = {'sha256': {name: model.digest(name.encode())
                               for name in self.manifest['spec']['sha256']}}
            for name in spec['sha256']:
                (root / name).write_text(name)
            model.verify_spec(spec, root)
            (root / 'abstract-behavior.md').write_text('abstract-behavior.md\n')
            with self.assertRaisesRegex(ValueError, 'abstract-behavior'):
                model.verify_spec(spec, root)
            with patch.object(model, 'ROOT', root):
                self.assertEqual(model.audit_source(), (self.files, self.manifest))

    def test_wrong_jar_or_existing_evidence_is_never_run(self):
        with tempfile.TemporaryDirectory() as d, patch.object(model.subprocess, 'run') as java:
            jar, output = Path(__file__), Path(d) / 'new'
            with self.assertRaisesRegex(ValueError, 'digest mismatch'):
                model.run(jar, output)
            self.assertFalse(output.exists())
            output.mkdir()
            pins = dict(self.manifest, jar_sha256=model.digest(jar.read_bytes()))
            with patch.object(model, 'audit_source', return_value=(self.files, pins)):
                with self.assertRaises(FileExistsError):
                    model.run(jar, output)
            java.assert_not_called()

    def test_replica_inputs_verified_separately_before_tlc(self):
        with tempfile.TemporaryDirectory() as d, patch.object(model.subprocess, 'run') as java:
            root = Path(d)
            wrong = root / next(iter(self.manifest['replica']['sha256']))
            wrong.parent.mkdir(parents=True)
            wrong.write_text('unreviewed')
            jar = Path(__file__)
            pins = dict(self.manifest, jar_sha256=model.digest(jar.read_bytes()))
            with patch.object(model, 'audit_source', return_value=(self.files, pins)):
                with self.assertRaisesRegex(ValueError, 'replica bytes differ'):
                    model.run(jar, root / 'out', replica_source=root)
            java.assert_not_called()
            self.assertFalse((root / 'out').exists())

    def test_parked_peer_and_unexecuted_callback_traces(self):
        state = dict(path='Dispatch', phase='skipped', response='unknown', peer='waiting')
        actor, keys, result, _ = model.context('CallTurns', 'SkipCallback', {}, state)
        self.assertEqual((actor, keys, result), ('IC', [1], 'skipped'))
        for action, peer in (('PeerSuspend', 'waiting'), ('PeerCallbackTrap', 'afterUnknown')):
            actor, keys, result, _ = model.context('CallTurns', action, {}, dict(state, peer=peer))
            self.assertEqual((actor, keys, result), ('peer-A', [1], peer))

    def test_source_mapped_trace_and_missing_or_wrong_steps(self):
        text = refusal_log(self.files['CallTurns.tla'])
        row = model.tlc.validate('NeverRefused', 'NeverRefused', 12, text)

        def parse(log):
            return model.check_trace(row, 'CallTurns', log, self.files, self.manifest)

        initial, entry = parse(text)
        self.assertEqual(initial['action'], 'Init')
        self.assertEqual(entry['observations']['image'], [1, 0, False])
        self.assertEqual(entry['changed'], ['image', 'path', 'phase'])
        self.assertEqual(entry['source']['sha256'], self.manifest['files']['CallTurns.tla'])
        self.assertEqual(entry['operationKey'], [1])
        self.assertIsNone(entry['pocketIC'])
        for bad in (text.replace('State 2:', 'State 3:'), text.replace('CallTurns', 'ICRules'),
                    text.replace('Entry line', 'Handle line'), text.replace('callbacks', 'missing'),
                    text.replace('/\\ late = FALSE\n', ''), text.replace('FALSE', 'bad value')):
            with self.subTest(malformed=bad[-120:]), self.assertRaises(ValueError):
                parse(bad)
        with self.assertRaisesRegex(ValueError, 'missed required action'):
            model.check_trace(dict(row, case='NeverCleanup'), 'CallTurns', text, self.files, self.manifest)

    def test_batch_keys_and_replay_limits(self):
        state = model.decode_state('/\\ packet = <<<<65, 1>>,\n <<65, 2>>, <<>>>>\n'
                                   '/\\ flight = <<2, 0>>\n', {'packet', 'flight'})
        receiver = dict(state, received=[True, False])
        before = dict(state, received=[False, False])
        actor, keys, _, fixture = model.context('DeliveryCluster', 'Accept', before, receiver)
        self.assertEqual((actor, keys, fixture), ('peer-A', [1, 2], None))
        trapped = dict(flight=[0, 0], retry=[['trap', 0], []], effects=[1, 0, 0], units=0)
        actor, keys, kind, fixture = model.context('DeliveryCluster', 'Finish', receiver, trapped)
        self.assertEqual((actor, keys, kind, fixture), ('sender', [1, 2], 'trap', None))
        receiver.update(packet=[[65, 1], [], []], flight=[1, 0])
        actor, keys, kind, fixture = model.context('DeliveryCluster', 'Finish', receiver, trapped)
        self.assertTrue(fixture.endswith('callback-safety.mjs#observations.ackCleanup'))
        self.assertEqual(json.loads(json.dumps(keys)), [1])

    def test_timer_projects_only_named_observations(self):
        state = dict(path='timer', phase='armed', response='none', started=1)
        for action, old, name in [('TopUp', 'armed', None), ('TopUp', 'backoff', 'funded'),
                                  ('DeclineSelfCall', 'hook', 'declined'),
                                  ('TimerCallback', 'timerPending', 'serialTrap')]:
            _, _, _, fixture = model.context('CallTurns', action, {'phase': old}, state)
            self.assertEqual(fixture,
                'tests/pocketic/lifecycle/timer-recovery.mjs#observations.' + name if name else None)

    def test_traces_distinguish_competitors_and_lane_local_sequences(self):
        state = dict(phase='done', other='queued', gate=[False, 2], net=['skipped', 'new'])
        self.assertEqual(model.context('NativeCallbacks', 'Compete', {}, state),
                         ('sender', [2], 'queued', None))
        self.assertEqual(model.context('NativeCallbacks', 'ProbeKeep', {}, state),
                         ('sender', [1], 'denied', None))
        self.assertEqual(model.context('NativeCallbacks', 'SkipResponse',
                                       dict(net=['reply', 'new']), state),
                         ('IC', [1], 'skipped', None))
        before = dict(ack=[2, 1], packet=[[[1, 3]], [[2, 2], [2, 3]]])
        self.assertEqual(model.context('PriorityAcks', 'Receive', before, dict(receipt=[3, 3])),
                         ('peer-A', [3, 5, 6], [3, 3], None))

    def test_skipped_drain_requires_a_stuck_trace_even_under_fair_competition(self):
        actions = ['Launch', 'Deadline', 'PeerCommit', 'SkipResponse', 'Reconcile',
                   'Consume', 'ProbeKeep', 'Compete']
        row = dict(case='SkippedDrain', expectedViolation='SkippedDrain', actions=actions)
        final = dict(net=['skipped', 'new'], phase='done', effects=1, published=77,
                     logical=0, units=2, gate=[False, 2], other='queued')

        def check(log='State 10: Stuttering', **updates):
            trace = [dict(action=name) for name in ['Init', *actions]]
            trace[-1]['observations'] = dict(final, **updates)
            with patch.object(model, 'decode_trace', return_value=trace):
                return model.check_trace(row, 'NativeCallbacks', log, self.files, self.manifest)

        self.assertEqual(check()[-1]['observations'], final)
        for changes in (dict(log='State 9: Stuttering'), dict(net=['reply', 'new']),
                        dict(other='started'), dict(gate=[True, 2]), dict(units=0)):
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                check(**changes)
