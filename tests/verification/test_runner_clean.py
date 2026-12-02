"""Dirty factory, checkout drift and same-content symlink admission regressions."""
from contextlib import ExitStack, redirect_stdout
from pathlib import Path
import io
import json
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import allocator_refinement
import buddy_acquire
import creusot
import creusot_report
import kani
import slab_allocation
import slab_release
import slab_release_representation


SDK = kani.ROOT / 'cdk-rsx'


class FactoryAdmission(unittest.TestCase):
    def test_dirty_factory_is_refused_before_tool_work_in_every_runner(self):
        cases = ((allocator_refinement, (None,), creusot, 'validate_source'),
                 (buddy_acquire, (None,), creusot, 'validate_source'),
                 (slab_allocation, ('slab-allocation', 1), kani.kani_install, 'capture'),
                 (slab_release, ('slab-release', 1), kani.kani_install, 'capture'),
                 (slab_release_representation, (1,), kani.kani_install, 'capture'))
        def git(repo, *args):
            if args == ('rev-parse', 'HEAD'):
                return 'frozen'
            return '' if Path(repo) == SDK else ' M unrelated-source.rs'
        for subject, args, tool, operation in cases:
            host = creusot if subject in (allocator_refinement, buddy_acquire) else kani
            with self.subTest(runner=subject.__name__), \
                 patch.object(host, 'git', side_effect=git), \
                 patch.object(tool, operation) as invoked:
                with self.assertRaisesRegex(RuntimeError, 'clean factory'):
                    subject.run(*args)
                invoked.assert_not_called()

    def test_creusot_postchecks_reject_dirty_factory_head_drift_and_symlinks(self):
        for subject in (allocator_refinement, buddy_acquire):
            for mutation in ('dirty', 'head', 'metadata-link', 'staged-link'):
                with self.subTest(runner=subject.__name__, mutation=mutation), \
                     tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
                    changed = False
                    def git(repo, *args):
                        factory_changed = changed and Path(repo) == kani.ROOT
                        if args == ('rev-parse', 'HEAD'):
                            return 'changed' if factory_changed and mutation == 'head' else 'frozen'
                        return ' M new-source.rs' if factory_changed and mutation == 'dirty' else ''
                    def compile_only(*args, cwd, **kwargs):
                        nonlocal changed
                        changed = True
                        if mutation.endswith('-link'):
                            name = 'inputs.json' if mutation == 'metadata-link' else 'src/buddy.rs'
                            path = cwd / name
                            target = cwd / 'same-content'
                            path.rename(target)
                            path.symlink_to(target)
                        return SimpleNamespace(returncode=0)
                    stack.enter_context(patch.object(creusot, 'TEMP', Path(directory)))
                    stack.enter_context(redirect_stdout(io.StringIO()))
                    stack.enter_context(patch.object(creusot, 'validate_source'))
                    stack.enter_context(patch.object(creusot, 'validate_binaries', return_value={}))
                    stack.enter_context(patch.object(creusot, 'git', side_effect=git))
                    stack.enter_context(patch.object(creusot, 'environment', return_value={}))
                    for bridge in (allocator_refinement.buddy_numeric,
                                   allocator_refinement.buddy_clear_bridge,
                                   allocator_refinement.buddy_steps_bridge):
                        stack.enter_context(patch.object(bridge, 'audit'))
                    stack.enter_context(patch.object(subject.subprocess, 'run', side_effect=compile_only))
                    inventory = stack.enter_context(patch.object(creusot_report, 'goal_inventory'))
                    expected = 'factory changed' if mutation == 'dirty' else 'checkout changed' if mutation == 'head' else 'missing or symlinked'
                    with self.assertRaisesRegex(RuntimeError, expected):
                        subject.run(None, translate_only=True)
                    inventory.assert_not_called()

    def test_slab_postchecks_refuse_dirty_factory_and_head_drift(self):
        for subject, proof in ((slab_allocation, 'slab_allocation.rs'),
                               (slab_release, 'slab_release.rs')):
            for mutation in ('dirty', 'head'):
                with self.subTest(runner=subject.__name__, mutation=mutation), \
                     tempfile.TemporaryDirectory() as directory:
                    output = Path(directory)
                    original, tail, _, staged = subject.stage(output, proof)
                    identities = {'factory': 'factory', 'sdk': 'sdk', 'staged': staged}
                    (output / 'inputs.json').write_text(json.dumps(identities))
                    digest = kani.sha(output / 'inputs.json')
                    changed = False
                    def git(repo, *args):
                        sdk = Path(repo) == SDK
                        if args == ('rev-parse', 'HEAD'):
                            return 'changed' if changed and mutation == 'head' and not sdk else 'sdk' if sdk else 'factory'
                        return ' M new-source.rs' if changed and mutation == 'dirty' and not sdk else ''
                    with patch.object(kani, 'git', side_effect=git), patch.object(kani.kani_install, 'verify'):
                        subject.verify_inputs(output, {}, identities, digest, original, tail, {})
                        changed = True
                        with self.assertRaisesRegex(RuntimeError, 'checkout identity changed'):
                            subject.verify_inputs(output, {}, identities, digest, original, tail, {})

    def test_experimental_representation_rechecks_factory_before_consumption(self):
        subject = slab_release_representation
        for mutation in ('dirty', 'head'):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as directory:
                changed = False
                def git(repo, *args):
                    sdk = Path(repo) == SDK
                    if args == ('rev-parse', 'HEAD'):
                        return 'changed' if changed and mutation == 'head' and not sdk else 'sdk' if sdk else 'factory'
                    return ' M new-source.rs' if changed and mutation == 'dirty' and not sdk else ''
                def compile_only(*args, **kwargs):
                    nonlocal changed
                    changed = True
                    return SimpleNamespace(returncode=0)
                with patch.object(kani, 'TEMP', Path(directory)), \
                     redirect_stdout(io.StringIO()), \
                     patch.object(kani, 'git', side_effect=git), \
                     patch.object(kani, 'environment', return_value={}), \
                     patch.object(kani.kani_install, 'capture', return_value={}), \
                     patch.object(subject.subprocess, 'run', side_effect=compile_only), \
                     patch.object(subject, 'validate') as consume, \
                     patch.object(subject, 'native') as native:
                    with self.assertRaisesRegex(RuntimeError, 'checkout identity changed'):
                        subject.run(1)
                    consume.assert_not_called()
                    native.assert_not_called()

    def test_initial_checkout_is_frozen_before_tool_authentication(self):
        cases = ((allocator_refinement, (None,), creusot, 'validate_binaries'),
                 (buddy_acquire, (None,), creusot, 'validate_binaries'),
                 (slab_allocation, ('slab-allocation', 1), kani.kani_install, 'capture'),
                 (slab_release, ('slab-release', 1), kani.kani_install, 'capture'),
                 (slab_release_representation, (1,), kani.kani_install, 'capture'))
        for subject, args, tool, authentication in cases:
            host = creusot if subject in (allocator_refinement, buddy_acquire) else kani
            with self.subTest(runner=subject.__name__), tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
                changed = False
                def git(repo, *args):
                    if args == ('rev-parse', 'HEAD'):
                        return 'changed' if changed and Path(repo) == kani.ROOT else 'frozen'
                    return ''
                def authenticate(*args, **kwargs):
                    nonlocal changed
                    changed = True
                    return {}
                stack.enter_context(redirect_stdout(io.StringIO()))
                stack.enter_context(patch.object(host, 'TEMP', Path(directory)))
                stack.enter_context(patch.object(host, 'git', side_effect=git))
                stack.enter_context(patch.object(host, 'environment', return_value={}))
                stack.enter_context(patch.object(tool, authentication, side_effect=authenticate))
                stack.enter_context(patch.object(subject.subprocess, 'run', return_value=SimpleNamespace(returncode=0)))
                if host is creusot:
                    stack.enter_context(patch.object(creusot, 'validate_source'))
                    for bridge in (allocator_refinement.buddy_numeric,
                                   allocator_refinement.buddy_clear_bridge,
                                   allocator_refinement.buddy_steps_bridge):
                        stack.enter_context(patch.object(bridge, 'audit'))
                    consume = stack.enter_context(patch.object(creusot_report, 'goal_inventory'))
                else:
                    consume = stack.enter_context(patch.object(kani, 'validate_run'))
                with self.assertRaisesRegex(RuntimeError, 'checkout (?:identity )?changed'):
                    subject.run(*args)
                consume.assert_not_called()


if __name__ == '__main__':
    unittest.main()
