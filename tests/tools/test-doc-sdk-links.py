"""Current SDK navigation and historical qualification citations stay distinct."""
import contextlib
import importlib.util
import io
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
spec = importlib.util.spec_from_file_location('newstack_doc_links', ROOT / 'tools/check-docs.py')
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)
spec = importlib.util.spec_from_file_location('sdk_doc_engine', ROOT / 'cdk-rsx/tools/check-docs.py')
engine = importlib.util.module_from_spec(spec)
spec.loader.exec_module(engine)


class AuthoredTargets(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix='documentation sources ')
        self.root = Path(self.temporary.name)
        subprocess.run(['git', 'init', '--quiet', str(self.root)], check=True)
        (self.root / '.gitignore').write_text('/ignored/\n')
        self.document = self.root / 'README.md'

    def tearDown(self):
        self.temporary.cleanup()

    def rejected(self, target):
        self.document.write_text(f'[Guide]({target})\n')
        with patch.object(checker, 'ROOT', self.root), contextlib.redirect_stderr(io.StringIO()):
            return checker.check_authored_targets([self.document], engine)

    def test_empty_leftover_directory_is_rejected_even_when_it_exists(self):
        (self.root / 'old/reviews').mkdir(parents=True)
        self.assertTrue(self.rejected('old/reviews/'))

    def test_ignored_outputs_cannot_satisfy_source_links(self):
        output = self.root / 'ignored/result.md'
        output.parent.mkdir()
        output.write_text('generated output')
        self.assertTrue(self.rejected('ignored/'))
        self.assertTrue(self.rejected('ignored/result.md'))

    def test_new_authored_sources_work_before_staging(self):
        source = self.root / 'research/reviews/source.md'
        source.parent.mkdir(parents=True)
        source.write_text('authored finding')
        self.assertFalse(self.rejected('research/reviews/'))
        self.assertFalse(self.rejected('research/reviews/source.md'))


class Engine:
    def __init__(self, target):
        self.target = target

    def links(self, text):
        return [(0, self.target, None)]


class SdkCitationScope(unittest.TestCase):
    def rejected(self, path, engine):
        with contextlib.redirect_stderr(io.StringIO()):
            return checker.check_sdk_citations([ROOT / path], engine)

    def source(self, revision, target='docs/README.md'):
        return Engine(f'{checker.HISTORICAL_SDK_REPOSITORY}/blob/{revision}/{target}')

    def test_current_navigation_uses_local_sdk_source(self):
        self.assertFalse(self.rejected('README.md', Engine('docs/README.md')))
        self.assertTrue(self.rejected('README.md', self.source('409a7176096c06c2dd9b7e491e8dc630951e83b4')))

    def test_current_scope_includes_imported_sdk_guides(self):
        self.assertIn(ROOT / 'docs/building.md', checker.current_paths())
        self.assertIn(ROOT / 'cdk-rsx/AGENTS.md', checker.current_paths())

    def test_checkout_under_tmp_still_checks_authored_guides(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary) / 'tmp' / 'checkout'
            guide = root / 'docs/guide.md'
            guide.parent.mkdir(parents=True)
            guide.touch()
            with patch.object(checker, 'ROOT', root):
                self.assertIn(guide, checker.current_paths())

    def test_qualification_note_keeps_its_available_exact_source(self):
        self.assertFalse(self.rejected('verification/docs/workstreams/minima-batch7.md',
            self.source('409a7176096c06c2dd9b7e491e8dc630951e83b4')))

    def test_missing_original_uses_reviewed_publication_revision_for_same_path(self):
        original = '409a7176096c06c2dd9b7e491e8dc630951e83b4'
        published = '66cf55e42ea23810546c5361c10dd5168f833728'
        results = [subprocess.CompletedProcess([], status) for status in (1, 0)]
        with patch.object(checker.subprocess, 'run', side_effect=results) as git:
            self.assertFalse(self.rejected('verification/docs/workstreams/minima-batch7.md', self.source(original)))
        self.assertEqual([call.args[0][-1] for call in git.call_args_list],
                         [f'{original}:docs/README.md', f'{published}:docs/README.md'])

    def test_historical_citation_still_rejects_mutable_or_missing_source(self):
        report = 'verification/docs/workstreams/minima-batch7.md'
        for engine in (self.source('main'), self.source('0' * 40),
                       self.source('409a7176096c06c2dd9b7e491e8dc630951e83b4', 'missing-source.rs')):
            with self.subTest(target=engine.target):
                self.assertTrue(self.rejected(report, engine))


if __name__ == '__main__':
    unittest.main()
