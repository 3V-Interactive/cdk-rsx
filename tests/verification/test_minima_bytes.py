"""Source specialization, owning theorem scope and complete report admission."""
from pathlib import Path
from unittest.mock import patch
import copy, hashlib, json, tempfile, tomllib, unittest
import creusot_report, minima_bytes as subject


class MinimaByteContracts(unittest.TestCase):
    def test_source_maps_exact_reused_body_and_actual_push(self):
        fragments = subject.audit_source()
        self.assertIn('static ZERO: [u8; NODE_BYTES] = [0; NODE_BYTES];', fragments['clear'])
        self.assertIn('proofs::zero::zero_node()', fragments['lowered_clear'])
        self.assertIn('.unwrap()', fragments['lowered_clear'])
        self.assertNotIn('unwrap_or_else', fragments['lowered_clear'])
        self.assertIn('Self::clear(memory, physical);', fragments['reused'])
        self.assertIn(fragments['reused'], fragments['linear_seam'])
        self.assertEqual(subject.normalized(subject.creusot.function_body(fragments['linear_push'], 'push_page')),
                         subject.normalized('{ self.push(page); }'))
        self.assertIn('generation = slot.generation + 1', fragments['reused'])

    def test_entire_image_frames_and_full_geometry_are_explicit(self):
        checked = (subject.PROOFS / 'creusot/checked.rs').read_text()
        publication = (subject.PROOFS / 'creusot/publication.rs').read_text()
        self.assertIn('forall<i>', checked)
        self.assertIn('else { memory.bytes@[i] }', checked)
        self.assertIn('^(^memory).bytes == ^memory.bytes', checked)
        self.assertIn('memory.bytes@.len() == 3 * BLOCK_BYTES@', publication)
        self.assertIn('slots@[0].generation < u64::MAX', publication)
        self.assertIn('destination.push(page);', publication)
        constants, *_ = subject.source_parts()
        self.assertTrue(any('NODE_BYTES: usize = 4096' in value for value in constants))
        self.assertTrue(any('BLOCK_BYTES: u64 = 65_536' in value for value in constants))

    def test_no_new_memory_or_clear_trust_leaf(self):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        # Admission parsing uses an explicit std-contract fixture; installation
        # and its real pinned hash belong to the actual proof action.
        declaration = ('#[check(ghost)]\n        #[requires(self@.len() == src@.len())]\n'
            '        #[ensures((^self)@ == src@)]\n        fn copy_from_slice(&mut self, src: &[T]) where T: Copy;')
        with tempfile.TemporaryDirectory() as name:
            tool = Path(name)
            contract = tool / 'share/creusot-std/src/std/slice.rs'
            contract.parent.mkdir(parents=True)
            contract.write_text(declaration)
            fixture = copy.deepcopy(manifest)
            fixture['library']['slice_sha256'] = subject.creusot.sha(contract)
            with patch.object(subject.creusot, 'TOOL', tool):
                identity = subject.library_identity(fixture)
                self.assertEqual(identity['sha256'], fixture['library']['slice_sha256'])
                contract.write_text(declaration + '\n// changed\n')
                with self.assertRaisesRegex(RuntimeError, 'Pinned standard byte-copy contract changed'):
                    subject.library_identity(fixture)
                fixture['library']['slice_sha256'] = subject.creusot.sha(contract)
                contract.write_text(declaration + '\n' + declaration)
                fixture['library']['slice_sha256'] = subject.creusot.sha(contract)
                with self.assertRaisesRegex(RuntimeError, 'Unreviewed standard byte-copy declaration'):
                    subject.library_identity(fixture)
        with tempfile.TemporaryDirectory() as name:
            directory = Path(name)
            for path in (subject.PROOFS / 'creusot').iterdir():
                if path.is_file(): (directory / path.name).write_bytes(path.read_bytes())
            root = directory / 'fixture'; (root / 'creusot').mkdir(parents=True)
            for path in directory.iterdir():
                if path.is_file(): (root / 'creusot' / path.name).write_bytes(path.read_bytes())
            source = root / 'creusot/checked.rs'; source.write_text(source.read_text() + '\n#[trusted]\nfn false_leaf() {}\n')
            changed = copy.deepcopy(manifest)
            changed['files'] = {'creusot/' + p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in (root / 'creusot').iterdir()}
            with patch.object(subject, 'PROOFS', root), self.assertRaisesRegex(RuntimeError, 'unchecked assumption'):
                subject.audit_source(changed)

    def test_sealed_body_mutation_is_still_refused(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name); subject.stage(output); subject.verify_stage(output)
            path = output / 'src/lib.rs'; data = path.read_text()
            path.write_text(data.replace('physical * BLOCK_BYTES + node * NODE_BYTES as u64', 'physical * BLOCK_BYTES + (node + 1) * NODE_BYTES as u64'))
            # A recomputed digest cannot replace the independently selected source.
            self.assertEqual(len(subject.creusot.sha(path)), 64)
            with self.assertRaisesRegex(RuntimeError, 'exact staged source changed'): subject.verify_stage(output)

    def test_stage_symlink_is_refused_even_with_identical_bytes(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name); subject.stage(output)
            path = output / 'src/proofs/checked.rs'; other = output / 'copy.rs'; path.rename(other); path.symlink_to(other)
            with self.assertRaisesRegex(RuntimeError, 'exact staged source changed'): subject.verify_stage(output)

    def test_controls_only_change_designated_source(self):
        positive, _ = subject.sources()
        for control, (file, old, new, _) in subject.CONTROLS.items():
            altered, _ = subject.sources(control)
            changed = [name for name in positive if positive[name] != altered[name]]
            self.assertEqual(changed, ['src/proofs/' + file])
            self.assertEqual(altered[changed[0]], positive[changed[0]].replace(old.encode(), new.encode()))

    def test_independent_authored_inventory_is_complete(self):
        manifest = tomllib.loads(subject.MANIFEST.read_text()); subject.audit_source(manifest)
        self.assertEqual(len(manifest['authored']), 7)
        self.assertEqual(sum(map(len, manifest['authored'].values())), 11)
        self.assertEqual(len(manifest['proofs']), 7)
        changed = copy.deepcopy(manifest); changed['authored'].pop('checked.rs::clear_checked')
        with self.assertRaisesRegex(RuntimeError, 'Incomplete authored function inventory'): subject.audit_source(changed)
        changed = copy.deepcopy(manifest); changed['authored']['publication.rs::dirty_owner_rejoin'].pop()
        with self.assertRaisesRegex(RuntimeError, 'Authored assertion inventory changed'): subject.audit_source(changed)

    def fixture(self, root, control=None):
        goals = {}
        for name, main in subject.EXPECTED.items():
            goals[name] = frozenset((main, 'vc_imported'))
            node = {'prover': 'z3', 'time': 0.01}
            if control and name == subject.CONTROLS[control][3]: node = {'tactic':'split_vc','children':[node,None]}
            report = {'profile':[], 'proofs':{'Coma':{main:node,'vc_imported':{'prover':'cvc5','time':0.01}}}}
            path = root / name; path.parent.mkdir(parents=True, exist_ok=True); path.write_text(json.dumps(report))
        return creusot_report.GoalInventory(goals, (), (), {})

    def test_complete_positive_and_each_exact_logical_negative(self):
        for control in (None,'neighbor','origin'):
            with self.subTest(control=control), tempfile.TemporaryDirectory() as name:
                root = Path(name); inventory = self.fixture(root, control)
                log = '' if control is None else 'Goal Coma.' + subject.EXPECTED[subject.CONTROLS[control][3]] + ": failed\nError: 1 unproved file\nError: 'why3find prove' failed\n"
                result = subject.validate_reports(root, inventory, control, int(bool(control)), log)
                self.assertEqual(result['files'], 7); self.assertEqual(result['goal_count'], 14)
                if control: self.assertEqual(result['open_goals'], 1)

    def test_missing_imported_goal_and_wrong_open_file_are_refused(self):
        for control in (None,'neighbor','origin'):
            with self.subTest(control=control), tempfile.TemporaryDirectory() as name:
                root = Path(name); inventory = self.fixture(root, control)
                path = root / 'zero/zero_node/proof.json'; report = json.loads(path.read_text())
                del report['proofs']['Coma']['vc_imported']; path.write_text(json.dumps(report))
                with self.assertRaises(RuntimeError):
                    subject.creusot_report.validate_negative_directory(root, inventory, subject.EXPECTED,
                        subject.CONTROLS[control][3]) if control else subject.creusot_report.validate_directory(root, inventory, expected=subject.EXPECTED)
        with tempfile.TemporaryDirectory() as name:
            root = Path(name); inventory = self.fixture(root, 'origin')
            path = root / 'zero/zero_node/proof.json'; report = json.loads(path.read_text()); report['proofs']['Coma']['vc_zero_node'] = None; path.write_text(json.dumps(report))
            with self.assertRaises(RuntimeError): subject.creusot_report.validate_negative_directory(root, inventory, subject.EXPECTED, subject.CONTROLS['origin'][3])

    def test_native_failure_discards_failed_execution_after_live_frame_checks(self):
        source = (subject.PROOFS / 'native/main.rs').read_text()
        self.assertIn('Some(before + 7)', source)
        self.assertIn('owner.block_count(), 0', source)
        self.assertIn('neighbor_before', source)
        self.assertIn('payload.downcast_ref', source)
        self.assertIn('std::panic::set_hook(hook)', source)
        domain = (subject.PROOFS / 'native/domain.rs').read_text()
        self.assertIn('sole VecMemory byte owner', domain)
        self.assertNotIn('Rc<RefCell<VecMemory', domain)
        self.assertIn('failed execution', subject.SCOPE + source)


if __name__ == '__main__': unittest.main()
