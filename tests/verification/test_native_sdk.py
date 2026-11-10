"""Resolved native dependency selection and source-boundary checks."""
import copy
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import native_sdk


class NativeDependencySnapshotTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.project = self.root / 'selected'
        self.sdk = self.root / 'cdk-rsx/ver1/crates'
        self.registry = self.root / 'cache/product-cargo-home/registry/src/pinned/dependency'
        self.registry.mkdir(parents=True)
        (self.registry / 'Cargo.toml').write_text('registry manifest')
        (self.registry / 'included.data').write_text('compile-time bytes')
        self.enterContext(patch.object(native_sdk, 'ROOT', self.root))
        self.enterContext(patch.object(native_sdk.kani, 'TEMP', self.root / 'cache'))
        self.graph = {
            'packages': [
                {'id': 'selected', 'name': 'selected', 'manifest_path': str(self.project / 'Cargo.toml')},
                {'id': 'sdk', 'name': 'sdk', 'manifest_path': str(self.sdk / 'sdk/Cargo.toml')},
                {'id': 'registry', 'name': 'registry', 'manifest_path': str(self.registry / 'Cargo.toml')},
                {'id': 'unrelated', 'name': 'unrelated', 'manifest_path': str(self.sdk / 'unrelated/Cargo.toml')},
                {'id': 'foreign', 'name': 'foreign', 'manifest_path': str(self.root / 'unadmitted/Cargo.toml')},
            ],
            'resolve': {'nodes': [
                {'id': 'selected', 'deps': [{'pkg': 'sdk'}]},
                {'id': 'sdk', 'deps': [{'pkg': 'registry'}]},
                {'id': 'registry', 'deps': []},
                {'id': 'unrelated', 'deps': [{'pkg': 'foreign'}]},
                {'id': 'foreign', 'deps': []},
            ]},
        }

    def capture(self, graph=None, project=None, **kwargs):
        return native_sdk.dependency_snapshot(graph or self.graph, project or self.project, **kwargs)

    def test_unrelated_workspace_member_is_excluded_but_transitive_registry_sources_are_complete(self):
        before = self.capture()
        self.assertEqual(set(before), {str(self.registry / 'Cargo.toml'), str(self.registry / 'included.data')})
        (self.registry / 'included.data').write_text('changed source')
        self.assertNotEqual(self.capture(), before)

    def test_consumed_unadmitted_path_is_rejected_at_any_dependency_depth(self):
        for node_index in (0, 1, 2):
            graph = copy.deepcopy(self.graph)
            graph['resolve']['nodes'][node_index]['deps'].append({'pkg': 'foreign'})
            with self.subTest(node=node_index), self.assertRaisesRegex(RuntimeError, 'private recorded source tree'):
                self.capture(graph)

    def test_consumed_registry_symlink_remains_rejected(self):
        (self.registry / 'foreign').symlink_to(self.root / 'outside')
        with self.assertRaisesRegex(RuntimeError, 'Symlinked native dependency'):
            self.capture()

    def test_virtual_workspace_requires_its_explicit_selected_package(self):
        with self.assertRaisesRegex(RuntimeError, 'one selected project package'):
            self.capture(project=self.root)
        self.assertEqual(self.capture(project=self.root, package='selected'), self.capture())
        with self.assertRaisesRegex(RuntimeError, 'private recorded source tree'):
            self.capture(project=self.root, package='unrelated')
        with self.assertRaisesRegex(RuntimeError, 'one selected project package'):
            self.capture(project=self.root, package='missing')

    def test_reachable_dependency_requires_complete_resolved_metadata(self):
        for field in ('packages', 'nodes'):
            graph = copy.deepcopy(self.graph)
            if field == 'packages':
                graph['packages'] = [item for item in graph['packages'] if item['id'] != 'registry']
            else:
                graph['resolve']['nodes'] = [item for item in graph['resolve']['nodes'] if item['id'] != 'registry']
            with self.subTest(field=field), self.assertRaisesRegex(RuntimeError, 'lacks package/node metadata'):
                self.capture(graph)

    def test_duplicate_or_ambiguous_project_identities_are_rejected(self):
        graph = copy.deepcopy(self.graph)
        graph['packages'].append(copy.deepcopy(graph['packages'][0]))
        with self.assertRaisesRegex(RuntimeError, 'Duplicate native dependency'):
            self.capture(graph)
        graph = copy.deepcopy(self.graph)
        graph['packages'].append({'id': 'other-selected', 'name': 'selected',
                                  'manifest_path': str(self.project / 'Cargo.toml')})
        graph['resolve']['nodes'].append({'id': 'other-selected', 'deps': []})
        with self.assertRaisesRegex(RuntimeError, 'one selected project package'):
            self.capture(graph)


if __name__ == '__main__':
    unittest.main()
