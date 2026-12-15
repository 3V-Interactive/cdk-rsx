# Runtime memory and serialization costs

Runtime objects and Nyxus native retained values obtain 64 KiB pages from one shared
provider. There is no runtime/retained capacity split. The selected platform
address limit and the canister's configured limit apply to both. Hylix uses separate IC stable memory.
Ordinary Rust objects survive calls and await until freed; persistent
application values belong to the Store root-owned module tree.

Stack/statics occupy [0, 16 MiB). The stack is 1 MiB + 32 KiB, with the next
4 KiB reserved for disjoint SDK headers: executor/Store frame controls, runtime
allocator controls, the generated root slot and Hylix context.
Typed size/alignment assertions bound each partition; prepare excludes active
initializers and resets the whole gap before Rust starts. The generated root's
App header is inline when it fits; larger or over-aligned App headers use an
ordinary runtime Box. App containers and allocator payloads keep their ordinary
allocation and ownership. The private root key fixes one invariant App type for
the executable lifetime. The first method context is inline; concurrent or
nested contexts use the ordinary overflow allocator. Native roots retain
ordinary TLS. This co-locates frequently touched SDK controls without packing
application payloads into those headers. See the [entry path](initpath.md).
One control page at 16 MiB contains the Store's 512-byte
root prefix and compact page ownership metadata. The fixed bootstrap page at
30 MiB is protected. Initial linear memory ends at 30 MiB+64 KiB; pages between the
controls are free capacity available to either client. Growing memory adds pages
only when a claim needs them. The static reservation is fixed by this SDK format;
linking more statics within it needs no relocation or extra allocation checks.
The initial floor contributes to IC logical-memory accounting even when its
untouched zero pages have no dirty-page writes. Startup resets only the linked
static extent, rather than clearing the unused reservation. Reported Wasm heap memory is the address high-water,
including free pages; returning pages permits reuse without shrinking Wasm.

## Target memory profiles

| Target | Linear-memory maximum | Retained platform format |
| --- | --- | --- |
| `wasm64-unknown-unknown` (default) | 98,304 pages / 6 GiB | 4 |
| `wasm32-unknown-unknown` (explicit) | 65,535 pages / 4 GiB − 64 KiB | 33 |

Both profiles use the addresses and 481-page initial floor above. The shared
page-table storage keeps 98,304 entries; its admitted claim limit is 98,048 or
65,279 pages after the 16 MiB origin. Geometry follows the compiled Wasm target.
Native artifact tools infer it from the module's declared memory independently
of their own pointer width. There is no Cargo feature selecting architecture.
The memory32 limit leaves every exclusive address representable in usize;
individual Rust allocations/slices also obey their ordinary Layout/isize bounds.

Native retained headers, collection nodes and pointers belong to their compiled
target and exact source catalog. KEEP cannot convert between these profiles.
The current manifest is `cdk-rsx-shared-pages-wasm{32,64}-v2`. Earlier memory
geometries are rejected; this prototype has no layout translator or compatibility
reader. Raw startup checks the matching format, address limit and provider geometry
before static replay and catalog admission. Fixed saved words remain u64 on
both profiles. IC buffer/size/callback operands follow the module width;
timestamps, cycle quantities and every stable64 operand remain fixed-width.
SDK page-profile rewriting is memory64-only and rejects memory32 markers;
server-side tracing remains available for exact installed-artifact attribution.

## Runtime allocation

Ordinary Rust `Vec`, `Box`, `String` and std collections use the global runtime
allocator. Layouts through 16 KiB with alignment through 32 bytes use slab slots;
larger or more-aligned layouts claim whole page runs. The original `Layout`
determines the slot and span without an external per-object descriptor.

Different classes occupy separate buddy spans within one 64 KiB page. Dropping
the last allocation in a page returns it immediately to the shared provider;
free spans coalesce. Each page keeps its buddy availability in a compact bitmap
inside its reserved header. Global bins link available pages by their largest
free span, rather than linking individual free blocks across pages. Most split
and coalesce work therefore stays on the page already being changed; bin changes
can still touch neighboring pages. Slab geometry is unchanged. There is no
empty-page cache or reset at message completion.
Nyxus uses its explicit retained allocator over the same provider. Ordinary
runtime allocations do not become persistent.

`cdk_rsx::with_allocation_priority(WritePriority(n), || ...)` supplies optional
intent for new small Nyxus allocations. Lower values expect more writes; higher
values expect mostly reads; 128 is the default. Three partial-slab bands cover
0–84, 85–170 and 171–255. Write-hot spans use separate page bins; default and
read-mostly spans share page capacity. Ordinary Global allocation ignores this
context. The synchronous scope restores the prior hint before returning, even
when owned results escape; a returned future is polled after restoration.

Hints do not grant access, change ownership or promise page isolation. Free and
resize use the original Layout and recorded allocation origin. A moved small
allocation preserves its band; direct page runs are unbanded, and a later shrink
into a small allocation uses the default. Existing-buffer reads need no scope.

The caller's ordinary Rust Layout supplies free/realloc geometry. An unsuccessful
realloc leaves the old allocation and bytes live. Requests beyond the shared
capacity return failure; an IC growth limit/cycle trap may instead roll back the
whole update. No allocation moves unless that allocation is explicitly reallocated.
Whole free runs can be reused by either client. Nyxus claims zero already
committed bytes before exposing them; newly grown Wasm pages already contain
zero. Ordinary runtime allocation is uninitialized, while alloc_zeroed initializes
its requested bytes.

## Temporary buffers with explicit restoration

Use a platform [scratch workspace](../cdk-rsx/crates/cdk-rsx-platform/README.md#reusable-scratch)
when a synchronous decoder or verifier can finish with the same bytes in
one execution. The caller chooses a cap. Only the reserved allocation belongs
to that workspace. Borrow a dense prefix once per batch or individual ranges
for sparse writes. Keep the reply, any prepared state needed later, and
outbound or saved retry bytes in their own storage. Reacquire after suspension.

The workspace restores all lent bytes before returning. This can reduce
committed heap delta where their initial values were zero. First use may
change recycled pages, and restoring a page still incurs write costs.
Ordinary allocator and stack lifetimes are unchanged. Keep secret handling
and cryptographic erasure independent of workspace cleanup.

## Serialization and ordinary lifetimes

Wire endpoints use scoped 128-byte argument/reply scratch for small encodings,
with ordinary allocation fallback. Owned decoded values retain their normal
lifetimes and may allocate. Serializer calls use the ordinary runtime allocator
directly. Nyxus priority hints do not change ordinary serializer buffers or
reserve codec capacity.

[Tripwire](../cdk-rsx/crates/cdk-rsx-tripwire/docs/guide.md) endpoints keep only a small fixed area on the stack;
selected payload ranges use caller-owned buffers. They do not create the
ordinary full encoded-input buffer or an owned decoded request.

Returned values have normal ownership and may outlive a function or cross await.
Drop frees owned backing; `Vec::clear` keeps capacity. The allocator cannot reclaim
live capacity underneath a container. Neither serializer return nor message
completion resets ordinary allocations.

## KEEP and measurement

By default, the host drains business/transport work and clears registered
transient roots before upgrade. [Upgrade policy](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md) defines the SDK
barriers and application hooks. After application, timer and executor teardown,
allocation-free library providers release their transient caches. The
private Candid codec registers its serializer, decoder and type/name caches on
first use; ordinary Wire apps do not depend on it. Providers remain registered
when caches reset and refill. Final root/provider inspections run again after
old-code destructors. Physical callbacks, tasks, timers, memory loans and Hylix
publication/flush boundaries must be quiescent before publishing the clean marker.

The recursive `NyxusData` contract and audited opaque kernel edges exclude
references from persistent state into Runtime allocations. ABI matching alone
does not establish that property; invalid unsafe admission or raw-codec pointer
escapes violate the contract. After the real shutdown barriers, new startup can
reclaim leftover Runtime runs without interpreting their payload. There is no
per-allocation Global census or old-code heap reset. A forgotten ordinary byte
buffer therefore need not prevent KEEP. This is reclamation of the transient
domain at executable replacement, not tracing collection or secure erasure.

A forgotten transient object can itself own a Nyxus Rc or Box. Reclamation does
not guess its destructor or repair retained counts; that retained storage can
remain leaked, as with ordinary Rust `mem::forget` or strong cycles. Known roots
still receive old-code destruction and rechecks. Ordinary native tests do not
simulate bulk reclamation behind live native handles or TLS destructors.

A raw guard validates the matching saved platform bootstrap and consumes the clean marker
at 30 MiB before resetting the new program's SDK-control gap and static range
`[STACK_SIZE, __data_end)` and replaying initialized data. The canonical builder
checks these linker bounds and every active initializer before deployment.
The range includes zero BSS/TLS; old stack bytes and unused static space are not
cleared. The new instance supplies fresh globals, including its stack pointer.
The allocation-free compiled catalog is admitted before any retained pointer is
opened; the target catalog is published only after successful conversion/binding.
Before the first new allocation, provider recovery validates its compact saved
ownership and frees only old runtime runs. It never clears or traverses old
runtime payload. Decoded upgrade arguments allocated after recovery survive
Store reopen. Nyxus runs remain owned and pinned. This is ownership recovery,
not secure erasure or arbitrary Rust heap persistence. Earlier platform formats
are rejected; no old-layout adapter is installed.

A codec serializes its declared value, not the application heap. Its buffers
still perform allocation and memory access, so the codec interval includes
allocator and metered page costs. Populate collections in earlier committed
calls and measure complete generated endpoints through decode, work, reply and
cleanup. Body timers locate work but do not establish whole-call cost. Do not
subtract a no-op as a universal base or treat all codec instructions as parsing.
See the [measurement guide](benchmarks.md), [entry path](initpath.md) and
[profiling](profiling.md) for the relevant measurement boundaries.
