"""Admission controls for exact last-page resource transfer, without solver runs."""
from pathlib import Path
import copy
import json
import shutil
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import allocator_return as lane
import kani_obligations as obligations


class ReturnTests(unittest.TestCase):
    def test_selected_source_retains_complete_final_branch(self):
        source = lane.final_source(lane.PRODUCT.read_text())
        for text in ('let page = page_base(block);', '(*page).live_spans -= 1;',
                     'self.unlink_page(page, previous_bin);',
                     'source.release_pages(NonNull::new_unchecked(page.cast()), 1);', 'return;'):
            self.assertIn(text, source)
        self.assertNotIn('while order', source)
        self.assertNotIn('set_free', source)
        self.assertNotIn('#[trusted]', source)

    def test_source_and_all_three_linear_regions_are_reviewed(self):
        lane.audit_source()
        source = lane.checked_source()
        for name in ('header', 'padding', 'payload'):
            self.assertIn('returned_'+name+' = (**caps).live_'+name+'.take()', source)
            self.assertIn(name+'_token', source)
        self.assertIn('struct SoleSpan', source)
        self.assertNotIn('derive(Copy', source)
        self.assertNotIn('derive(Clone', source)
        self.assertIn('payload_future((^*caps).returned_padding)', source)
        self.assertIn('image.padding@ == *initial_padding', source)
        self.assertIn('image.payload@ == *initial_payload', source)

    def test_resealed_body_and_same_byte_symlink_are_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            lane.stage(output, 'creusot', None)
            lane.verify_stage(output, 'creusot', None)
            path = output/'src/lib.rs'
            source = path.read_text()
            path.write_text(source.replace('source.release_pages(NonNull::new_unchecked(page.cast()), 1);',
                                           'source.release_pages(NonNull::new_unchecked(page.cast()), 2);'))
            with self.assertRaises(RuntimeError): lane.verify_stage(output, 'creusot', None)
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            lane.stage(output, 'creusot', None)
            path = output/'src/return.rs'; same = output/'same-source.rs'
            same.write_bytes(path.read_bytes()); path.unlink(); path.symlink_to(same)
            with self.assertRaises(RuntimeError): lane.verify_stage(output, 'creusot', None)

    def test_trusted_contract_and_added_qualified_trust_fail_before_tools(self):
        for mutation in ('contract', 'extra'):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as directory:
                proofs = Path(directory)/'proofs'; shutil.copytree(lane.PROOFS, proofs)
                cfg = copy.deepcopy(lane.pin()); path = proofs/'creusot/projection.rs'
                text = path.read_text()
                text = (text.replace('#[trusted]', '#[ensures(false)]\n#[trusted]', 1) if mutation == 'contract'
                        else text+'\n#[creusot_std::prelude::trusted]\nfn extra() {}\n')
                path.write_text(text); cfg['files']['creusot/projection.rs'] = lane.creusot.sha(path)
                with patch.object(lane, 'PROOFS', proofs), patch.object(lane, 'pin', return_value=cfg):
                    with self.assertRaisesRegex(RuntimeError, 'Trusted complete contract|Unreviewed trusted'):
                        lane.audit_source()

    def test_every_origin_semantic_assertion_and_cover_is_required(self):
        for control in (None, 'negative'):
            key, manifest = lane.origin_manifest(control)
            name = 'transient::proofs::'+('origin_negative' if control else 'origin')
            required = obligations.required(key, {name}, manifest=manifest)[name]
            self.assertEqual(len(required), 5)
            self.assertEqual(sum(item.category == 'cover' for item in required), 2)
            checks = [item.check() for item in required]
            obligations.validate(checks, required, name)
            for index in range(len(checks)):
                with self.subTest(control=control, index=index), self.assertRaises(RuntimeError):
                    obligations.validate(checks[:index]+checks[index+1:], required, name)

    def test_semantic_controls_keep_the_true_owner_rejoin(self):
        for name, false in lane.SEMANTICS.items():
            code = lane.checked_source(name)
            self.assertIn('unsafe { heap.release_final_proof(', code)
            self.assertIn('proof_assert!(image.payload@ == *initial_payload);', code)
            self.assertIn('proof_assert!(image.padding@ == *initial_padding);', code)
            self.assertEqual(code.count(false), 1)
            self.assertTrue(false.startswith('proof_assert!(!low || '))
        code = lane.checked_source('double-owner')
        self.assertLess(code.index('let duplicate = ticket;'), code.index('let SoleSpan { block, mut caps } = ticket;'))

    def test_controls_change_only_the_designated_erased_body(self):
        baseline = lane.checked_source()
        for control in lane.ERASURES:
            changed = lane.checked_source(control)
            self.assertNotEqual(changed, baseline)
            self.assertEqual(changed.split('unsafe fn release_final_proof', 1)[0],
                             baseline.split('unsafe fn release_final_proof', 1)[0])
            self.assertEqual(changed.split('struct SoleSpan', 1)[1], baseline.split('struct SoleSpan', 1)[1])

    def test_native_calls_actual_complete_allocator_and_checks_real_layout(self):
        native = lane.native_files()['transient.rs']
        self.assertTrue(native.startswith(lane.PRODUCT.read_bytes()))
        self.assertIn(b'heap.acquire_span(&mut source, order, band)', native)
        self.assertIn(b'heap.release_span(&mut source, pointer, order)', native)
        self.assertIn(b'core::mem::offset_of!(PageImage, padding)', native)
        self.assertIn(b'for index in 88..PAGE', native)
        self.assertIn(b'std::alloc::dealloc', native)
        self.assertNotIn(b'release_final_proof', native)

    def test_extra_staged_rust_source_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory); lane.stage(output, 'creusot', None)
            (output/'src/unused.rs').write_text('fn extra() {}\n')
            with self.assertRaisesRegex(RuntimeError, 'Unexpected staged proof source'):
                lane.verify_stage(output, 'creusot', None)

    def test_audit_reprints_only_exact_raw_coma_in_a_fresh_tree(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)/'run'; output.mkdir()
            root = output/'verif/page_pool_creusot_rlib'
            raw, goals = {}, {}
            for name, main in lane.EXPECTED.items():
                relative = 'proof/'+name.removesuffix('/proof.json')+'.coma'
                raw[relative] = b'// exact recorded raw Coma\n'
                goals[name] = frozenset((main,))
            for name in lane.ORIGINALS: raw[name] = b'// exact original unproved Coma\n'
            for relative, content in raw.items():
                path = root/relative; path.parent.mkdir(parents=True, exist_ok=True); path.write_bytes(content)
                printed = output/'goal-inventory'/Path(relative).with_suffix('.why')
                printed.parent.mkdir(parents=True, exist_ok=True)
                goal = ('refines' if not relative.startswith('proof/') else
                        lane.EXPECTED[relative.removeprefix('proof/').removesuffix('.coma')+'/proof.json'])
                printed.write_text('theory Coma\n goal '+goal+': true\nend\n')
            (root/'proof/proof.json').write_text('{}')
            (output/'inventory.json').write_text(json.dumps({'goals': {k: sorted(v) for k,v in goals.items()},
                'originals': {k: sorted(v) for k,v in lane.ORIGINALS.items()}, 'hashes': {}}))
            def fresh(proof_root, *args, **kwargs):
                translation = kwargs['translation_root']
                self.assertNotEqual(translation, root)
                self.assertFalse(any(translation.rglob('proof.json')))
                self.assertEqual({p.relative_to(translation).as_posix(): p.read_bytes()
                                  for p in translation.rglob('*.coma')}, raw)
                return SimpleNamespace(goals=goals, original_source_goals=lane.ORIGINALS, verify=lambda: None)
            with patch.object(lane.kani, 'TEMP', Path(directory)), \
                 patch.object(lane.creusot_report.GoalInventory, 'verify'), \
                 patch.object(lane.creusot_report, 'goal_inventory', side_effect=fresh) as printer:
                self.assertEqual(lane.load_inventory(output).goals, goals)
                self.assertEqual(printer.call_count, 1)
            self.assertEqual((root/'proof/proof.json').read_text(), '{}')

    def test_environment_population_and_origin_commands_are_fixed(self):
        env = lane.environment_record({'PATH': 'private', 'RUSTFLAGS': 'flags'})
        self.assertEqual(env['PATH'], 'private')
        self.assertIn('WHY3LOADPATH', env)
        self.assertIsNone(env['WHY3LOADPATH'])
        for control, expected in ((None, 'origin'), ('negative', 'origin_negative')):
            command = lane.planned_commands(Path('/example'), 'kani', control)[0]
            self.assertEqual(command[command.index('--harness')+1], 'transient::proofs::'+expected)
            self.assertEqual(command[command.index('--harness-timeout')+1], '90s')
            self.assertIn('--exact', command)

    def test_duplicate_owner_error_must_name_the_actual_linear_field(self):
        source = lane.proof_files('double-owner')['src/return.rs'].decode()
        marker = source.index('let SoleSpan { block, mut caps } = ticket;')
        field = source.index('mut caps', marker)
        line, column = source.count('\n', 0, field)+1, field-source.rfind('\n', 0, field)
        log = ('error[E0382]: use of moved value: `ticket.caps`\n'
               f'   --> src/return.rs:{line}:{column}\n'
               'error: could not compile `page-pool-creusot` (lib) due to 1 previous error; 3 warnings emitted\n'
               'Error: Compilation failed\n')
        lane.compile_negative(log, 1)
        for changed in (log.replace('ticket.caps', 'ticket.block'),
                        log.replace(f':{line}:{column}', f':{line+1}:{column}')):
            with self.assertRaises(RuntimeError): lane.compile_negative(changed, 1)


if __name__ == '__main__': unittest.main()
