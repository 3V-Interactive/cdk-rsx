"""Source-only admission checks for explicit logical/translation fixture roles."""
import unittest

import creusot_frontend as frontend
import creusot_index as indexing
import creusot_perm_place as permission


class FixtureRoles(unittest.TestCase):
    def test_known_fixtures_keep_logical_source_and_enable_only_the_requested_module(self):
        for path, modules, count in (
            (indexing.FIXTURE, indexing.TRANSLATION_MODULES, 3),
            (permission.FIXTURE, permission.TRANSLATION_MODULES, 5),
            (frontend.FOR_FIXTURE, frontend.FOR_TRANSLATION_MODULES, 1),
        ):
            with self.subTest(fixture=path.name):
                source = path.read_text()
                self.assertEqual(len(modules), count)
                self.assertEqual(frontend.fixture_role(source, modules, 'proof'), source)
                for selected in modules:
                    staged = frontend.fixture_role(source, modules, selected)
                    self.assertEqual(staged.count(frontend.TRANSLATION_ENABLED), 1)
                    self.assertEqual(staged.count(frontend.TRANSLATION_DISABLED), count - 1)
                    self.assertIn(frontend.TRANSLATION_ENABLED + 'mod ' + selected + ' {', staged)
                    # Only the explicit role marker may differ; all bodies and
                    # existing contracts/erasure attributes stay byte-identical.
                    self.assertEqual(staged.replace(frontend.TRANSLATION_ENABLED, frontend.TRANSLATION_DISABLED), source)

    def test_every_index_and_permission_control_keeps_its_selected_role(self):
        for suite, negatives in ((indexing, 17), (permission, 25)):
            source = suite.FIXTURE.read_text()
            rows = suite.cases(source)
            self.assertEqual(sum(rejection is not None for _, _, _, rejection in rows), negatives)
            self.assertEqual({selected for _, _, selected, _ in rows}, {'proof', *suite.TRANSLATION_MODULES})
            for label, changed, selected, rejection in rows:
                with self.subTest(suite=suite.__name__, case=label):
                    staged = frontend.fixture_role(changed, suite.TRANSLATION_MODULES, selected)
                    self.assertEqual(staged.count(frontend.TRANSLATION_ENABLED), int(selected != 'proof'))
                    self.assertEqual(staged.replace(frontend.TRANSLATION_ENABLED, frontend.TRANSLATION_DISABLED), changed)
                    if rejection:
                        self.assertTrue(rejection.startswith(selected + '::'))
            if suite is permission:
                self.assertIn('alias-reuse', {label for label, _, _, _ in rows})

    def test_missing_extra_or_pre_enabled_markers_are_refused(self):
        source = indexing.FIXTURE.read_text()
        variants = (
            source.replace(frontend.TRANSLATION_DISABLED, '', 1),
            source + '\n' + frontend.TRANSLATION_DISABLED + 'mod extra { }\n',
            source.replace(frontend.TRANSLATION_DISABLED, frontend.TRANSLATION_ENABLED, 1),
        )
        for changed in variants:
            with self.assertRaisesRegex(RuntimeError, 'marker count'):
                frontend.fixture_role(changed, indexing.TRANSLATION_MODULES, 'proof')

    def test_changed_module_unknown_role_or_invalid_declaration_is_refused(self):
        source = indexing.FIXTURE.read_text()
        with self.assertRaisesRegex(RuntimeError, 'Missing or changed'):
            frontend.fixture_role(source.replace('mod order_translation {', 'mod renamed {'),
                                  indexing.TRANSLATION_MODULES, 'proof')
        with self.assertRaisesRegex(RuntimeError, 'Unknown fixture role'):
            frontend.fixture_role(source, indexing.TRANSLATION_MODULES, 'unlisted')
        for modules in (('translation', 'translation'), ('proof',)):
            with self.assertRaisesRegex(RuntimeError, 'Invalid translation-only'):
                frontend.fixture_role(source, modules, 'proof')


if __name__ == '__main__':
    unittest.main()
