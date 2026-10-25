# Hylix segment control slabs

Isolated prototype based on `b5b4cf05429f1b37ae68bd365d70934df2b8582a`.
It changes private transient working-set allocation, not stable bytes, public
APIs, module boundaries, collections, application behavior or Nyxus. Native
qualification is complete; central exact-artifact IC and performance gates are
pending. Dense placement alone is not an instruction or latency result.

The matched million-map prefix attributed an extra 160,000 instructions to
accessing and dirtying one 64-KiB heap region, page 50. The exact first load/store
are the inlined `Rc<Segment>` strong-counter increment on a WorkingSet HashMap
hit, rather than payload access. The complete trace identifies the object class,
not the exact Segment pointer or allocation history. Evidence is preserved at
`rrt/tmp/hylix-round1-20261021/page50-profile/attribution.json`, with both canonical
receipts, traces and disassembly. Its harness SHA256 is
`31224ee150004e90f2732598b3bcb8b3d67a424067c1e300d240324bf1fa96f8`.

Cached segments now use standard `Rc<Segment, ControlAllocator>`. Each separate
exact 64-KiB Global backing supplies 512 disjoint 128-byte control slots, with
u64 alignment and an eight-word free bitmap. The allocator rejects Layouts that
do not fit. Rc initializes only its allocation before use; no initialized
whole-page reference or eager backing zero-fill is constructed. Existing payload
pools remain separate. One slab suffices for the default 256 cached entries;
retained slabs are bounded by `ceil(max_segments / 512)`. Existing all-pinned
scratch stays callback-local with Global controls, adding no retained slabs or
nesting limit.

Allocator clones own a standard pool Rc, so controls remain valid independently
of State and payload teardown. A slot is reusable only on final standard Weak
deallocation. Segment strong/weak uniqueness still protects pinned byte/native
views and exclusive writes. Eviction reuses the same unique control and payload;
refill failure, query discard, frame flushing and teardown keep their existing
rules. No custom reference-count system, raw lifetime handle, ownership graph or
legacy feature switch is added. The source policy explicitly hashes the new
allocator module. The pinned compiler uses `allocator_ext` and its unsafe
`AllocatorClone` equivalence contract, also used by Nyxus.

The added cost is explicit. Pinned std Rc cloning also clones its allocator:
each pin adds one pool Rc increment/decrement. Native measurement shows Segment
48 bytes, the previous Rc handle 8 bytes and the owning-allocator handle 16 bytes;
HashMap values therefore grow by 8 bytes per entry. A warm hit performs zero
Global allocations/deallocations, but its shared pool Rc header remains a Global
allocation and may itself touch another charged region. These costs can outweigh
denser Segment counters, particularly if the old controls were already nearby.
Only actual linked whole-workload and populated-map runs can settle that tradeoff.

Native evidence is outside the checkout under
`rrt/tmp/hylix-round2-20261021/segment-controls/`:

- SDK Hylix/Collections/Store, with `working-set-profile`: **198** checks
  (**168 native + 30 doctests**), zero failures/ignored; build 11.53 seconds.
- RRts Common/Reactor/Rechain/Takt: **139** checks (**134 native + five
  doctests**), zero failures/ignored; build 27.83 seconds.
- Four added checks cover Layout limits, unique initialized slots, final-Weak
  reuse, slab lifetime after State/payload drop, exact additional pool counts,
  allocation-free warm hits, 600 pinned cached entries across two control slabs
  and 40 uncached scratch reads without retained growth. Existing eviction
  reuse and partial-fill/refill failure tests also pass.
- Full locked offline SDK and RRts metadata, with dependency resolution graphs,
  passed before and after the work. Native builds source `ver1/tools/env.sh`
  with rustc `7df81381d`, checksum/content freshness and the exclusive native-b
  target lease. No Wasm build or full benchmark ran in this lane.

`controls-probe-and-sdk-native.log` preserves the complete raw command output.
Its first repeated pin test is split into `control-pin-probe.log`; the remaining
full suite is `sdk-native.log`. The 198-check total excludes that repeated probe.
The pinned Rc/allocator source hashes are in `pinned-stdlib.json`. Final source,
metadata and test hashes are in `qualification.json`.
