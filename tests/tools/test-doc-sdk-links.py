"""Current SDK navigation and historical qualification citations stay distinct."""
import contextlib
import importlib.util
import io
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
spec = importlib.util.spec_from_file_location('newstack_doc_links', ROOT / 'tools/check-docs.py')
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)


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
        self.assertFalse(self.rejected('README.md', Engine('cdk-rsx/docs/README.md')))
        self.assertTrue(self.rejected('README.md', self.source('409a7176096c06c2dd9b7e491e8dc630951e83b4')))

    def test_current_scope_includes_imported_sdk_guides(self):
        self.assertIn(ROOT / 'cdk-rsx/docs/building.md', checker.current_paths())
        self.assertIn(ROOT / 'cdk-rsx/AGENTS.md', checker.current_paths())

    def test_qualification_note_keeps_its_available_exact_source(self):
        self.assertFalse(self.rejected('verification/docs/workstreams/minima-batch7.md',
            self.source('409a7176096c06c2dd9b7e491e8dc630951e83b4')))

    def test_historical_citation_still_rejects_mutable_or_missing_source(self):
        report = 'verification/docs/workstreams/minima-batch7.md'
        for engine in (self.source('main'), self.source('0' * 40),
                       self.source('409a7176096c06c2dd9b7e491e8dc630951e83b4', 'missing-source.rs')):
            with self.subTest(target=engine.target):
                self.assertTrue(self.rejected(report, engine))


if __name__ == '__main__':
    unittest.main()
