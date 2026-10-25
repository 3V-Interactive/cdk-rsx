"""Safety and geometry tests for the current three-policy allocator only."""
import random
import unittest
from unittest.mock import patch

from model import Allocator, Execution, HostRanges, ModelError, PageSets, Parameters, Segment, region_range, replay
from policies import POLICIES

END = {'kind': 'end'}


def begin(name='e', canister=0, measure=True):
    return {'kind': 'begin', 'canister': canister, 'execution': name, 'measure': measure}


def alloc(identity='x', size=128, **changes):
    return {'kind': 'alloc', 'id': identity, 'size': size, 'owner': 'engine', 'collection': 'states',
            'role': 'state', 'lifetime': 'root', 'arena': 'retained', 'pool': 'shared', **changes}


def population(prefix='nodes:', count=40, size=128, **changes):
    event = alloc(size=size, **changes)
    del event['id']
    return {**event, 'kind': 'populate', 'id_prefix': prefix, 'count': count}


class PageTests(unittest.TestCase):
    def test_absolute_crossings_and_zero_ranges(self):
        self.assertEqual(list(region_range(65535, 2, 65536)), [0, 1])
        self.assertEqual(list(region_range(4095, 2, 4096)), [0, 1])
        self.assertEqual(list(region_range(65536, 65536, 65536)), [1])
        self.assertEqual(list(region_range(65536, 0, 65536)), [])

    def test_write_before_read_and_repeat_dedup(self):
        pages = PageSets()
        pages.touch(17, 8, True, 65536)
        self.assertEqual(pages.counts(), {'read': 0, 'access': 1, 'dirty': 1})
        for _ in range(3):
            pages.touch(17, 8, False, 65536)
            pages.touch(17, 8, True, 65536)
        self.assertEqual(pages.counts(), {'read': 1, 'access': 1, 'dirty': 1})

    def test_multiregion_write(self):
        pages = PageSets()
        pages.touch(65530, 2 * 65536, True, 65536)
        self.assertEqual(pages.counts(), {'read': 0, 'access': 3, 'dirty': 3})


class ExecutionTests(unittest.TestCase):
    def test_every_entry_resets_and_internal_work_does_not(self):
        trace = [begin('setup', measure=False), alloc(), END]
        for phase in ('ingress', 'timer', 'heartbeat', 'self-call', 'reply', 'reject', 'cleanup'):
            trace += [{**begin(phase), 'phase': phase}, {'kind': 'read', 'id': 'x', 'size': 1},
                      {'kind': 'work', 'name': 'internal_call'}, {'kind': 'work', 'name': 'dts_continuation'},
                      {'kind': 'read', 'id': 'x', 'size': 1}, {'kind': 'write', 'id': 'x', 'size': 1}, END]
        result = replay(trace)
        self.assertEqual([r['modeled_heap_page_charge'] for r in result['executions']], [160000] * 7)
        self.assertEqual(result['summary']['setup_executions'], 1)
        self.assertEqual(result['summary']['counters'].get('allocations', 0), 0)

    def test_scope_and_closed_schema_reject_unsupported_annotations(self):
        for key, value in (('api', 'query'), ('memory', 'stable'), ('slice', 1)):
            with self.subTest(key=key), self.assertRaises(ModelError):
                replay([{**begin(), key: value}, END])
        for canister in ('0', True, -1, 0.0):
            with self.subTest(canister=canister), self.assertRaises(ModelError):
                replay([begin(canister=canister), END])
        for event in ({**END, 'status': 'trap'}, {'kind': 'write', 'id': 'x', 'size': 1, 'memory': 'stable'}):
            with self.assertRaises(ModelError):
                replay([begin(), alloc(), event, END])

    def test_canister_local_ids_and_addresses(self):
        trace = []
        for canister in (0, 1):
            trace += [begin('setup', canister, False), alloc(), END, begin('read', canister), {'kind': 'read', 'id': 'x', 'size': 1}, END]
        result = replay(trace)
        self.assertEqual(result['summary']['pages']['65536']['access'], 2)
        self.assertEqual(result['summary']['memory']['live_payload_bytes'], 256)
        self.assertEqual(result['canisters']['0']['arenas'], result['canisters']['1']['arenas'])
        with self.assertRaises(ModelError):
            replay(trace + [begin('unknown', 2), {'kind': 'read', 'id': 'x', 'size': 1}, END])

    def test_hard_lifecycle_extents_share_one_tracker_and_survive_entries(self):
        trace = [begin('setup', measure=False), alloc('kept'), alloc('scratch', arena='transient'), END,
                 begin('both'), {'kind': 'read', 'id': 'kept', 'size': 1}, {'kind': 'write', 'id': 'scratch', 'size': 1}, END,
                 begin('later'), {'kind': 'read', 'id': 'scratch', 'size': 1}, END]
        result = replay(trace)
        self.assertEqual(result['executions'][0]['pages']['65536'], {'read': 1, 'access': 2, 'dirty': 1})
        self.assertEqual(result['executions'][1]['modeled_heap_page_charge'], 80000)
        arenas = result['canisters']['0']['arenas']
        self.assertLess(arenas['transient']['backing_end_address'], arenas['retained']['base'])
        self.assertGreater(result['canisters']['0']['unreserved_address_gap_bytes'], 0)
        self.assertEqual(result['canisters']['0']['wasm_logical_size_bytes'], result['canisters']['0']['heap_logical_growth_bytes'] + Parameters().transient_base)

    def test_zero_ranges_and_work_have_no_hidden_accesses(self):
        result = replay([begin('setup', measure=False), alloc(size=0), END, begin(),
                         {'kind': 'read', 'id': 'x', 'size': 0}, {'kind': 'write', 'id': 'x', 'size': 0},
                         {'kind': 'work', 'name': 'steps', 'count': 7}, END])
        self.assertEqual(result['summary']['modeled_heap_page_charge'], 0)
        self.assertEqual(result['measured_work'], {'steps': 7})

    def test_copy_has_explicit_source_destination_and_byte_count(self):
        trace = [begin('setup', measure=False), alloc('a'), alloc('b', arena='transient'), END,
                 begin(), {'kind': 'copy', 'src': 'a', 'dst': 'b', 'size': 100}, END]
        result = replay(trace)
        self.assertEqual(result['summary']['pages']['65536'], {'read': 1, 'access': 2, 'dirty': 1})
        self.assertEqual(result['summary']['counters']['copied_bytes'], 100)

    def test_unknown_old_policies_and_missing_new_labels_are_rejected(self):
        self.assertEqual(set(POLICIES), {'dense', 'segmented', 'hybrid'})
        for name in ('aligned', 'role', 'shared-packed', 'shared-compact', 'shared-segmented'):
            with self.assertRaises(ValueError):
                replay([], name)
        for field in ('arena', 'pool'):
            event = alloc()
            del event[field]
            with self.assertRaises(ModelError):
                replay([begin(), event, END])

    def test_malformed_traces_fail(self):
        cases = [[alloc()], [begin(), begin('nested')], [begin(), alloc(), alloc(), END],
                 [begin()], [begin(), END, begin(), END],
                 [begin(), alloc(), {'kind': 'free', 'id': 'x'}, {'kind': 'read', 'id': 'x', 'size': 1}, END],
                 [begin(), alloc(size=7), {'kind': 'read', 'id': 'x', 'offset': 7, 'size': 1}, END],
                 [begin(), alloc(size=-1), END], [begin(), alloc(pool='ledger-leaf'), END],
                 [begin(), {**alloc(), 'cohort': 'obsolete'}, END]]
        for trace in cases:
            with self.subTest(trace=trace), self.assertRaises(ModelError):
                replay(trace)


class AllocatorTests(unittest.TestCase):
    def test_geometry_only_controls_share_matching_capacity_lists(self):
        for name in POLICIES:
            a = Allocator(POLICIES[name], Parameters())
            ex = Execution(begin())
            x = a.allocate(alloc('x', pool='tree'), ex)
            y = a.allocate(alloc('y', pool='shared'), ex)
            if name in ('dense', 'segmented'):
                self.assertEqual(x.descriptor, y.descriptor)
            else:
                self.assertNotEqual(x.descriptor, y.descriptor)
            for arena in a.arenas.values():
                for segment in arena.segments.values():
                    if segment.capacity >= 65536:
                        self.assertEqual(segment.address % 65536, 0)

    def test_initialization_and_metadata_union(self):
        result = replay([begin(), alloc(size=17), END])
        counters = result['summary']['counters']
        self.assertEqual(counters['payload_initialized_bytes'], 17)
        metadata = result['summary']['attribution']['metadata']['65536']
        init = result['summary']['attribution']['initialization']['65536']
        self.assertLess(result['summary']['pages']['65536']['access'], metadata['access'] + init['access'])
        none = replay([begin(), alloc(size=17), END], parameters={'initialization': 'none'})
        self.assertNotIn('payload_initialized_bytes', none['summary']['counters'])

    def test_direct_payload_access_needs_no_allocator_lookup(self):
        result = replay([begin('setup', measure=False), alloc(), END, begin(), {'kind': 'read', 'id': 'x', 'size': 8}, END])
        self.assertNotIn('metadata', result['summary']['attribution'])

    def test_nonfull_free_reads_persisted_directory_root_pointer(self):
        a = Allocator(POLICIES['segmented'], Parameters(arena_offset=61440))
        setup = Execution(begin('setup', measure=False))
        for i in range(10):
            a.allocate(alloc(str(i)), setup)
        ex = Execution(begin('free'))
        a.free('3', ex)
        root = a.arenas['retained'].control + 32
        self.assertIn(root // 65536, ex.categories['metadata'][65536].read)

    def test_empty_reuse_stays_in_lifecycle_extent_and_pins_neighbour(self):
        a = Allocator(POLICIES['hybrid'], Parameters())
        ex = Execution(begin())
        x = a.allocate(alloc('x'), ex)
        y = a.allocate(alloc('y'), ex)
        address = y.address
        a.free('x', ex)
        z = a.allocate(alloc('z'), ex)
        self.assertEqual(x.address, z.address)
        self.assertEqual(a.get('y').address, address)
        a.free('z', ex)
        a.free('y', ex)
        before = a.memory()['reserved_capacity_bytes']
        a.allocate(alloc('t', arena='transient'), ex)
        self.assertGreater(a.memory()['reserved_capacity_bytes'], before)
        a.assert_no_overlap()

    def test_transient_overlap_rejected_before_free(self):
        original, calls, consumed = Segment.take, 0, []
        def bad(segment):
            nonlocal calls
            result = original(segment)
            calls += 1
            return 0 if calls == 2 else result
        def trace():
            for event in [begin(), alloc('a'), alloc('b'), {'kind': 'free', 'id': 'a'}, {'kind': 'free', 'id': 'b'}, END]:
                consumed.append(event['kind'])
                yield event
        with patch.object(Segment, 'take', bad), self.assertRaisesRegex(ModelError, 'overlapping'):
            replay(trace())
        self.assertNotIn('free', consumed)

    def test_host_object_and_segment_corruption_rejected(self):
        for target in ('object', 'segment'):
            a = Allocator(POLICIES['segmented'], Parameters())
            ex = Execution(begin())
            x = a.allocate(alloc(), ex)
            if target == 'object':
                x.address += 8
            else:
                a.arenas['retained'].segments[x.descriptor].live = 0
            with self.subTest(target=target), self.assertRaises(ModelError):
                a.free('x', ex)

    def test_free_link_storage_is_reusable_not_extra_reservation(self):
        a = Allocator(POLICIES['dense'], Parameters())
        ex = Execution(begin())
        for i in range(200):
            a.allocate(alloc(str(i)), ex)
        reserved = a.memory()['reserved_capacity_bytes']
        for i in range(199):
            a.free(str(i), ex)
        memory = a.memory()
        self.assertEqual(memory['active_free_slot_link_records'], 199)
        self.assertEqual(memory['active_free_slot_link_bytes'], 199 * 8)
        self.assertEqual(memory['active_free_slot_header_bytes'], 199 * 16)
        self.assertEqual(memory['reserved_capacity_bytes'], reserved)
        a.free('199', ex)
        self.assertEqual(a.memory()['active_free_slot_link_records'], 0)
        a.allocate(alloc('new'), ex)
        self.assertEqual(a.memory()['reserved_capacity_bytes'], reserved)

    def test_state_and_work_equal_across_current_policies_under_churn(self):
        rng, live, trace = random.Random(3), [], [begin()]
        for i in range(300):
            if live and rng.randrange(3) == 0:
                identity = live.pop(rng.randrange(len(live)))
                trace.append({'kind': 'free', 'id': identity})
            else:
                identity = f'x{i}'
                live.append(identity)
                trace += [alloc(identity, rng.choice([0, 128, 4032, 70000]), pool=rng.choice(['shared', 'tree']), arena=rng.choice(['retained', 'transient'])), {'kind': 'write', 'id': identity, 'size': 0}]
        trace += [{'kind': 'work', 'name': 'done', 'count': 300}, END]
        results = [replay(trace, name) for name in POLICIES]
        for field in ('trace_digest', 'logical_final_state_digest', 'events', 'work'):
            self.assertTrue(all(r[field] == results[0][field] for r in results), field)


class PopulationTests(unittest.TestCase):
    def test_cross_class_empty_reuse_population_matches_materialized(self):
        for name in POLICIES:
            for old_size, size, pool in ((4032, 128, 'shared'), (128, 4032, 'shared'),
                                         (1000, 128, 'shared'), (128, 1000, 'shared'),
                                         (4032, 128, 'tree'), (128, 4032, 'tree')):
                setup = [begin('setup', measure=False), alloc('old', old_size, pool=pool),
                         {'kind': 'free', 'id': 'old'}]
                suffix = [END, begin('read'), {'kind': 'read', 'id': 'cold:0', 'size': 8},
                          {'kind': 'write', 'id': 'cold:0', 'size': 8},
                          {'kind': 'copy', 'src': 'cold:0', 'dst': 'cold:1', 'size': 8},
                          {'kind': 'free', 'id': 'cold:0'}, alloc('replacement', size, pool=pool),
                          {'kind': 'read', 'id': 'cold:1', 'size': 8}, END]
                sparse = replay([*setup, population('cold:', 2, size, pool=pool), *suffix], name)
                explicit = replay([*setup, *(alloc(f'cold:{i}', size, pool=pool) for i in range(2)), *suffix], name)
                with self.subTest(policy=name, old_size=old_size, size=size, pool=pool):
                    for field in ('logical_final_state_digest', 'payload_placement_digest', 'executions'):
                        self.assertEqual(sparse[field], explicit[field], field)
                    for field in ('live_payload_bytes', 'live_slot_capacity_bytes', 'occupied_slot_regions_64k',
                                  'reserved_capacity_bytes', 'metadata_descriptor_rows', 'allocator_control_bytes_used'):
                        self.assertEqual(sparse['summary']['memory'][field], explicit['summary']['memory'][field], field)

    def test_partial_populations_and_mutations_match_materialized(self):
        sparse_setup = [alloc('prefix'), population('a:', 19), alloc('control', 400), population('b:', 37)]
        explicit = []
        for event in sparse_setup:
            if event['kind'] != 'populate':
                explicit.append(event)
            else:
                for i in range(event['count']):
                    explicit.append({k: v for k, v in {**event, 'kind': 'alloc', 'id': event['id_prefix'] + str(i)}.items() if k not in ('id_prefix', 'count')})
        suffix = [END, begin('later'), {'kind': 'write', 'id': 'a:3', 'size': 8},
                  {'kind': 'copy', 'src': 'a:3', 'dst': 'b:9', 'size': 8}, {'kind': 'free', 'id': 'a:0'}, alloc('replacement'), END]
        for name in POLICIES:
            a = replay([begin('setup', measure=False), *sparse_setup, *suffix], name)
            b = replay([begin('setup', measure=False), *explicit, *suffix], name)
            for field in ('logical_final_state_digest', 'payload_placement_digest', 'executions'):
                self.assertEqual(a[field], b[field], (name, field))
            for field in ('live_payload_bytes', 'live_slot_capacity_bytes', 'occupied_slot_regions_64k', 'reserved_capacity_bytes', 'metadata_descriptor_rows', 'allocator_control_bytes_used'):
                self.assertEqual(a['summary']['memory'][field], b['summary']['memory'][field], (name, field))

    def test_cold_population_protected_before_materialization(self):
        a = Allocator(POLICIES['segmented'], Parameters())
        setup = Execution(begin('setup', measure=False))
        a.populate(population(count=50), setup)
        self.assertEqual(a.memory()['materialized_objects'], 0)
        with self.assertRaises(ModelError):
            a.allocate(alloc('nodes:7'), setup)
        with self.assertRaises(ModelError):
            a.get('nodes:07')
        before = a.memory()['reserved_capacity_bytes']
        address = a.get('nodes:7').address
        self.assertEqual(a.memory()['reserved_capacity_bytes'], before)
        a.free('nodes:7', Execution(begin('free')))
        self.assertGreater(a.memory()['occupied_slot_regions_64k'], 0)
        replacement = a.allocate(alloc('new'), Execution(begin('replace')))
        self.assertEqual(replacement.address, address)
        with self.assertRaises(ModelError):
            a.get('nodes:7')
        self.assertEqual(a.get('nodes:8').size, 128)
        a.assert_no_overlap()

    def test_population_zero_invalid_scope_and_duplicate_prefix(self):
        result = replay([begin('setup', measure=False), population(count=0), END])
        self.assertEqual(result['summary']['memory']['reserved_capacity_bytes'], 0)
        for trace in ([begin(), population(), END],
                      [begin('setup', measure=False), population(), population(), END],
                      [begin('setup', measure=False), alloc('nodes:2'), population(), END]):
            with self.assertRaises(ModelError):
                replay(trace)

    def test_descriptor_leaf_and_pointer_pages_grow_without_fixed_bank(self):
        count = 16 * 128 * 512
        a = Allocator(POLICIES['segmented'], Parameters())
        setup = Execution(begin('setup', measure=False))
        a.populate(population(count=count), setup)
        arena = a.arenas['retained']
        self.assertEqual(arena.number, 65536)
        self.assertEqual(len(arena.table.leaves), 512)
        before = a.memory()['metadata_reserved_bytes']
        ex = Execution(begin('grow'))
        a.allocate(alloc('next'), ex)
        self.assertEqual(len(arena.table.leaves), 513)
        self.assertEqual(len(arena.table.nodes), 2)
        self.assertEqual(a.memory()['metadata_reserved_bytes'] - before, 8192)
        self.assertGreater(ex.counters['metadata_initialized_bytes'], 32)
        self.assertLess(a.memory()['materialized_objects'], 10)

    def test_slot_population_header_initialization_is_nominal_setup_only(self):
        result = replay([begin('setup', measure=False), population(count=1000), END, begin(), {'kind': 'read', 'id': 'nodes:999', 'size': 8}, END], 'hybrid')
        self.assertEqual(result['summary']['setup_counters']['allocations'], 1000)
        self.assertEqual(result['summary']['setup_counters']['payload_initialized_bytes'], 128000)
        self.assertGreaterEqual(result['summary']['setup_counters']['metadata_initialized_bytes'], 16000)
        self.assertNotIn('allocations', result['summary']['counters'])
        self.assertEqual(result['summary']['pages']['65536']['access'], 1)


if __name__ == '__main__':
    unittest.main()
