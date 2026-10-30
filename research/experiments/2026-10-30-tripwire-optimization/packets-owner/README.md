# Separate counted ownership from immutable backing — 30 October 2026

This is a separate prototype following the rejected
[4,048-byte chunk trial](../packets/README.md). It starts from harness `4287cf9c`
and SDK `74b4e6c93212dd927525aeb70a293509b557fb8d` in
`playground/tripwire-opt-20261030/packets-owner`. The factory has exactly the
control worktree's sparse patterns; its independent SDK checkout contains the
complete product source. Only `.rustup` and `.cargo-home` caches are symlinked.
Both Git roots were verified before setup and edits.

## Representation

`SharedSlice<T>` now privately owns the existing admitted
`nyxus::Rc<nyxus::Vec<T>>` composition. The Rc allocation holds strong/weak
counts and the vector descriptor; the vector owns a separate immutable element
buffer. `SharedSlice` stays a thin owner, and `SharedBytes` stays that owner plus
two `u32` range words. Byte/text/route/operation APIs keep the same selected
values, ownership identity, UTF-8 checks and serialization.

This deletes custom header/tail allocation, manual initialized-prefix tracking,
reference-count arithmetic, allocation layout reconstruction and final-Drop
machinery in favor of existing native Nyxus carriers. Standard Rc/Vec destruction
owns both allocations. No engine, Store, scheduler, wire format, allocator
priority, scalar width, new feature or compatibility reader changes.

The retained packet bound remains the baseline expression
`64 * 1024 - 2 * size_of::<usize>()`: 65,520 bytes on wasm64. The transport-only
diff corrects its comment to describe separate descriptor/backing ownership.
No smaller-chunk candidate code is copied into this prototype.

The performance hypothesis is that span clone/drop can dirty a small counted
owner region already used by queue metadata while leaving large immutable byte
regions clean. An extra allocation and metadata indirection are new costs.
Separate allocations do not guarantee separate 64 KiB charged regions for
small buffers, and native separation checks do not prove IC savings. Root-owned
matched complete Heavy16 must select or reject this representation.

## Initialization, aliasing and allocator ownership

- Generic constructors use safe Nyxus Vec operations. An arbitrary
  `std::vec::Vec<T, A>` moves its initialized elements into a Nyxus buffer;
  its original allocator releases its original backing. Only an already Nyxus
  vector can transfer its existing buffer directly.
  This explicit adoption also retains the source vector's capacity; it does
  not compact unused capacity as the former reallocation did. Buffer capacity
  and memory effects therefore remain part of qualification.
- `from_reader` starts with vector length zero, lends exactly `len` spare
  elements as `MaybeUninit<u8>`, and publishes length only after the returned
  initialized byte slice matches both destination pointer and exact length.
  A panic, short slice or foreign slice leaves a zero-length vector to drop.
- The append builder still zero-initializes its complete bounded byte capacity
  before publishing any span. Its original private synchronous tail capability,
  capacity checks, exact-fill publication and unpublished-range reset guard stay
  in place. No `Vec<T>` with uninitialized logical elements is published.
- Span projection calls `Vec::as_ptr` through only the Rc/Vec metadata. That
  standard method does not materialize a reference to the element slice.
  The existing checked range proof then forms only the selected published
  immutable span. It never borrows the whole tail before selecting a range.
- The complete owner stays private to the append builder and byte descriptor.
  Public whole slices originate only from completed immutable constructors.
  No Store loan, guard, source reference or builder crosses await.

This is a changed retained pointee contract despite the unchanged outer sizes.
Its physical fixture follows actual `RcInner<nyxus::Vec<u8>>`, native Vec and
element edges; source recipes include the ordinary Rc/Vec policies. No digest
waiver or compatibility with the previous representation is claimed.

## Qualification status

The frozen prototype passed its leased native window with no failures or source
fixes. The shared Cargo target was returned to root for canonical qualification.
See the [native gate receipt](native-gate.json).

Frozen source: harness `73cbc1117055367b4cb05f0499c4a5dc8cb88f26`, SDK
`5ea57ab490e091f27850311932e63670e63abe33`. See the exact
[source hash receipt](frozen-source.json), [SDK patch](sdk.patch) and
[harness patch](harness.patch). The immediately preceding freeze differs only
in documentation clarifying that final Drop can write allocator metadata in
payload pages; runtime and test hashes are identical. The independent IC lane
reviewed physical/catalog reachability and the initialization, range, allocator
and aliasing invariants before native qualification.

The independent source review passed for native qualification. It confirmed the
real carrier graph, exact length publication, allocator separation, selected
range projection and the retained generic/panic/ZST/alignment coverage. The
review explicitly leaves actual target physical/catalog/KEEP and Heavy16/default
Wire effects as gates. SDK documentation checking passed all 381 local links in
64 Markdown files; see [log](sdk-docs.log).

The focused gates retain the existing generic destructor, panicking clone,
ZST, over-alignment, empty owner, reader panic/short/foreign return, failed
append-reset, borrowed disjoint append, byte/text and rooted physical-catalog
tests. A new internal test checks that a large immutable buffer and its counted
metadata are different retained allocations and pages, that clone/drop leaves
the exact buffer unchanged, and that final Drop releases it. Existing Nyxus Vec
adoption now also checks that the admitted backing pointer is preserved.

The 259 passing tests comprise 233 unit/integration tests and 26 documentation
tests: 48 Collections tests, nine ABI tests, 34 Store tests, 60 Tripwire Reactor
tests, 46 default Wire Reactor tests, 36 Fourcans Tripwire tests, plus their
documentation checks. The one ignored Fourcans test only prints the producer
corpus for explicit review; the exact golden byte comparison passed.

Actual native reflection assertions passed for the 40-byte
`RcInner<nyxus::Vec<u8>>`, 24-byte native vector, `u8` and `u32` edges,
and unchanged 8/16/16-byte SharedSlice/SharedBytes/SharedText descriptors.
The rooted fixture's two-module catalog and the actual complete 17-module
Fourcans catalog compiled and passed. Both SDK and factory full locked offline
dependency metadata passed. All nine frozen file hashes still match, and both
worktrees are clean.

Actual Wasm target catalog/build, matching new-layout KEEP, callback recovery,
complete Heavy16 and default Wire performance remain root-owned gates.
No old-layout compatibility aliases or waivers were added. `rustfmt` and
`git diff --check` passed before freezing.

## Decision: rejected

The actual compiled catalog and complete Heavy16 ran successfully, but this
representation increased both page and computation costs. It is excluded from
the selected combination. The [matched result report](../../../benchmarks/heavy16/bench-2026-10-30-tripwire-optimization.md)
owns the complete numbers and exact artifact identity; the
[canonical review](../review/owner-canonical-review.json) records the source and
output checks. Native and compiled-layout diagnostics do not establish IC KEEP
qualification. New-layout KEEP and a default-Wire performance run were not
pursued after the complete workload regression; no changed carrier reaches the
product.
