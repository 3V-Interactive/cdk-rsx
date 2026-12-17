"""Guard the path from Takt retry decisions to saved rows and ready publication."""
from copy import deepcopy
import unittest
from unittest.mock import patch

import takt_persistence as t


class TaktPersistence(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.manifest = t.audit_source()
        cls.source = t.stage('resume')['main.rs'].decode()

    def test_exact_engine_commit_table_and_queue(self):
        self.assertEqual(self.source, t.stage('batch')['main.rs'].decode())
        self.assertNotIn('// SDK_', self.source)
        self.assertIn('use std::mem::swap;', self.source)
        for path, signatures in (
            (t.ENGINE, ('fn execution(&self, id:', 'fn node_entry(', 'fn key(namespace:', 'fn work(e:',
                        'fn replay_allowed(', 'fn locate_visit(', 'fn retry_candidate(', 'fn save_node(',
                        'fn changed(&self)', 'fn queue(e:', 'fn flush(&self,', 'fn resume_node(',
                        'pub fn resume(', 'pub fn retry_execution(')),
            (t.COMMIT, ('pub(super) fn node<',)),
            (t.MEMORY, ('pub(crate) struct Node<', 'pub(crate) struct Task<', 'pub(crate) struct SavedRequest {',
                        'pub(crate) struct Work {', 'pub(crate) struct NodeTable<')),
            (t.TABLE, ('pub(crate) fn get(', 'pub(crate) fn get_mut(', 'pub(crate) fn range(',
                       'pub(crate) fn values(')),
            (t.READY, ('pub(crate) enum ReadyQueue<T>', 'impl<T> ReadyQueue<T>')),
        ):
            for signature in signatures:
                with self.subTest(signature=signature):
                    self.assertEqual(self.source.count(t.complete_item(path.read_text(), signature)), 1)

    def test_source_pins_cover_all_inputs(self):
        self.assertTrue(set(t.source_kani.INPUTS) <= set(t.inputs()))
        original = t.kani.sha
        for path in (*t.PRODUCTS, *t.PROOFS.glob('*.rs')):
            self.assertIn(path, t.inputs())
            with self.subTest(path=path), patch.object(
                    t.kani, 'sha', side_effect=lambda p: '0' * 64 if p == path else original(p)):
                with self.assertRaisesRegex(RuntimeError, 'Takt persistence .* changed'):
                    t.audit_source()

    def test_controls_change_only_the_intended_operation(self):
        swap = 'swap(&mut saved.task, task);'
        work = t.complete_item(t.ENGINE.read_text(), 'fn work(e:')
        enqueue = 'state.ready.push_back(work);'
        refusal = 'if let Err(p) = self.retry_candidate(&e, n, key, now) {'
        changes = {
            'task-negative': (swap, ''),
            'request-negative': (swap, swap + '\n    saved.task.as_mut().unwrap().request.as_mut().unwrap().args[7] ^= 1;'),
            'work-negative': (work, work.replace('node: n.id,', 'node: n.id ^ 1,')),
            'duplicate-negative': (enqueue, enqueue + ' ' + enqueue),
            'refusal-negative': (refusal, refusal + '\n                e.nodes.rows.borrow_mut().entries[0].queued = true;'),
        }
        self.assertEqual(changes.keys(), t.NEGATIVES.keys())
        for suite, (before, after) in changes.items():
            with self.subTest(suite=suite):
                self.assertEqual(self.source.count(before), 1)
                self.assertNotEqual(before, after)
                self.assertEqual(t.stage(suite)['main.rs'].decode(), self.source.replace(before, after))

    def test_lost_inspection_or_changed_control_fails_source_admission(self):
        shortened = deepcopy(self.manifest)
        shortened['suites']['takt-persistence-resume']['resume_last'].remove('takt-persistence/cases.rs::inspect')
        with patch.object(t.tomllib, 'loads', return_value=shortened), self.assertRaisesRegex(
                RuntimeError, 'Changed Takt persistence obligations'):
            t.audit_source()
        with patch.dict(t.NEGATIVES, {'task-negative': 'different failure'}), self.assertRaisesRegex(
                RuntimeError, 'Missing designated persistence control'):
            t.audit_source()
