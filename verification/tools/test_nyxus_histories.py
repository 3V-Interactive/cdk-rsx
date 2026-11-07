"""Source-selection and initial physical-input controls for the history probe."""
from pathlib import Path
import hashlib
import os
import signal
import sys
import tempfile
import unittest

import nyxus_histories as lane


class HistoriesProbeTests(unittest.TestCase):
    def test_scalar_constants_do_not_swallow_following_items(self):
        files = lane.sources()
        root = files['src/lib.rs'].decode()
        for name in ('PAGE:', 'MIN_BLOCK:', 'CELLS:', 'TREE_BITS:', 'TREE_WORDS:'):
            self.assertEqual(root.count('const ' + name), 1)
        self.assertNotIn('PageSource', root)
        self.assertNotIn('RECIPE_SOURCE', root)
        self.assertIn('struct PageHeader {', root)
        for bad in ('const A: usize = { 1 };', 'const A: usize =\n 1;'):
            with self.assertRaises(RuntimeError): lane.constant(bad, 'const A:')

    def test_original_statements_are_exact_and_targets_erasure_only(self):
        source = lane.PRODUCT.read_text()
        root = lane.sources()['src/lib.rs'].decode()
        for statement in ('(*page).live_spans += 1;', '(*page).live_spans -= 1;'):
            self.assertEqual(source.count(statement), 1)
            self.assertEqual(root.count(statement), 1)
        self.assertEqual(lane.trusted_items.trusted_functions(root), ['issue_counter', 'return_counter', 'link_page'])
        self.assertNotIn('#[ensures', root)
        self.assertNotIn('#[requires', root)
        proof = lane.sources()['src/ledger.rs'].decode()
        self.assertIn('Perm::from_mut(image)', proof)
        self.assertIn('(**pool).free.remove_ghost(&key)', proof)
        self.assertIn('Ticket { key, cell }', proof)
        self.assertIn('(**pool).free.insert_ghost(ticket.key, ticket.cell)', proof)
        for forbidden in ('Ghost::conjure', '#[trusted]', 'requires(false)', 'kani::assume'):
            self.assertNotIn(forbidden, proof)

    def test_frame_is_exported_and_a_returned_capability_is_reissued(self):
        proof = lane.sources()['src/ledger.rs'].decode()
        self.assertIn('#[ensures((^image)@ == image@)]\nfn owning_ledger', proof)
        self.assertIn('let reused_ticket = unsafe { issue_counter_checked', proof)
        self.assertIn('ghost!(&mut *pool), reused_ticket)', proof)
        self.assertNotIn('#[derive(Clone', proof)
        self.assertNotIn('#[derive(Copy', proof)

    def test_prepend_pointer_operand_projection_is_reversible(self):
        raw = lane.PRODUCT.read_text()
        original = lane.provider_resource.complete_item(raw, '    unsafe fn link_page(')
        projected = lane.link_projection(raw)
        new = '                let existing_head = self.pages[band][order];\n                (*existing_head).previous = page;'
        old = '                (*self.pages[band][order]).previous = page;'
        self.assertEqual(projected.replace(new, old), original)
        self.assertEqual(projected.count(new), 1)
        with self.assertRaises(RuntimeError): lane.link_projection(raw.replace(old, old + '\n' + old))
        declaration = lane.provider_resource.complete_item(raw, 'pub struct AllocatorHeap<')
        self.assertEqual(lane.heap_projection(raw).replace('    partial_heads:', '    partial:'), declaration)

    def test_counter_observer_covers_each_word_without_a_memcmp_loop(self):
        source = (lane.PROOFS / 'kani.rs').read_text()
        self.assertNotIn('header.free == free', source)
        for word in range(8): self.assertIn('a[' + str(word) + '] == b[' + str(word) + ']', source)
        self.assertIn('#[kani::unwind(4)]', source)

    def test_bounded_process_records_actual_invocation_and_timeout(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            argv = [sys.executable, '-B', '-c', 'raise SystemExit(7)']
            env = {'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'}
            record = lane.execute(argv, output, env, 2, output / 'exit.log')
            self.assertEqual(record['argv'], argv)
            self.assertEqual(record['cwd'], str(output))
            self.assertEqual(record['environment'], env)
            self.assertEqual(record['actual_exit'], 7)
            self.assertFalse(record['timed_out'])
            timed = lane.execute([sys.executable, '-B', '-c', 'import time;time.sleep(60)'],
                output, env, 0.1, output / 'timeout.log')
            self.assertTrue(timed['timed_out'])
            self.assertEqual(timed['actual_exit'], -signal.SIGKILL)
            self.assertLess(timed['elapsed_seconds'], 2)

    def test_unlisted_cargo_and_source_inputs_are_not_allowed(self):
        for name in ('build.rs', 'src/extra.rs', '.cargo/config.toml'):
            with self.subTest(name=name), tempfile.TemporaryDirectory() as directory:
                output = Path(directory)
                files = lane.sources()
                for key, data in files.items():
                    path = output / key
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(data)
                metadata = {**lane.declaration(output), 'staged': {key:hashlib.sha256(data).hexdigest() for key,data in files.items()}}
                lane.validate(output, metadata)
                extra = output / name
                extra.parent.mkdir(parents=True, exist_ok=True)
                extra.write_text('unlisted\n')
                with self.assertRaises(RuntimeError): lane.validate(output, metadata)


if __name__ == '__main__': unittest.main()
