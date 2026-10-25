"""Heap-only placement study with paid paged metadata and sparse population.

Host interval indexes and logical ID resolution are assurance/trace machinery,
not proposed runtime lookups. All modeled physical accesses use Execution.touch.
"""
from bisect import bisect_left, bisect_right
from collections import Counter, defaultdict
from dataclasses import dataclass, field, asdict
from hashlib import sha256
from math import ceil
import json

from policies import Policy, policy_named, round_up

PAGE_SIZES = (4096, 65_536)
LABELS = ("owner", "collection", "role", "lifetime", "arena", "pool")
EVENT_FIELDS = {
 "begin": frozenset(("kind", "canister", "execution", "phase", "measure", "time")),
 "end": frozenset(("kind",)),
 "alloc": frozenset(("kind", "id", "size", *LABELS)),
 "populate": frozenset(("kind", "id_prefix", "count", "size", *LABELS)),
 "free": frozenset(("kind", "id")),
 "read": frozenset(("kind", "id", "offset", "size")),
 "write": frozenset(("kind", "id", "offset", "size")),
 "copy": frozenset(("kind", "src", "dst", "src_offset", "dst_offset", "size")),
 "work": frozenset(("kind", "name", "count")),
}
MODEL_SCOPE = {"memory": "wasm_heap", "execution": "successful_physical_entry",
 "tracking": "access_and_dirty", "boundary": "complete_attempt_not_dts_slice",
 "metric": "logical_range_page_surcharge_not_complete_instructions",
 "default_target": "checked_linux_ic_4k_os_pages_64k_tracking",
 "lifecycle": "disjoint_retained_transient_extents_one_tracker"}
MASK = (1 << 256) - 1
ADDR_FACTOR = int.from_bytes(sha256(b"placement address").digest(), 'little')
STRIDE_FACTOR = int.from_bytes(sha256(b"placement stride").digest(), 'little')


class ModelError(ValueError):
    pass


class HostRanges:
    """Unmetered host assurance, independent of the simulated allocator.

    Each absolute 64 KiB bin holds sorted starts of ranges intersecting it.
    Predecessor/successor checks reject a transient overlap immediately. Inserts
    move only a local bin's starts, rather than sorting/scanning the population.
    Configured minimum strides bound local bin population (32 bytes by default).
    Separate instances handle live slots, segment extents and outer reservations.
    None of these checks is an IC instruction or physical metadata access.
    """

    def __init__(self):
        self.bins = {}
        self.entries = {}
        self.owners = {}
        self.serial = 0

    def add(self, start: int, size: int, owner):
        integer(start, "host range start")
        integer(size, "host range size", 1)
        if owner in self.owners:
            raise ModelError(f"host range owner already registered: {owner!r}")
        end = start + size
        plan = []
        for region in region_range(start, size, 65_536):
            starts = self.bins.get(region, ())
            index = bisect_left(starts, start)
            if index and self.entries[starts[index - 1]][0] > start:
                raise ModelError(f"overlapping live ranges: {self.entries[starts[index - 1]][1]!r}, {owner!r}")
            if index < len(starts) and starts[index] < end:
                raise ModelError(f"overlapping live ranges: {self.entries[starts[index]][1]!r}, {owner!r}")
            plan.append((region, index))
        for region, index in plan:
            self.bins.setdefault(region, []).insert(index, start)
        self.entries[start] = (end, owner)
        self.owners[owner] = (start, end)

    def containing(self, start, size):
        starts = self.bins.get(start // 65_536, ())
        index = bisect_right(starts, start) - 1
        if index < 0:
            raise ModelError("host live range is missing")
        first = starts[index]
        end, owner = self.entries[first]
        if end < start + size:
            raise ModelError("host live range does not contain object")
        return first, end, owner

    def cut(self, start, size):
        first, end, owner = self.containing(start, size)
        self.remove(first, end - first, owner)
        if first < start:
            self.add(first, start - first, ("split", self.serial))
            self.serial += 1
        if start + size < end:
            self.add(start + size, end - start - size, ("split", self.serial))
            self.serial += 1

    def verify(self, start: int, size: int, owner):
        if self.owners.get(owner) != (start, start + size) or self.entries.get(start) != (start + size, owner):
            raise ModelError(f"host range/free consistency failure: {owner!r}")

    def remove(self, start: int, size: int, owner):
        self.verify(start, size, owner)
        plan = []
        for region in region_range(start, size, 65_536):
            starts = self.bins.get(region, ())
            index = bisect_left(starts, start)
            if index == len(starts) or starts[index] != start:
                raise ModelError(f"host range bin/free consistency failure: {owner!r}")
            plan.append((region, index))
        for region, index in plan:
            starts = self.bins[region]
            starts.pop(index)
            if not starts:
                del self.bins[region]
        del self.entries[start]
        del self.owners[owner]


def integer(value, name: str, minimum: int = 0) -> int:
    if type(value) is not int or value < minimum:
        raise ModelError(f"{name} must be an integer >= {minimum}: {value!r}")
    return value


def canonical(value) -> bytes:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode()


def region_range(address: int, size: int, page_size: int) -> range:
    integer(address, "address")
    integer(size, "size")
    if not size:
        return range(0)
    return range(address // page_size, (address + size - 1) // page_size + 1)


class PageSets:
    def __init__(self):
        self.read = set()
        self.access = set()
        self.dirty = set()

    def touch(self, address: int, size: int, write: bool, page_size: int):
        pages = region_range(address, size, page_size)
        self.access.update(pages)
        (self.dirty if write else self.read).update(pages)

    def counts(self):
        return {"read": len(self.read), "access": len(self.access), "dirty": len(self.dirty)}


class Execution:
    def __init__(self, event: dict):
        self.canister = integer(event["canister"], "begin.canister")
        self.execution = event["execution"]
        self.phase = event.get("phase", "unspecified")
        self.measure = event.get("measure", True)
        if type(self.measure) is not bool:
            raise ModelError("begin.measure must be a bool")
        self.pages = {size: PageSets() for size in PAGE_SIZES}
        self.categories = {}
        self.counters = Counter()
        self.work = Counter()

    def touch(self, address: int, size: int, write: bool, category: str):
        if not size:
            return
        if not self.measure:
            # Setup establishes the same addresses/occupancy, but its page sets
            # and raw access counters are intentionally outside the measurement.
            integer(address, "address")
            integer(size, "size")
            return
        categories = self.categories.setdefault(category, {s: PageSets() for s in PAGE_SIZES})
        for page_size in PAGE_SIZES:
            self.pages[page_size].touch(address, size, write, page_size)
            categories[page_size].touch(address, size, write, page_size)
        mode = "write" if write else "read"
        self.counters[f"{category}_{mode}_ranges"] += 1
        self.counters[f"{category}_{mode}_bytes"] += size

    def record(self, charge: int):
        pages = {str(s): p.counts() for s, p in self.pages.items()}
        return {
            "canister": self.canister,
            "execution": self.execution,
            "phase": self.phase,
            "pages": pages,
            "modeled_heap_page_charge": charge * (pages["65536"]["access"] + pages["65536"]["dirty"]),
            "attribution": {
                category: {str(s): p.counts() for s, p in sets.items()}
                for category, sets in sorted(self.categories.items())
            },
            "counters": dict(sorted(self.counters.items())),
            "work": dict(sorted(self.work.items())),
        }


@dataclass(frozen=True)
class Parameters:
    transient_base: int = 16 * 1024 * 1024
    retained_base: int = 256 * 1024 * 1024
    heap_limit: int = 6 * 1024 * 1024 * 1024
    arena_offset: int = 4096
    metadata_page_bytes: int = 4096
    descriptor_bytes: int = 32
    object_header_bytes: int = 16
    min_stride: int = 32
    initialization: str = 'all'
    charge_per_access_or_dirty: int = 80_000

    def validate(self):
        for name, value in asdict(self).items():
            if name != 'initialization':
                integer(value, name)
        if not self.transient_base < self.retained_base < self.heap_limit:
            raise ModelError('require transient_base < retained_base < heap_limit')
        if any(x % 65_536 for x in (self.transient_base, self.retained_base, self.heap_limit)):
            raise ModelError('hard arena boundaries must be absolute 64 KiB multiples')
        if self.metadata_page_bytes != 4096 or self.descriptor_bytes != 32 or self.object_header_bytes != 16:
            raise ModelError('compiled layout is 4 KiB pages, 32-byte descriptors and 16-byte slot headers')
        if self.min_stride < 32 or self.min_stride & (self.min_stride - 1):
            raise ModelError('min_stride must be a power of two >= 32')
        if self.initialization not in ('all', 'none'):
            raise ModelError('initialization must be all or none')
        if self.heap_limit >= 1 << 64:
            raise ModelError('heap addresses must fit u64')
        if (self.heap_limit - self.transient_base) // 4096 >= (1 << 32) - 1:
            raise ModelError('descriptor indices must fit the compiled u32 link format')


def identifier(value):
    if not isinstance(value, str) or not value:
        raise ModelError('object ID must be a nonempty string')
    return value


def attributes(event):
    if event.get('arena') not in ('retained', 'transient'):
        raise ModelError('allocation arena must be retained or transient')
    if event.get('pool') not in ('tree', 'shared'):
        raise ModelError('allocation pool must be tree or shared')
    return {**{key: event.get(key) for key in LABELS}, 'size': integer(event['size'], 'allocation.size')}


def coefficients(prefix, attrs, generation=0):
    return [int.from_bytes(sha256(canonical([prefix, attrs, generation, i])).digest(), 'little') for i in range(3)]


def identity_value(identity, attrs, generation=0):
    prefix, separator, ordinal = identity.rpartition(':')
    if separator and ordinal.isdecimal() and str(int(ordinal)) == ordinal:
        c0, c1, c2 = coefficients(prefix + ':', attrs, generation)
        i = int(ordinal)
        return (c0 + c1 * i + c2 * i * i) & MASK
    return int.from_bytes(sha256(canonical([identity, attrs, generation])).digest(), 'little')


def population_values(prefix, attrs, first, count, address, stride):
    """Algebraic diagnostic, not a cryptographic commitment to payload bytes."""
    c0, c1, c2 = coefficients(prefix, attrs)
    a0, a1, a2 = c0 + c1 * first + c2 * first * first, c1 + 2 * c2 * first, c2
    s0, s1 = count, count * (count - 1) // 2
    s2 = count * (count - 1) * (2 * count - 1) // 6
    s3 = s1 * s1
    value = a0 * s0 + a1 * s1 + a2 * s2
    jvalue = a0 * s1 + a1 * s2 + a2 * s3
    placement = value + ADDR_FACTOR * (address * value + stride * jvalue) + STRIDE_FACTOR * stride * count
    return value & MASK, placement & MASK


@dataclass
class Segment:
    number: int
    address: int
    capacity: int
    stride: int
    group: int
    bump: int = 0
    live: int = 0
    free: list = field(default_factory=list)
    previous: object = None
    following: object = None
    generation: int = 0

    @property
    def slots(self):
        return self.capacity // self.stride

    def take(self):
        if self.free:
            slot = self.free.pop()
        else:
            slot = self.bump
            self.bump += 1
        self.live += 1
        return slot


@dataclass(frozen=True)
class SegmentSpan:
    first: int
    count: int
    address: int
    capacity: int
    stride: int
    group: int
    full: bool


@dataclass
class Allocation:
    identity: str
    attributes: dict
    size: int
    address: int
    stride: int
    arena: object
    descriptor: int
    slot: int
    generation: int
    base_value: int
    history: bytes = b''
    population: object = None
    ordinal: object = None

    @property
    def value(self):
        return (self.base_value + (int.from_bytes(self.history, 'little') if self.history else 0)) & MASK


@dataclass(frozen=True)
class PopulationPart:
    first: int
    count: int
    descriptor: int
    first_slot: int
    address: int
    capacity: int
    stride: int

    def resolve(self, ordinal):
        offset = ordinal - self.first + self.first_slot
        slots = self.capacity // self.stride
        segment_offset, slot = divmod(offset, slots)
        return self.descriptor + segment_offset, slot, self.address + segment_offset * self.capacity + slot * self.stride


@dataclass
class Population:
    prefix: str
    count: int
    size: int
    attributes: dict
    arena: object
    parts: list = field(default_factory=list)
    starts: list = field(default_factory=list)
    dead: set = field(default_factory=set)

    def add(self, part):
        self.parts.append(part)
        self.starts.append(part.first)

    def resolve(self, index):
        part = self.parts[bisect_right(self.starts, index) - 1]
        return *part.resolve(index), part.stride


class DescriptorTable:
    """Paid radix pointers, no fixed descriptor bank or backing summaries."""
    def __init__(self, arena):
        self.arena = arena
        self.rows = 128
        self.fanout = 512
        maximum_leaves = ceil((arena.limit - arena.base) / 4096 / self.rows)
        self.levels = 1
        while self.fanout ** self.levels < maximum_leaves:
            self.levels += 1
        self.root = None
        self.nodes = {}
        self.leaves = {}
        self.initialized_pointer_bytes = 0

    def row_address(self, number, ex, create=False):
        leaf = number // self.rows
        if self.root is None:
            if not create:
                raise ModelError('descriptor directory has no root')
            self.root = self.arena.reserve(4096, ex, metadata=True, alignment=4096)
            ex.touch(self.arena.control + 32, 8, True, 'metadata')
            ex.counters['metadata_initialized_bytes'] += 8
        ex.touch(self.arena.control + 32, 8, False, 'metadata')
        digits = [(leaf // self.fanout ** depth) % self.fanout for depth in reversed(range(self.levels))]
        if leaf >= self.fanout ** self.levels:
            raise ModelError('descriptor radix geometry exceeded heap-derived bound')
        node = self.root
        for depth, digit in enumerate(digits):
            ex.touch(node + digit * 8, 8, False, 'metadata')
            key = tuple(digits[:depth + 1])
            mapping = self.leaves if depth == len(digits) - 1 else self.nodes
            map_key = leaf if mapping is self.leaves else key
            if map_key not in mapping:
                if not create:
                    raise ModelError('missing descriptor directory page')
                mapping[map_key] = self.arena.reserve(4096, ex, metadata=True, alignment=4096)
                ex.touch(node + digit * 8, 8, True, 'metadata')
                ex.counters['metadata_initialized_bytes'] += 8
                self.initialized_pointer_bytes += 8
            node = mapping[map_key]
        return node + number % self.rows * 32

    def touch(self, number, ex, write=False):
        ex.touch(self.row_address(number, ex), 32, write, 'metadata')


class Arena:
    def __init__(self, allocator, name, base, limit):
        self.allocator, self.name, self.base, self.limit = allocator, name, base, limit
        self.p = allocator.p
        self.next_address = base + self.p.arena_offset
        self.control = None
        self.reservations = HostRanges()
        self.table = DescriptorTable(self)
        self.number = 0
        self.spans = []
        self.span_starts = []
        self.segments = {}
        self.guards = {}
        self.available = {}
        self.empty = {}
        self.groups_initialized = set()
        self.empty_initialized = set()
        self.data_reserved = self.metadata_reserved = self.padding = 0
        self.min_exp = self.p.min_stride.bit_length() - 1
        self.classes = (limit - base).bit_length() - self.min_exp + 1
        self.empty_offset = 64 + self.classes * 2 * 32
        if self.empty_offset + self.classes * 16 > 4096:
            raise ModelError('compiled arithmetic head catalog does not fit its control page')

    def reserve(self, size, ex, *, metadata=False, alignment=8):
        address = round_up(self.next_address, alignment)
        if address + size > self.limit:
            raise ModelError(f'{self.name} arena capacity exceeded')
        if self.control is not None:
            ex.touch(self.control, 24, False, 'metadata')
            ex.touch(self.control, 24, True, 'metadata')
        self.reservations.add(address, size, ('extent', address))
        self.padding += address - self.next_address
        self.next_address = address + size
        if metadata:
            self.metadata_reserved += size
        else:
            self.data_reserved += size
        return address

    def ensure_control(self, ex):
        if self.control is None:
            self.control = self.reserve(4096, ex, metadata=True, alignment=4096)
            ex.touch(self.control, 64, True, 'metadata')
            ex.counters['metadata_initialized_bytes'] += 64

    def geometry(self, size, pool):
        needed = max(self.p.min_stride, size + 16)
        stride = 1 << (needed - 1).bit_length()
        capacity = self.allocator.policy.segment_size(stride, pool)
        variant = int(stride <= 8192 and capacity == 65_536)
        group = 2 * (stride.bit_length() - 1 - self.min_exp) + variant
        if group >= self.classes * 2:
            raise ModelError('object exceeds heap-derived class catalog')
        return stride, capacity, group

    def head(self, group, ex, write=False):
        self.ensure_control(ex)
        address = self.control + 64 + group * 32
        ex.touch(address, 32, False, 'metadata')
        if group not in self.groups_initialized:
            self.groups_initialized.add(group)
            ex.touch(address, 32, True, 'metadata')
            ex.counters['metadata_initialized_bytes'] += 32
        elif write:
            ex.touch(address, 32, True, 'metadata')
        return self.available.get(group)

    def empty_head(self, capacity, ex, write=False):
        self.ensure_control(ex)
        index = capacity.bit_length() - 1 - self.min_exp
        address = self.control + self.empty_offset + index * 16
        if index < 0 or index >= self.classes:
            raise ModelError('empty-capacity class exceeds compiled head catalog')
        ex.touch(address, 16, False, 'metadata')
        if capacity not in self.empty_initialized:
            self.empty_initialized.add(capacity)
            ex.touch(address, 16, True, 'metadata')
            ex.counters['metadata_initialized_bytes'] += 16
        elif write:
            ex.touch(address, 16, True, 'metadata')
        return self.empty.get(capacity)

    def locate(self, number):
        index = bisect_right(self.span_starts, number) - 1
        if index < 0 or number >= self.spans[index].first + self.spans[index].count:
            raise ModelError('invalid descriptor index')
        span = self.spans[index]
        return span, span.address + (number - span.first) * span.capacity

    def load(self, number):
        if number not in self.segments:
            span, address = self.locate(number)
            slots = span.capacity // span.stride if span.full else 0
            segment = Segment(number, address, span.capacity, span.stride, span.group, slots, slots)
            self.segments[number] = segment
            self.save_guard(segment)
        return self.segments[number]

    @staticmethod
    def image(segment):
        return (segment.address, segment.capacity, segment.stride, segment.group, segment.bump, segment.live, tuple(segment.free), segment.previous, segment.following, segment.generation)

    def check(self, segment):
        if self.guards.get(segment.number) != self.image(segment):
            raise ModelError('host segment/free consistency failure')
        if segment.live + len(segment.free) != segment.bump or not 0 <= segment.bump <= segment.slots:
            raise ModelError('host segment occupancy consistency failure')
        self.reservations.containing(segment.address, segment.capacity)

    def save_guard(self, segment):
        self.guards[segment.number] = self.image(segment)

    def insert(self, segment, ex):
        old = self.head(segment.group, ex)
        segment.previous, segment.following = None, old
        if old is not None:
            neighbour = self.load(old)
            self.check(neighbour)
            self.table.touch(old, ex)
            neighbour.previous = segment.number
            self.table.touch(old, ex, True)
            self.save_guard(neighbour)
        self.available[segment.group] = segment.number
        self.head(segment.group, ex, True)
        self.table.touch(segment.number, ex, True)
        self.save_guard(segment)

    def unlink(self, segment, ex):
        for neighbour_id, previous_side in ((segment.previous, True), (segment.following, False)):
            if neighbour_id is not None:
                neighbour = self.load(neighbour_id)
                self.check(neighbour)
                self.table.touch(neighbour_id, ex)
                if previous_side:
                    neighbour.following = segment.following
                else:
                    neighbour.previous = segment.previous
                self.table.touch(neighbour_id, ex, True)
                self.save_guard(neighbour)
        if segment.previous is None:
            self.available[segment.group] = segment.following
            self.head(segment.group, ex, True)
        segment.previous = segment.following = None
        self.table.touch(segment.number, ex, True)
        self.save_guard(segment)

    def fresh_span(self, stride, capacity, group, count, full, ex):
        if count > 128 - self.number % 128:
            raise ModelError('fresh span crosses a descriptor-page boundary')
        first = self.number
        row = self.table.row_address(first, ex, True)
        address = self.reserve(capacity * count, ex, alignment=self.allocator.policy.alignment(capacity))
        span = SegmentSpan(first, count, address, capacity, stride, group, full)
        self.spans.append(span)
        self.span_starts.append(first)
        self.number += count
        ex.touch(row, 32 * count, True, 'metadata')
        ex.counters['metadata_initialized_bytes'] += 32 * count
        ex.counters['segments_created'] += count
        return span

    def obtain(self, stride, capacity, group, ex):
        empty = self.empty_head(capacity, ex)
        if empty is not None:
            segment = self.load(empty)
            self.check(segment)
            self.table.touch(empty, ex)
            self.empty[capacity] = segment.following
            self.empty_head(capacity, ex, True)
            segment.stride, segment.group = stride, group
            segment.bump = segment.live = 0
            segment.free.clear()
            segment.previous = segment.following = None
            segment.generation += 1
            if segment.generation >= 1 << 32:
                raise ModelError('segment incarnation exceeds compiled u32')
            self.save_guard(segment)
            ex.counters['empty_segment_reassignments'] += 1
        else:
            span = self.fresh_span(stride, capacity, group, 1, False, ex)
            segment = self.load(span.first)
        self.insert(segment, ex)
        return segment


class Allocator:
    def __init__(self, policy, parameters):
        self.policy, self.p = policy, parameters
        self.arenas = {
            'transient': Arena(self, 'transient', parameters.transient_base, parameters.retained_base),
            'retained': Arena(self, 'retained', parameters.retained_base, parameters.heap_limit),
        }
        self.objects, self.populations, self.generations, self.object_guards = {}, {}, {}, {}
        self.live_ranges = HostRanges()
        self.metrics, self.peaks = Counter(), Counter()
        self.state_sum = self.placement_sum = 0
        self.range_serial = 0

    def population_ref(self, identity):
        first, sep, suffix = identity.rpartition(':')
        population = self.populations.get(first + ':') if sep else None
        if population is None:
            return None
        if not suffix.isdecimal() or str(int(suffix)) != suffix:
            raise ModelError('population ID must have a canonical decimal ordinal')
        index = int(suffix)
        return population, index

    def get(self, identity):
        identifier(identity)
        if identity not in self.objects:
            reference = self.population_ref(identity)
            if reference is None:
                raise ModelError(f'unknown/freed object: {identity!r}')
            population, index = reference
            if index >= population.count or index in population.dead:
                raise ModelError(f'unknown/freed population object: {identity!r}')
            descriptor, slot, header, stride = population.resolve(index)
            self.objects[identity] = Allocation(identity, population.attributes, population.size, header + 16,
                stride, population.arena, descriptor, slot, 0,
                identity_value(identity, population.attributes), population=population, ordinal=index)
            obj = self.objects[identity]
            self.object_guards[identity] = (obj.arena.name, obj.descriptor, obj.slot, obj.address, obj.stride, obj.generation)
        allocation = self.objects[identity]
        if self.object_guards.get(identity) != (allocation.arena.name, allocation.descriptor, allocation.slot, allocation.address, allocation.stride, allocation.generation):
            raise ModelError('host object identity consistency failure')
        span, address = allocation.arena.locate(allocation.descriptor)
        segment = allocation.arena.segments.get(allocation.descriptor)
        stride = segment.stride if segment else span.stride
        if allocation.address != address + allocation.slot * stride + 16 or allocation.stride != stride:
            raise ModelError('host object/segment geometry consistency failure')
        self.live_ranges.containing(allocation.address - 16, allocation.stride)
        return allocation

    def add_range(self, header, size):
        self.live_ranges.add(header, size, ('live', self.range_serial))
        self.range_serial += 1

    def update_metrics(self, size, stride, count):
        self.metrics['live_payload_bytes'] += size * count
        self.metrics['live_slot_capacity_bytes'] += stride * count
        self.metrics['live_objects'] += count
        self.metrics['occupied_slot_regions_64k'] = len(self.live_ranges.bins)
        for key, value in self.metrics.items():
            self.peaks[key] = max(self.peaks[key], value)

    def allocate(self, event, ex, event_number=None):
        identity = identifier(event['id'])
        attrs = attributes(event)
        if identity in self.objects:
            raise ModelError(f'duplicate live object: {identity!r}')
        reference = self.population_ref(identity)
        if reference is not None and reference[1] < reference[0].count and reference[1] not in reference[0].dead:
            raise ModelError(f'duplicate live population object: {identity!r}')
        size = integer(event['size'], 'alloc.size')
        arena = self.arenas[attrs['arena']]
        stride, capacity, group = arena.geometry(size, attrs['pool'])
        head = arena.head(group, ex)
        segment = arena.load(head) if head is not None else arena.obtain(stride, capacity, group, ex)
        arena.check(segment)
        arena.table.touch(segment.number, ex)
        reused = bool(segment.free)
        slot = segment.take()
        integer(slot, 'allocated slot')
        if slot >= segment.slots:
            raise ModelError('allocated slot exceeds segment')
        header = segment.address + slot * stride
        self.add_range(header, stride)  # reject transient overlap before payload access
        if segment.live == 1:
            self.metrics['active_segment_capacity_bytes'] += capacity
        if segment.live == segment.slots:
            arena.unlink(segment, ex)
        arena.table.touch(segment.number, ex, True)
        arena.save_guard(segment)
        if reused:
            ex.touch(header, 16, False, 'metadata')
            ex.counters['slot_reuses'] += 1
        ex.touch(header, 16, True, 'metadata')
        ex.counters['metadata_initialized_bytes'] += 16
        generation = self.generations.get(identity, 0 if reference is not None and reference[1] < reference[0].count else -1) + 1
        if generation >= 1 << 32:
            raise ModelError('object generation exceeds compiled u32')
        self.generations[identity] = generation
        base = identity_value(identity, attrs, generation)
        allocation = Allocation(identity, attrs, size, header + 16, stride, arena, segment.number, slot, generation, base)
        self.objects[identity] = allocation
        self.object_guards[identity] = (arena.name, segment.number, slot, allocation.address, stride, generation)
        self.state_sum = (self.state_sum + base) & MASK
        self.placement_sum = (self.placement_sum + base * (1 + allocation.address * ADDR_FACTOR) + stride * STRIDE_FACTOR) & MASK
        if self.p.initialization == 'all':
            ex.touch(allocation.address, size, True, 'initialization')
            ex.counters['payload_initialized_bytes'] += size
        ex.counters['allocations'] += 1
        ex.counters['allocated_payload_bytes'] += size
        self.update_metrics(size, stride, 1)
        return allocation

    def free(self, identity, ex):
        allocation = self.get(identity)
        arena = allocation.arena
        segment = arena.load(allocation.descriptor)
        arena.check(segment)
        if allocation.slot in segment.free or not allocation.slot < segment.bump:
            raise ModelError('host free slot consistency failure')
        header = allocation.address - 16
        self.live_ranges.cut(header, allocation.stride)
        arena.table.touch(segment.number, ex)
        was_full = segment.live == segment.slots
        ex.touch(header, 16, False, 'metadata')
        ex.touch(header, 16, True, 'metadata')
        segment.free.append(allocation.slot)
        segment.live -= 1
        if not segment.live:
            if not was_full:
                arena.unlink(segment, ex)
            old = arena.empty_head(segment.capacity, ex)
            segment.previous, segment.following = None, old
            arena.empty[segment.capacity] = segment.number
            arena.empty_head(segment.capacity, ex, True)
            self.metrics['active_segment_capacity_bytes'] -= segment.capacity
        elif was_full:
            arena.insert(segment, ex)
        arena.table.touch(segment.number, ex, True)
        arena.save_guard(segment)
        if allocation.population is not None:
            allocation.population.dead.add(allocation.ordinal)
        self.generations[identity] = allocation.generation
        self.state_sum = (self.state_sum - allocation.value) & MASK
        del self.objects[identity]
        del self.object_guards[identity]
        ex.counters['frees'] += 1
        ex.counters['freed_payload_bytes'] += allocation.size
        self.update_metrics(allocation.size, allocation.stride, -1)

    def mutate(self, allocation, action):
        before = allocation.value
        allocation.history = sha256(allocation.history + canonical(action)).digest()
        self.state_sum = (self.state_sum + allocation.value - before) & MASK

    def populate(self, event, ex, event_number=None):
        if ex.measure:
            raise ModelError('populate is restricted to unmeasured setup')
        prefix = identifier(event['id_prefix'])
        if not prefix.endswith(':') or prefix in self.populations:
            raise ModelError('population prefix must be unique and end in colon')
        attrs = attributes(event)
        count = integer(event['count'], 'populate.count')
        size = integer(event['size'], 'populate.size')
        for identity in self.generations:
            if identity.startswith(prefix):
                suffix = identity[len(prefix):]
                if suffix.isdecimal() and int(suffix) < count:
                    raise ModelError('population overlaps an existing object ID')
        arena = self.arenas[attrs['arena']]
        stride, capacity, group = arena.geometry(size, attrs['pool'])
        if stride > 32_768:
            raise ModelError('populate supports regular small-class slots only')
        population = Population(prefix, count, size, attrs, arena)
        self.populations[prefix] = population
        done = 0
        while done < count:
            head = arena.head(group, ex)
            if head is not None or arena.empty_head(capacity, ex) is not None:
                segment = arena.load(head) if head is not None else arena.obtain(stride, capacity, group, ex)
                arena.check(segment)
                if segment.free:
                    # Existing holes are bounded to one segment; preserve its
                    # exact free-stack order without expanding the cold run.
                    slot = segment.take()
                    take = 1
                    header = segment.address + slot * stride
                else:
                    slot = segment.bump
                    take = min(count - done, segment.slots - segment.bump)
                    header = segment.address + slot * stride
                    segment.bump += take
                    segment.live += take
                if segment.live == take:
                    self.metrics['active_segment_capacity_bytes'] += capacity
                if segment.live == segment.slots:
                    arena.unlink(segment, ex)
                arena.table.touch(segment.number, ex, True)
                arena.save_guard(segment)
                part = PopulationPart(done, take, segment.number, slot, segment.address, capacity, stride)
            else:
                slots = capacity // stride
                full_count = (count - done) // slots
                if full_count:
                    segments = min(full_count, 128 - arena.number % 128)
                    span = arena.fresh_span(stride, capacity, group, segments, True, ex)
                    take = slots * segments
                    header = span.address
                    part = PopulationPart(done, take, span.first, 0, span.address, capacity, stride)
                    self.metrics['active_segment_capacity_bytes'] += capacity * segments
                else:
                    segment = arena.obtain(stride, capacity, group, ex)
                    continue
            self.add_range(header, take * stride)
            population.add(part)
            value, placement = population_values(prefix, attrs, done, take, header + 16, stride)
            self.state_sum = (self.state_sum + value) & MASK
            self.placement_sum = (self.placement_sum + placement) & MASK
            ex.counters['metadata_initialized_bytes'] += 16 * take
            done += take
        ex.counters['allocations'] += count
        ex.counters['populated_objects'] += count
        ex.counters['allocated_payload_bytes'] += size * count
        if self.p.initialization == 'all':
            ex.counters['payload_initialized_bytes'] += size * count
        self.update_metrics(size, stride, count)

    def memory(self):
        reserved_data = sum(a.data_reserved for a in self.arenas.values())
        metadata_capacity = sum(a.metadata_reserved for a in self.arenas.values())
        rows = sum(a.number for a in self.arenas.values())
        controls = sum(64 + len(a.groups_initialized) * 32 + len(a.empty_initialized) * 16 + a.table.initialized_pointer_bytes if a.control is not None else 0 for a in self.arenas.values()) + rows * 32
        free_records = sum(len(s.free) for a in self.arenas.values() for s in a.segments.values() if s.live)
        live_headers = self.metrics['live_objects'] * 16
        free_headers = free_records * 16
        arena_details = {}
        for name, arena in self.arenas.items():
            used = arena.next_address - arena.base if arena.control is not None else 0
            arena_details[name] = {'base': arena.base, 'limit': arena.limit, 'extent_high_water_bytes': used,
                'backing_end_address': arena.next_address if used else arena.base,
                'reserved_data_capacity_bytes': arena.data_reserved, 'metadata_reserved_bytes': arena.metadata_reserved,
                'alignment_padding_bytes': arena.padding + (self.p.arena_offset if used else 0),
                'segments_created': arena.number, 'materialized_segments': len(arena.segments),
                'metadata_pages': arena.metadata_reserved // 4096, 'descriptor_leaf_pages': len(arena.table.leaves),
                'directory_levels': arena.table.levels, 'control_address': arena.control,
                'directory_root_address': arena.table.root}
        used_arenas = [a for a in self.arenas.values() if a.control is not None]
        absolute_end = max((a.next_address for a in used_arenas), default=self.p.transient_base)
        high_water = absolute_end - self.p.transient_base
        return {**dict(self.metrics), 'live_object_header_bytes': live_headers,
            'allocator_control_bytes_used': controls, 'resident_allocator_metadata_bytes': controls + live_headers + free_headers,
            'active_free_slot_link_records': free_records, 'active_free_slot_link_bytes': free_records * 8,
            'active_free_slot_header_bytes': free_headers,
            'active_free_slot_capacity_bytes': sum(len(s.free) * s.stride for a in self.arenas.values() for s in a.segments.values() if s.live),
            'inactive_empty_segment_slot_header_bytes': sum(len(s.free) * 16 for a in self.arenas.values() for s in a.segments.values() if not s.live),
            'reserved_data_capacity_bytes': reserved_data, 'metadata_reserved_bytes': metadata_capacity,
            'reserved_capacity_bytes': reserved_data + metadata_capacity,
            'metadata_descriptor_rows': rows, 'metadata_descriptor_bytes': rows * 32,
            'segments_created': rows, 'materialized_objects': len(self.objects),
            'population_objects': sum(p.count for p in self.populations.values()),
            'high_water_bytes': high_water, 'heap_logical_growth_bytes': round_up(absolute_end, 65_536) - self.p.transient_base,
            'wasm_logical_size_bytes': round_up(absolute_end, 65_536), 'assumed_initial_prefix_bytes': self.p.transient_base,
            'backing_high_water_end_address': absolute_end,
            'unreserved_address_gap_bytes': high_water - reserved_data - metadata_capacity,
            'alignment_padding_bytes': sum(d['alignment_padding_bytes'] for d in arena_details.values()),
            'class_slack_bytes': self.metrics['live_slot_capacity_bytes'] - self.metrics['live_payload_bytes'] - live_headers,
            'unused_reserved_bytes': reserved_data + metadata_capacity - self.metrics['live_payload_bytes'] - live_headers - controls,
            'arenas': arena_details, 'peaks': dict(self.peaks)}

    def assert_no_overlap(self):
        total = sum(end - first for first, (end, _) in self.live_ranges.entries.items())
        if total != self.metrics['live_slot_capacity_bytes']:
            raise ModelError('host final live-range capacity consistency failure')
        for arena in self.arenas.values():
            for segment in arena.segments.values():
                arena.check(segment)
        for identity in list(self.objects):
            self.get(identity)


def percentile(values, fraction):
    return sorted(values)[max(0, ceil(len(values) * fraction) - 1)] if values else 0


def replay(events, policy='dense', parameters=None, *, capture_executions=True):
    policy = policy_named(policy) if isinstance(policy, str) else policy
    if policy.name not in ('dense', 'segmented', 'hybrid'):
        raise ModelError('unsupported policy')
    p = Parameters(**parameters) if isinstance(parameters, dict) else parameters or Parameters()
    p.validate()
    allocators, records, phases, seen = {}, [], {}, set()
    current = allocator = None
    trace_digest = sha256()
    events_count, measured_events = Counter(), Counter()
    work, measured_work, counters, setup_counters = Counter(), Counter(), Counter(), Counter()
    pages = {str(size): Counter() for size in PAGE_SIZES}
    attribution = defaultdict(lambda: {str(size): Counter() for size in PAGE_SIZES})
    charges, access64, dirty64 = [], [], []
    all_executions = setup_executions = 0
    global_now, global_peak = Counter(), Counter()
    tracked = ('live_payload_bytes', 'live_slot_capacity_bytes', 'live_objects', 'active_segment_capacity_bytes', 'occupied_slot_regions_64k')
    for event_number, event in enumerate(events):
        if not isinstance(event, dict) or not isinstance(event.get('kind'), str):
            raise ModelError('event must be a dictionary with string kind')
        kind = event['kind']
        if kind not in EVENT_FIELDS:
            raise ModelError(f'unknown event kind: {kind}')
        unknown = event.keys() - EVENT_FIELDS[kind]
        if unknown:
            raise ModelError(f"unsupported {kind} fields: {', '.join(sorted(map(str, unknown)))}")
        trace_digest.update(canonical(event) + b'\n')
        events_count[kind] += 1
        if kind == 'begin':
            if current is not None:
                raise ModelError('nested physical execution')
            current = Execution(event)
            key = (current.canister, current.execution)
            if key in seen:
                raise ModelError('physical execution IDs must be unique per canister')
            seen.add(key)
            if current.canister not in allocators:
                allocators[current.canister] = Allocator(policy, p)
            allocator = allocators[current.canister]
            all_executions += 1
        elif current is None:
            raise ModelError(f'{kind} outside an execution')
        if current.measure:
            measured_events[kind] += 1
        if kind == 'begin':
            continue
        if kind == 'end':
            if not current.measure:
                setup_executions += 1
                setup_counters.update(current.counters)
            else:
                record = current.record(p.charge_per_access_or_dirty)
                if capture_executions:
                    records.append(record)
                for size, counts in record['pages'].items():
                    pages[size].update(counts)
                for category, sizes in record['attribution'].items():
                    for size, counts in sizes.items():
                        attribution[category][size].update(counts)
                counters.update(record['counters'])
                measured_work.update(record['work'])
                charge = record['modeled_heap_page_charge']
                charges.append(charge)
                access64.append(record['pages']['65536']['access'])
                dirty64.append(record['pages']['65536']['dirty'])
                phase = phases.setdefault(current.phase, {'executions': 0, 'charge': 0, 'access64': 0, 'dirty64': 0, 'work': Counter()})
                phase['executions'] += 1
                phase['charge'] += charge
                phase['access64'] += access64[-1]
                phase['dirty64'] += dirty64[-1]
                phase['work'].update(record['work'])
            current = None
            continue
        before = {key: allocator.metrics[key] for key in tracked}
        if kind == 'alloc':
            allocator.allocate(event, current, event_number)
        elif kind == 'populate':
            allocator.populate(event, current)
        elif kind == 'free':
            allocator.free(event['id'], current)
        elif kind in ('read', 'write'):
            obj = allocator.get(event['id'])
            offset = integer(event.get('offset', 0), f'{kind}.offset')
            size = integer(event['size'], f'{kind}.size')
            if offset + size > obj.size:
                raise ModelError(f'out-of-bounds {kind}')
            current.touch(obj.address + offset, size, kind == 'write', 'payload')
            if kind == 'write' and size:
                allocator.mutate(obj, ['write', offset, size])
        elif kind == 'copy':
            src, dst = allocator.get(event['src']), allocator.get(event['dst'])
            source = integer(event.get('src_offset', 0), 'copy.src_offset')
            target = integer(event.get('dst_offset', 0), 'copy.dst_offset')
            size = integer(event['size'], 'copy.size')
            if source + size > src.size or target + size > dst.size:
                raise ModelError('out-of-bounds copy')
            current.touch(src.address + source, size, False, 'copy')
            current.touch(dst.address + target, size, True, 'copy')
            current.counters['copied_bytes'] += size
            if size:
                allocator.mutate(dst, ['copy', event['src'], source, target, size, src.value])
        elif kind == 'work':
            name = identifier(event['name'])
            count = integer(event.get('count', 1), 'work.count')
            current.work[name] += count
            work[name] += count
        for key in tracked:
            global_now[key] += allocator.metrics[key] - before[key]
            global_peak[key] = max(global_peak[key], global_now[key])
    if current is not None:
        raise ModelError('unterminated physical execution')
    state, placement, canisters = sha256(), sha256(), {}
    for canister, allocator in sorted(allocators.items()):
        allocator.assert_no_overlap()
        state.update(canonical([canister, allocator.metrics['live_objects'], allocator.state_sum]) + b'\n')
        placement.update(canonical([canister, allocator.placement_sum]) + b'\n')
        canisters[str(canister)] = allocator.memory()
    memory_keys = ('live_payload_bytes', 'live_slot_capacity_bytes', 'live_objects', 'active_segment_capacity_bytes',
        'occupied_slot_regions_64k', 'reserved_data_capacity_bytes', 'metadata_reserved_bytes', 'reserved_capacity_bytes',
        'allocator_control_bytes_used', 'live_object_header_bytes', 'resident_allocator_metadata_bytes',
        'active_free_slot_link_records', 'active_free_slot_link_bytes', 'active_free_slot_header_bytes',
        'active_free_slot_capacity_bytes', 'inactive_empty_segment_slot_header_bytes', 'metadata_descriptor_rows',
        'metadata_descriptor_bytes', 'segments_created', 'materialized_objects', 'population_objects',
        'high_water_bytes', 'heap_logical_growth_bytes', 'unreserved_address_gap_bytes',
        'wasm_logical_size_bytes', 'assumed_initial_prefix_bytes',
        'alignment_padding_bytes', 'class_slack_bytes', 'unused_reserved_bytes')
    memory = {key: sum(c.get(key, 0) for c in canisters.values()) for key in memory_keys}
    memory['global_peaks'] = dict(global_peak)
    memory['sum_independent_canister_peaks'] = {key: sum(a.peaks[key] for a in allocators.values()) for key in tracked}
    return {'model_scope': dict(MODEL_SCOPE), 'policy': policy.name, 'policy_description': policy.description,
        'parameters': asdict(p), 'trace_digest': trace_digest.hexdigest(), 'logical_final_state_digest': state.hexdigest(),
        'payload_placement_digest': placement.hexdigest(),
        'fingerprint_scope': 'Algebraic diagnostic of logical identities/write histories and allocation geometry; no concrete payload bytes',
        'host_validation': {'continuous_live_ranges': True, 'continuous_segment_containment': True, 'metered': False,
            'method': 'coalesced occupied prefixes plus sparse cuts and immutable segment guards'},
        'events': dict(sorted(events_count.items())), 'measured_events': dict(sorted(measured_events.items())),
        'work': dict(sorted(work.items())), 'measured_work': dict(sorted(measured_work.items())),
        'summary': {'executions': len(charges), 'setup_executions': setup_executions, 'all_executions': all_executions,
            'pages': {size: dict(counts) for size, counts in pages.items()}, 'modeled_heap_page_charge': sum(charges),
            'charge_p95': percentile(charges, .95), 'charge_max': max(charges, default=0),
            'access64_p95': percentile(access64, .95), 'access64_max': max(access64, default=0),
            'dirty64_p95': percentile(dirty64, .95), 'dirty64_max': max(dirty64, default=0),
            'counters': dict(sorted(counters.items())), 'setup_counters': dict(sorted(setup_counters.items())),
            'attribution': {category: {size: dict(counts) for size, counts in sizes.items()} for category, sizes in sorted(attribution.items())},
            'memory': memory, 'phases': {name: {**value, 'work': dict(value['work'])} for name, value in phases.items()}},
        'canisters': canisters, 'executions': records}
