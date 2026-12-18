"""Correspondence checks for the shared Store and Nyxus retirement trace."""
from unittest.mock import patch
import unittest

from rust_source import complete_item
import nyxus_lifecycle as life


class NyxusLifecycleTests(unittest.TestCase):
    def test_exact_constructor_guards_destructor_and_allocator(self):
        staged = life.sources('reuse')
        self.assertEqual(staged, life.sources('joined'))
        main = staged['main.rs'].decode()
        for source, anchor in (
            (life.STORE.SCOPE, 'pub fn create<M: ModuleMemory>'),
            (life.STORE.SCOPE, 'fn release<M: ModuleMemory>'),
            (life.STORE.BACKEND, 'pub(crate) unsafe fn destroy<M: ModuleMemory>'),
            (life.STORE.BACKEND, 'pub(crate) fn resolve_bound('),
            (life.STORE.LIB, 'impl<M: ModuleMemory> ModuleRef<M>'),
            (life.ALLOCATOR, 'fn allocate(&self, layout: Layout)'),
            (life.ALLOCATOR, 'unsafe fn deallocate(&self, pointer: NonNull<u8>, layout: Layout)'),
        ):
            with self.subTest(anchor=anchor):
                self.assertEqual(main.count(complete_item(source.read_text(), anchor)), 1)
        self.assertIn('use nyxus::Nyxus;', main)
        self.assertNotIn('Global as Nyxus', main)
        self.assertIn('Vec<Slot, std::alloc::Global>', main)
        self.assertEqual(staged['allocation.rs'], life.ALLOCATION.read_bytes())
        self.assertEqual(staged['transient.rs'].count(b'panic!("unexpected span transfer")'), 2)
        for method in ('pub unsafe fn allocate(', 'pub unsafe fn release('):
            self.assertIn(complete_item(life.TRANSIENT.read_text(), method).encode(), staged['transient.rs'])

    def test_controls_mutate_only_the_stated_sdk_operation(self):
        good = life.sources('reuse')
        resolver = complete_item(life.STORE.BACKEND.read_text(), 'pub(crate) fn resolve_bound(').encode()
        changed = resolver.replace(b'slot.generation != id.generation || ', b'')
        self.assertNotEqual(resolver, changed)
        self.assertEqual(life.sources('generation-negative'),
                         {**good, 'main.rs': good['main.rs'].replace(resolver, changed)})
        bad = good['transient.rs'].replace(b'(*slab).free = index as u16;',
                                            b'(*slab).free = (index - 1) as u16;')
        self.assertNotEqual(good['transient.rs'], bad)
        self.assertEqual(life.sources('slot-negative'), {**good, 'transient.rs': bad})
        insert = complete_item(good['main.rs'].decode(), 'pub(crate) fn insert<M: ModuleMemory>').encode()
        mutated = insert.replace(b'.checked_add(1)', b'.checked_add(u64::from(d.free_head == 0))')
        self.assertNotEqual(insert, mutated)
        self.assertEqual(life.sources('reissue-negative'),
                         {**good, 'main.rs': good['main.rs'].replace(insert, mutated)})

    def test_joined_control_keeps_the_real_handoff(self):
        self.assertEqual(life.SUITES['joined'], 'joined')
        self.assertEqual(life.SUITES['reissue-negative'], 'joined')
        body = complete_item((life.PROOFS / 'cases.rs').read_text(), 'fn joined()')
        self.assertEqual(body.count('transient::with_span('), 1)
        self.assertIn('transient::with_span(false,', body)
        self.assertEqual(body.count('directory()'), 1)
        self.assertEqual(body.count('Context::write_frame(&store)'), 2)
        self.assertEqual(body.count('.create(&KEY,'), 2)
        self.assertEqual(body.count('.retire_last()'), 2)
        self.assertNotIn('ModuleRef::<M> {', body)
        self.assertNotIn('store.directory(', body)

    def test_all_inputs_pinned_and_negative_sites_registered(self):
        manifest = life.audit_source()
        captured = life.source_kani.snapshot(life.inputs())
        for path, digest in manifest['products'].items():
            self.assertEqual(captured[path], digest)
        for path, digest in manifest['files'].items():
            self.assertEqual(captured['verification/proofs/' + path], digest)
        for suite, harness in life.SUITES.items():
            items = life.kani.kani_obligations.required(
                life.PREFIX + suite, {harness}, manifest=manifest)[harness]
            self.assertGreaterEqual(sum(o.category == 'assertion' for o in items), 5)
            if harness in {'same_address', 'joined'}:
                self.assertEqual(sum(o.category == 'cover' for o in items), 2)

    def test_sdk_change_fails_before_launch(self):
        original = life.kani.sha
        for path in life.PRODUCTS:
            with self.subTest(product=path), patch.object(
                    life.kani, 'sha', lambda p: '0' * 64 if p == path else original(p)):
                with self.assertRaisesRegex(RuntimeError, 'production source changed'):
                    life.audit_source()
