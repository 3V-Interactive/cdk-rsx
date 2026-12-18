#!/usr/bin/env python3
"""Impact selection exercises Cargo graph semantics and frozen Git inputs."""
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("newstack_impact", ROOT / "tools/impact.py")
impact = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = impact
SPEC.loader.exec_module(impact)


def cargo_document(root, edges=None, names=None, members=None, external=()):
    edges = edges or {"leaf": [], "middle": ["leaf"], "app": ["middle"]}
    names = names or {}
    packages = []
    for name in edges:
        packages.append({"id": "opaque:" + name, "name": names.get(name, name),
                         "manifest_path": str(root / name / "Cargo.toml"),
                         "targets": [{"kind": ["lib"], "doctest": True}]})
    for name in external:
        packages.append({"id": "opaque:" + name, "name": name,
                         "manifest_path": str(root.parent / "registry" / name / "Cargo.toml")})
    return {"packages": packages, "workspace_root": str(root),
            "workspace_members": ["opaque:" + name for name in (members or edges)],
            "resolve": {"nodes": [{"id": "opaque:" + name,
                "deps": [{"pkg": "opaque:" + dep, "name": "renamed_" + dep,
                          "dep_kinds": [{"kind": "build", "target": "cfg(windows)"}]} for dep in dependencies]}
                                   for name, dependencies in edges.items()]}}


def task(name, packages=(), inputs=(), dependencies=(), suite="native"):
    return {"id": name, "suite": suite, "packages": list(packages),
            "inputs": list(inputs), "dependencies": list(dependencies)}


class GraphTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)

    def test_resolved_graph_keeps_build_target_and_renamed_edges(self):
        graph = impact.add_metadata(impact.Graph(self.root), cargo_document(self.root))
        self.assertEqual(graph.affected({"leaf/Cargo.toml"}),
                         {"leaf/Cargo.toml", "middle/Cargo.toml", "app/Cargo.toml"})
        self.assertEqual(graph.resolve("leaf"), "leaf/Cargo.toml")
        self.assertEqual(graph.resolve("leaf/Cargo.toml"), "leaf/Cargo.toml")
        self.assertEqual(graph.resolve(self.root / "leaf"), "leaf/Cargo.toml")

    def test_vendor_path_owner_need_not_be_workspace_member(self):
        doc = cargo_document(self.root, {"app": ["vendor"], "vendor": []}, members=["app"])
        graph = impact.add_metadata(impact.Graph(self.root), doc)
        self.assertEqual(graph.owner("vendor/src/kernel.rs"), "vendor/Cargo.toml")
        self.assertEqual(graph.member_packages["Cargo.toml"], {"app/Cargo.toml"})
        self.assertIn("app/Cargo.toml", graph.affected({"vendor/Cargo.toml"}))

    def test_registry_intermediary_does_not_hide_a_local_patch(self):
        doc = cargo_document(self.root, {"app": ["upstream"], "patch": [], "upstream": ["patch"]})
        next(row for row in doc['packages'] if row['name'] == 'upstream')['manifest_path'] = str(self.root.parent / 'registry/upstream/Cargo.toml')
        graph = impact.add_metadata(impact.Graph(self.root), doc)
        self.assertIn("app/Cargo.toml", graph.affected({"patch/Cargo.toml"}))
        self.assertNotIn("upstream/Cargo.toml", graph.packages)

    def test_duplicate_package_names_require_manifest_identity(self):
        graph = impact.add_metadata(impact.Graph(self.root), cargo_document(
            self.root, {"one": [], "two": []}, names={"one": "same", "two": "same"}))
        self.assertEqual(graph.resolve("one/Cargo.toml"), "one/Cargo.toml")
        with self.assertRaisesRegex(impact.PlanningError, "Ambiguous"):
            graph.resolve("same")

    def test_most_specific_package_owns_nested_vendor_paths(self):
        graph = impact.add_metadata(impact.Graph(self.root), cargo_document(
            self.root, {"crates": [], "crates/vendor": []}))
        self.assertEqual(graph.owner("crates/vendor/src/lib.rs"), "crates/vendor/Cargo.toml")

    def test_cargo_cache_uses_actual_feature_configuration_and_no_filters(self):
        doc = cargo_document(self.root)
        calls = []
        def run(command, **kwargs):
            calls.append((command, kwargs))
            return subprocess.CompletedProcess(command, 0, json.dumps(doc), '')
        reader = impact.Metadata(self.root, env={"PRIVATE": "yes"}, cargo="pinned-cargo")
        with patch.object(impact.subprocess, "run", side_effect=run):
            graph = impact.load_graph(self.root, ["Cargo.toml", "Cargo.toml",
                {"manifest": "Cargo.toml", "features": ["hylix"], "no_default_features": True}], metadata=reader)
        self.assertEqual(len(calls), 2)
        for command, kwargs in calls:
            self.assertEqual(command[0], 'pinned-cargo')
            for flag in ('--locked', '--offline', '--format-version'):
                self.assertIn(flag, command)
            self.assertNotIn('--no-deps', command)
            self.assertNotIn('--all-features', command)
            self.assertNotIn('--filter-platform', command)
            self.assertEqual(kwargs['env'], {"PRIVATE": "yes"})
        self.assertIn('--features', calls[1][0])
        self.assertIn('--no-default-features', calls[1][0])
        self.assertEqual(len(graph.packages), 3)

    def test_native_discovery_does_not_need_resolved_dependencies(self):
        doc = cargo_document(self.root, {"leaf": [], "vendor": []}, members=["leaf"])
        doc["resolve"] = None
        with patch.object(impact.subprocess, 'run', return_value=subprocess.CompletedProcess(
                [], 0, json.dumps(doc), '')) as command:
            packages = impact.workspace_packages(self.root, 'Cargo.toml')
        self.assertEqual(set(packages), {'leaf'})
        self.assertIn('--no-deps', command.call_args.args[0])
        self.assertEqual(packages['leaf']['package_manifest'], self.root/'leaf/Cargo.toml')

    def test_current_metadata_failure_is_not_an_empty_graph(self):
        result = subprocess.CalledProcessError(101, 'cargo', stderr='missing dependency')
        with patch.object(impact.subprocess, 'run', side_effect=result):
            with self.assertRaisesRegex(impact.PlanningError, 'missing dependency'):
                impact.load_graph(self.root, ['Cargo.toml'])
        with patch.object(impact.subprocess, 'run', return_value=subprocess.CompletedProcess(
                [], 0, json.dumps({'resolve': None}), '')):
            with self.assertRaises(impact.PlanningError):
                impact.load_graph(self.root, ['Cargo.toml'])


class WorkspaceCoverageTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        subprocess.run(['git', 'init', '--quiet', str(self.root)], check=True)
        self.graph = impact.Graph(self.root)

    def source(self, path, *, tracked=False):
        file = self.root / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text('[package]\nname = "fixture"\nversion = "0.1.0"\n')
        if tracked:
            subprocess.run(['git', 'add', path], cwd=self.root, check=True)
        return file

    def test_registered_package_and_virtual_workspace_are_covered(self):
        self.source('cdk-rsx/Cargo.toml', tracked=True)
        self.source('cdk-rsx/crates/fixture/Cargo.toml')
        self.graph.member_packages['cdk-rsx/Cargo.toml'] = {'cdk-rsx/crates/fixture/Cargo.toml'}
        self.graph.packages['cdk-rsx/crates/fixture/Cargo.toml'] = {}
        impact.validate_workspace_coverage(self.root, self.graph)

    def test_tracked_and_untracked_unregistered_areas_fail(self):
        self.source('benches/new-workload/Cargo.toml', tracked=True)
        self.source('tests/new-fixture/Cargo.toml')
        with self.assertRaisesRegex(impact.PlanningError,
                                    'benches/new-workload/Cargo.toml, tests/new-fixture/Cargo.toml'):
            impact.validate_workspace_coverage(self.root, self.graph)

    def test_registered_ancestor_does_not_hide_standalone_nested_workspace(self):
        self.source('benches/current/Cargo.toml')
        self.source('benches/current/new/Cargo.toml')
        self.graph.packages['benches/current/Cargo.toml'] = {}
        with self.assertRaisesRegex(impact.PlanningError, 'benches/current/new/Cargo.toml'):
            impact.validate_workspace_coverage(self.root, self.graph)

    def test_exclusions_are_explicit_and_explained(self):
        self.source('cdk-rsx/crates/crypto/vendor/control/Cargo.toml')
        impact.validate_workspace_coverage(self.root, self.graph,
            {'cdk-rsx/**/vendor/**': 'Upstream snapshots and independent reference controls.'})
        with self.assertRaisesRegex(impact.PlanningError, 'needs a reason'):
            impact.validate_workspace_coverage(self.root, self.graph, {'cdk-rsx/**': ''})
        with self.assertRaisesRegex(impact.PlanningError, 'repository-relative'):
            impact.validate_workspace_coverage(self.root, self.graph, {'../outside': 'Invalid.'})

    def test_separate_owners_and_ignored_outputs_are_not_scanned(self):
        self.source('research/experiment/Cargo.toml')
        self.source('verification/proof/Cargo.toml')
        self.source('benches/current/tmp/build/Cargo.toml')
        (self.root / '.gitignore').write_text('**/tmp/\n')
        impact.validate_workspace_coverage(self.root, self.graph)

    def test_deleted_tracked_manifest_is_not_current_source(self):
        self.source('tests/removed/Cargo.toml', tracked=True).unlink()
        impact.validate_workspace_coverage(self.root, self.graph)


class SelectionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.graph = impact.add_metadata(impact.Graph(self.root), cargo_document(self.root))
        self.tasks = [task('leaf', ['leaf']), task('middle', ['middle']), task('app', ['app']),
                      task('node', inputs=['host/**']), task('static:docs', suite='static'),
                      task('optional', inputs=['extra/**'], suite='full')]
        self.default = {'leaf', 'middle', 'app', 'node', 'static:docs'}

    def select(self, paths, tasks=None, old_tasks=None, old_graph=None, **kwargs):
        tasks = self.tasks if tasks is None else tasks
        return impact.select_changes(self.root, tasks, self.graph, changed_paths=paths,
            default_ids=self.default, old_tasks=tasks if old_tasks is None else old_tasks,
            old_graph=self.graph if old_graph is None else old_graph, **kwargs)

    def test_leaf_change_selects_reverse_consumers_not_unrelated_host(self):
        plan = self.select(['leaf/src/lib.rs'])
        self.assertEqual(plan['selected'], ['app', 'leaf', 'middle'])
        self.assertIn('leaf/src/lib.rs', plan['reasons']['app'][0])
        self.assertFalse(plan['fallbacks'])

    def test_large_plan_keeps_selection_and_does_not_repeat_the_whole_diff(self):
        names = [f"consumer-{i}" for i in range(550)]
        tasks = [task(name, inputs=["host/**"]) for name in names]
        paths = [f"host/{i:04}-common-verification-helper.py" for i in range(500)]
        notes = [f"unknown functional owner: path-{i}" for i in range(200)]
        plan = impact.select_changes(self.root, tasks, self.graph, changed_paths=paths, notes=notes,
                                     old_tasks=tasks, old_graph=self.graph)
        self.assertEqual(plan["selected"], sorted(names))
        self.assertEqual(plan["fallbacks"], sorted(notes))
        self.assertEqual(plan["changed"], paths)
        self.assertIn("484 more matches", plan["reasons"][names[0]][-2])
        self.assertIn("fallback", plan["reasons"][names[0]][-1])
        self.assertLess(len(json.dumps(plan, indent=2)), 1_000_000)
        direct = self.select(paths)
        self.assertEqual(direct["selected"], ["node"])
        self.assertEqual(direct["reasons"]["node"], plan["reasons"][names[0]][:-1])

    def test_host_helper_selects_its_readers_without_cargo(self):
        self.assertEqual(self.select(['host/helper.mjs'])['selected'], ['node'])

    def test_old_graph_preserves_removed_dependency(self):
        head = impact.add_metadata(impact.Graph(self.root), cargo_document(self.root,
            {'leaf': [], 'middle': [], 'app': ['middle']}))
        old = self.graph
        self.graph = head
        plan = self.select(['leaf/src/lib.rs'], old_graph=old)
        self.assertEqual(plan['selected'], ['app', 'leaf', 'middle'])

    def test_deleted_fixture_remains_in_old_inventory(self):
        old = [*self.tasks, task('proof', inputs=['leaf/tests/removed.hex'], suite='proof')]
        current = [*self.tasks, task('proof', inputs=['leaf/tests/new.hex'], suite='proof')]
        self.default.add('proof')
        plan = self.select(['leaf/tests/removed.hex'], tasks=current, old_tasks=old)
        self.assertIn('proof', plan['selected'])

    def test_task_impact_goes_reverse_then_prerequisites_go_forward(self):
        tasks = [task('prepare', inputs=['generator/**']),
                 task('first', dependencies=['prepare']), task('second', dependencies=['first']),
                 task('other', inputs=['other/**'])]
        self.default = {'first', 'second', 'other'}
        plan = self.select(['generator/code.py'], tasks=tasks)
        self.assertEqual(plan['selected'], ['first', 'prepare', 'second'])
        self.assertIn('prerequisite changed: prepare', plan['reasons']['first'])

    def test_old_prerequisite_edges_still_select_surviving_consumers(self):
        old = [task('prepare', inputs=['generator/**']), task('first', dependencies=['prepare'])]
        current = [task('first')]
        self.default = {'first'}
        plan = self.select(['generator/code.py'], tasks=current, old_tasks=old)
        self.assertEqual(plan['selected'], ['first'])
        self.assertEqual(plan['removedTasks'], ['prepare'])

    def test_unknown_source_broadens_only_default_not_optional_campaigns(self):
        plan = self.select(['unclassified/source.py'])
        self.assertEqual(set(plan['selected']), self.default)
        self.assertTrue(plan['fallbacks'])
        self.assertNotIn('optional', plan['selected'])

    def test_static_observation_cannot_hide_unknown_functional_ownership(self):
        tasks = [*self.tasks, task('static:layout', suite='static', inputs=['support/**'])]
        self.default.add('static:layout')
        plan = self.select(['support/compiler.rs'], tasks=tasks)
        self.assertEqual(set(plan['selected']), self.default)
        self.assertIn('unknown functional owner: support/compiler.rs', plan['fallbacks'])

    def test_readme_source_suffix_is_not_ignored(self):
        self.assertFalse(impact.prose('README.rs'))
        self.assertFalse(impact.prose('LICENSE.json'))
        self.assertEqual(set(self.select(['README.rs'])['selected']), self.default)

    def test_missing_old_descriptions_broadens_functional_changes(self):
        plan = impact.select_changes(self.root, self.tasks, self.graph, changed_paths=['leaf/src/lib.rs'],
                                     default_ids=self.default)
        self.assertEqual(set(plan['selected']), self.default)
        self.assertIn('base input/graph description unavailable', plan['fallbacks'])

    def test_readme_and_known_docs_skip_native_even_under_broad_directory_input(self):
        tasks = [*self.tasks, task('reader', inputs=['leaf/**'])]
        self.default.add('reader')
        plan = self.select(['leaf/README.md', 'docs/testing.md'], tasks=tasks)
        self.assertEqual(plan['selected'], ['static:docs'])

    def test_declared_markdown_premise_and_doctest_are_functional(self):
        tasks = [*self.tasks, task('proof', inputs=['verification/docs/premise.md']),
                 task('doctest', inputs=['leaf/README.md'])]
        self.default.update(['proof', 'doctest'])
        plan = self.select(['verification/docs/premise.md', 'leaf/README.md'], tasks=tasks)
        self.assertEqual(plan['selected'], ['doctest', 'proof', 'static:docs'])

    def test_runtime_markdown_input_propagates_through_diamond_to_benchmark(self):
        graph = impact.add_metadata(impact.Graph(self.root), cargo_document(self.root,
            {"leaf": [], "left": ["leaf"], "right": ["leaf"], "app": ["left", "right"]}))
        tasks = [task('native:leaf', ['leaf'], ['leaf/README.md']),
                 task('native:left', ['left']), task('native:right', ['right']),
                 task('bench:app', ['app']), task('doctest', inputs=['leaf/README.md']),
                 task('static:docs', suite='static')]
        plan = impact.select_changes(self.root, tasks, graph, old_tasks=tasks, old_graph=graph,
                                     changed_paths=['leaf/README.md'])
        self.assertEqual(set(plan['selected']), {t['id'] for t in tasks})
        self.assertIn('leaf/README.md -> app/Cargo.toml', plan['reasons']['bench:app'])
        self.assertEqual(plan['fallbacks'], [])

    def test_pure_doctest_markdown_has_no_product_reverse_impact(self):
        tasks = [*self.tasks, task('doctest', inputs=['leaf/README.md'])]
        self.default.add('doctest')
        plan = self.select(['leaf/README.md'], tasks=tasks)
        self.assertEqual(plan['selected'], ['doctest', 'static:docs'])
        self.assertEqual(plan['fallbacks'], [])

    def test_broad_owner_prose_pattern_does_not_become_a_product_input(self):
        tasks = [*self.tasks, task('reader', ['leaf'], inputs=['leaf/**'])]
        self.default.add('reader')
        self.assertEqual(self.select(['leaf/README.md'], tasks=tasks)['selected'], ['static:docs'])

    def test_external_nontext_library_input_also_propagates_to_consumers(self):
        tasks = [task('leaf', ['leaf'], inputs=['shared/format.inc']), *self.tasks[1:]]
        plan = self.select(['shared/format.inc'], tasks=tasks)
        self.assertEqual(plan['selected'], ['app', 'leaf', 'middle'])
        self.assertEqual(plan['fallbacks'], [])

    def test_deleted_external_markdown_input_uses_its_old_package_attachment(self):
        old = [task('leaf', ['leaf'], inputs=['docs/format.md']), *self.tasks[1:]]
        plan = self.select(['docs/format.md'], old_tasks=old)
        self.assertEqual(plan['selected'], ['app', 'leaf', 'middle', 'static:docs'])
        self.assertEqual(plan['fallbacks'], [])

    def test_unclassified_text_and_hex_are_not_ignored(self):
        self.assertEqual(self.select(['leaf/tests/vector.txt'])['selected'], ['app', 'leaf', 'middle'])
        self.assertEqual(self.select(['leaf/tests/seed.hex'])['selected'], ['app', 'leaf', 'middle'])
        self.assertEqual(set(self.select(['mystery/fixture.md'])['selected']), self.default)

    def test_historical_research_is_skipped_unless_a_reader_declares_it(self):
        self.assertEqual(self.select(['research/archive/source.rs'])['selected'], ['static:docs'])
        tasks = [*self.tasks, task('proof', inputs=['research/fixture.rs'])]
        self.default.add('proof')
        self.assertIn('proof', self.select(['research/fixture.rs'], tasks=tasks)['selected'])

    def test_shared_registry_change_selects_complete_default(self):
        self.assertEqual(set(self.select(['tools/tests.toml'])['selected']), self.default)

    def test_shared_build_changes_cannot_be_hidden_by_broad_tooling_readers(self):
        tasks = [*self.tasks, task('tool-check', inputs=['tools/**', 'cdk-rsx/tools/**'])]
        self.default.add('tool-check')
        for path in ('tools/env.sh', 'tools/new-shared-builder.py',
                     'cdk-rsx/tools/build-app.py', 'cdk-rsx/tools/env.sh',
                     'cdk-rsx/tools/wasm-retain/env.sh'):
            with self.subTest(path=path):
                plan = self.select([path], tasks=tasks)
                self.assertEqual(set(plan['selected']), self.default)
                self.assertIn('shared tooling/build/environment/workflow changed', plan['fallbacks'])

    def test_shared_tooling_readme_does_not_force_rust(self):
        self.assertEqual(self.select(['tools/README.md'])['selected'], ['static:docs'])

    def test_workspace_manifest_and_lock_changes_select_all_members(self):
        for path in ('Cargo.toml', 'Cargo.lock', '.cargo/config.toml', 'rust-toolchain.toml'):
            self.assertEqual(self.select([path])['selected'], ['app', 'leaf', 'middle'])

    def test_missing_package_and_prerequisite_are_not_silently_ignored(self):
        self.default = {'bad'}
        with self.assertRaisesRegex(impact.PlanningError, 'Unknown Cargo'):
            self.select(['leaf/src/lib.rs'], tasks=[task('bad', ['no-such-package'])])
        with self.assertRaisesRegex(impact.PlanningError, 'Unknown prerequisite'):
            self.select(['host/script.py'], tasks=[task('bad', inputs=['host/**'], dependencies=['missing'])])

    def test_virtual_workspace_attachment_selects_its_member_consumers(self):
        tasks = [*self.tasks, task('whole-workspace', ['Cargo.toml'])]
        self.default.add('whole-workspace')
        self.assertIn('whole-workspace', self.select(['leaf/src/lib.rs'], tasks=tasks)['selected'])

    def test_registration_rejects_missing_inputs_and_cycles_before_changes(self):
        with self.assertRaisesRegex(impact.PlanningError, 'Missing task input root'):
            impact.validate_tasks(self.root, [task('bad', inputs=['missing/**'])], self.graph)
        for name in ('leaf', 'middle', 'app'):
            (self.root / name).mkdir()
        with self.assertRaisesRegex(impact.PlanningError, 'Cyclic'):
            impact.validate_tasks(self.root, [task('one', dependencies=['two']),
                                             task('two', dependencies=['one'])], self.graph)
        with self.assertRaisesRegex(impact.PlanningError, 'Unknown Cargo'):
            impact.validate_tasks(self.root, [task('bad', ['missing'])], self.graph)
        impact.validate_tasks(self.root, [task('valid', ['leaf'], inputs=['leaf/**/*.rs'])], self.graph)

    def test_inputs_cannot_escape_checkout(self):
        self.default = {'bad'}
        with self.assertRaisesRegex(impact.PlanningError, 'repository-relative'):
            self.select(['host/file.py'], tasks=[task('bad', inputs=['../outside/**'])])


class ProsePreclassificationTests(unittest.TestCase):
    def setUp(self):
        self.tasks = [task('static:docs', inputs=['**/*.md'], suite='static'),
                      task('tooling', inputs=['tools/**'])]

    def prose_only(self, paths, tasks=None, old_tasks=None):
        current = self.tasks if tasks is None else tasks
        return impact.prose_only(paths, current, current if old_tasks is None else old_tasks)

    def test_root_readme_shared_docs_and_unread_research_need_no_cargo(self):
        self.assertTrue(self.prose_only(['README.md', 'AGENTS.md', 'docs/testing.md',
                                         'tools/README.md', 'research/archive/findings.md']))
        self.assertTrue(self.prose_only([]))

    def test_unclassified_text_source_and_native_owner_docs_remain_conservative(self):
        for path in ('unknown/note.md', 'tools/env.sh', 'verification/docs/premise.md',
                     'cdk-rsx/crates/leaf/README.md', 'benches/rrt/README.md',
                     'tests/README.md', 'tests/fuzz/seeds/vector.hex'):
            with self.subTest(path=path):
                self.assertFalse(self.prose_only([path]))

    def test_current_and_deleted_functional_markdown_inputs_prevent_shortcut(self):
        proof = task('proof', inputs=['docs/premise.md'])
        for current, old in (([*self.tasks, proof], self.tasks),
                             (self.tasks, [*self.tasks, proof])):
            self.assertFalse(self.prose_only(['docs/premise.md'], tasks=current, old_tasks=old))

    def test_research_reader_prevents_shortcut_even_for_nontext(self):
        tasks = [*self.tasks, task('proof', inputs=['research/fixture.rs'])]
        self.assertFalse(self.prose_only(['research/fixture.rs'], tasks=tasks))

    def test_missing_base_description_does_not_assume_inputs_absent(self):
        self.assertFalse(impact.prose_only(['README.md'], self.tasks))


class GitChangesTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.git('init', '--quiet')
        self.git('config', 'user.name', 'Impact Test')
        self.git('config', 'user.email', 'impact@example.invalid')
        (self.root / '.gitignore').write_text('/ignored/\n')
        (self.root / 'base.txt').write_text('base')
        self.git('add', '.')
        self.git('commit', '--quiet', '-m', 'base')
        self.base = self.git('rev-parse', 'HEAD').strip()

    def git(self, *args):
        return subprocess.check_output(['git', *args], cwd=self.root, text=True, stderr=subprocess.PIPE)

    def test_merge_base_and_all_dirty_forms_include_both_rename_paths(self):
        self.git('mv', 'base.txt', 'renamed space.txt')
        (self.root / 'untracked.txt').write_text('new')
        (self.root / '.gitignore').write_text('/ignored/\n# modified')
        (self.root / 'ignored').mkdir()
        (self.root / 'ignored/private.py').write_text('ignored')
        base, head, names = impact.change_paths(self.root, self.base)
        self.assertEqual(base, self.base)
        self.assertEqual(head, self.base)
        self.assertEqual(names, ['.gitignore', 'base.txt', 'renamed space.txt', 'untracked.txt'])

    def test_snapshot_rejects_links_outside_its_source_tree(self):
        (self.root / 'outside').symlink_to('/etc')
        self.git('add', 'outside')
        self.git('commit', '--quiet', '-m', 'unsafe source link')
        revision = self.git('rev-parse', 'HEAD').strip()
        with self.assertRaisesRegex(impact.PlanningError, 'safe base source'):
            with impact.snapshot(self.root, revision):
                self.fail('unsafe link admitted')

    def test_snapshot_has_base_files_and_private_base_git_index(self):
        (self.root / 'base.txt').unlink()
        (self.root / 'new.txt').write_text('new')
        self.git('add', '.')
        self.git('commit', '--quiet', '-m', 'next')
        with impact.snapshot(self.root, self.base) as frozen:
            self.assertEqual((frozen / 'base.txt').read_text(), 'base')
            self.assertFalse((frozen / 'new.txt').exists())
            names = subprocess.check_output(['git', 'ls-files'], cwd=frozen, text=True).splitlines()
            self.assertEqual(names, ['.gitignore', 'base.txt'])
            self.assertEqual(subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=frozen, text=True).strip(), self.base)
            location = frozen
        self.assertFalse(location.exists())
        self.assertNotEqual(self.git('rev-parse', 'HEAD').strip(), self.base)


if __name__ == '__main__':
    unittest.main()
