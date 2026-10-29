# Tripwire final-buffer and storage API review

Status: SDK additions, the initialized-span candidate and both fixture designs
pass static review. The completed compute evidence is audited in
[runtime-review.md](../tripwire-path-20261029/runtime-review.md); storage runtime
qualification remains pending. The reviewer changed
only review notes and ran no Cargo, builder or server. IC API constraints are
recorded separately in [ic-review.md](ic-review.md).

## SDK code and ownership

`BytesView::read_in<A: Allocator>` creates one allocator-selected Vec, reserves
the logical length fallibly, and copies the field directly into its spare
capacity. The initialized-span candidate asks
`Source::copy_range_uninit` to return a valid `&mut [u8]`, verifies its pointer
and length exactly match the requested destination, ends that borrow, then sets
Vec length. Those two checks are necessary: an arbitrary safe implementation
can return a different valid initialized buffer or only a short prefix. They
tie the safe reference's validity proof to precisely the bytes published by the
Vec. All errors or panics leave Vec length zero and deallocate its unpublished
buffer without reading partially initialized bytes. Empty fields allocate/copy
nothing. Allocation failure precedes payload access. The output owns its
allocator and contains no request/source loan.

Exactly three small runtime unsafe sites were reviewed: the default Source
initializes every byte to zero before `assume_init_mut`; private CurrentSource
checks its range and uses the existing initialize-or-trap IC wrapper before
`assume_init_mut`; owned read uses `set_len` only after the exact-span proof and
ended reference borrow. SliceSource uses safe `write_copy_of_slice`. Existing
Source implementations get a zero-initializing default, preserving initialized
destinations for their existing `copy_range`. No unsafe Source implementation
contract, raw application pointer API, schema change, or bound/lifetime bypass
was added. Retained-provider page clearing is unchanged. The crate uses the
pinned SDK's nightly allocator support.

The original implementation used safe `resize(len, 0)` before copying. That
zeroed baseline and its evidence remain separate from this optimized candidate.
The candidate's eleven focused test designs cover the original allocator,
ownership, whole-byte and failure properties plus safe foreign/short-span
attacks, partial uninitialized-copy error/panic cleanup, direct SliceSource
initialization across empty through 1 MiB lengths, and default zero-initialized
behavior. Execution results must come from the root-owned test logs.

`hylix::Blob::from_reader` uses initialized caller scratch and allocates one
private block. It releases the provider borrow before invoking `fill`, then
takes a short checked provider borrow for each write. It writes only the current
chunk length and constructs the Blob carrier after the last write. Thus an
ordinary fill can acquire a read capability without a RefCell borrow conflict,
and no partly filled Blob is published. Empty input matches the existing empty
Blob behavior; nonempty input rejects empty scratch before allocation. Length
arithmetic progresses by at most `len-at`, so the final short chunk and offset
addition remain bounded. `usize` to `u64` conversion fits all supported SDK
native/wasm32/wasm64 targets.

All allocation, fill and write failures use the existing `must` panic/trap path.
This is required after persistent mutation; returning a Result does not roll
back the actor frame. Four new tests cover bounded/short chunk coverage, reader
execution outside the provider borrow, empty-scratch admission, injected reader
failure after earlier writes with full native snapshot restoration, and actual
replacement/retirement without leaked owners. The constructor retains the
existing Blob `Block + len` carrier and codec. No memory version, migration,
compatibility reader or rollback journal was introduced.

For a final Nyxus destination, retain the exact allocator-typed Vec returned by
`read_in(Nyxus)` using `nyxus::Vec::from_std`. That wrapper preserves its inner
allocation. `SharedSlice::from_std_vec` instead allocates a new
Building and moves all elements, so using that conversion would add a full
payload copy and invalidate the final-allocation claim. Minima remains subject
to its existing all-byte-zero block acquisition and owner checks.

Initial zeroed API source identities reviewed (historical static snapshot):

| SDK file | SHA256 |
| --- | --- |
| Tripwire `src/view/mod.rs` | `4e203e23da00d03d2487a5f8efd66f931908a0a3e7f7fd1ebd26fbd4e068677d` |
| Tripwire `tests/read_in.rs` | `045f4ea951d6f810ae40387fa5963b0f188ad87740fb87ee6dc7325043c9cebb` |
| Collections `src/hylix/shared.rs` | `321246647de3cd834d240f52c68be97ec10ec3118fd649480687c475ff46604b` |
| Collections `tests/hylix_ownership.rs` | `c5fb2db17d7a083fc609844b31429e25d3e3755d17b3beca2b771cef7ddc524b` |

Initialized-span candidate source identities reviewed:

| SDK file | SHA256 |
| --- | --- |
| Tripwire `src/source/mod.rs` | `42f4c49fafcf39433636e993392a572d5618aa6c25165c8d18ff720e9375cb86` |
| Tripwire `src/view/mod.rs` | `adcf470bd16eadcf3f26ba008869df57bc070faa4e58829f9a023b25f58be89f` |
| Tripwire `tests/read_in.rs` | `79db24d8e1702c4a896a703c3bf668df5f5ac2d044f23eda9968fd72f8a0db38` |

## Compute fixture design

The reviewed `bench/protocols/tripwire-path` source compares ordinary typed Wire
with actual framed Tripwire requests/replies using two separate wasm64 images
and the same empty SDK root. Bulk Wire uses the byte adapter. `compute` prepares
the complete owned body and calls the same non-inlined consumer for length and
first/middle/last bytes. There is no FNV, scan or full-body application algorithm.
Tripwire selects Global for its one final transient Vec. The original baseline
included explicit zero initialization; the candidate removes it for the built-in
IC source while retaining the initialized fallback for custom sources. Native
SourceSpy tests compare every copied byte and exact copy
ranges separately from the timed three-byte consumer. The timed reply alone is
not proof that every input byte was processed by an application algorithm.

The zero-user reject profile reads the rejection header, and prefix16 is an
explicit supplementary selective-access case. Their results must remain separate
from full-copy compute. The runner uses the selected artifact's official Wire
runtime, native generated Tripwire schema metadata, complete physical traces and
exact source pins. It schedules 3 profiles × 8 sizes × 8 repetitions × 2 codecs
= 384 recorded updates, plus one excluded physical startup update per codec.
Every reply field is compared. Page fees are already inside total instructions.
Source-proven copy byte counts are explicitly labelled separately from IC
syscall counters. Numeric boundary values and seeds vary across the eight calls;
means/min/max characterize that cohort, not statistical confidence or a whole
application. Small request/reply framing and Wire's 128-byte input scratch remain
part of their ordinary paths.

For stable-upload evidence, keep heap and stable accounting distinct. Local IC
`wasmtime_embedder.rs` assigns the trace's `page_access_instructions` from the
heap half of `page_charge_totals`; stable API/page charges have separate profiling
attribution. Whole replicated instructions include both. Stable range counts
must not be multiplied by the heap's 80000-per-region formula or added again to
the headline total.

Local IC source at `49a94778d9aff90139cadc4f9c14b98b2aae42a4` meters a bulk
`memory.fill` or `memory.copy` with a dynamic instruction debit equal to its
stack length operand (`instrumentation.rs:1560`, `:1759`; helper subtraction at
`:1196`), plus the static bulk-op cost 100 (`:530`). Argument copying separately
charges its byte count. If the compiler emits one 1 MiB zero fill, removing it
therefore plausibly saves about 1,048,576 instructions while touching the same
heap regions. This is a source-model inference, not proof about the measured
binary or the candidate's final machine code. The controlled candidate rerun
must decide whether the added initialization capability earns its complexity.

## Storage fixture design

The reviewed `bench/protocols/tripwire-storage` source has two private owner
children: a Nyxus Map of retained byte Vecs and a Hylix Map of Blobs. The root
contains only child composition, one Hylix provider and transient bindings. Each
owner accesses only its own memory. There are fresh V1 contracts and no
migration. The stable provider is formatted once and reopened through the
normal generated lifecycle. Minima is not part of this upload fixture.

Both codecs enforce the same selected successful payload bound. User zero
rejects before body selection/allocation/mutation in Tripwire. Nyxus adopts the
exact `read_in(Nyxus)` allocation through `from_std`; Wire moves its decoded
Global bytes into a new retained vector through `from_transient`. Both Hylix
paths use the same `from_reader` and 4096-byte workspace, with the existing
bounded engine cache included in their costs. Replaced/deleted Hylix Blobs are
explicitly retired, while normal Nyxus ownership drops displaced Vecs. Uploads
perform no checksum or verification scan.

The final contract records one first-insert and eight replacements for each
engine/size/codec, after only two excluded startup uploads. Ten engine/size
cohorts imply 20 first-inserts and 160 measured replacements. First-insert means
the ID was deleted, not that the allocator/provider/codec is globally cold.
Every stored byte is read back through
bounded 64 KiB queries outside the measured update. Same-candidate KEEP then
verifies both owners. Trap endpoints finish `root::with` before trapping, so the
rollback probe includes completed Store frame/flush work. This is appropriately
scoped lifecycle evidence, without cross-codec or historical migration claims.
Native fixture logs show one pass for each codec feature; the earlier ambiguous
integer compile failure remains preserved separately. Runtime/source/archive
receipt qualification remains pending; this note qualifies no storage-upload
performance result yet.

The frozen runner initially compared codec-created null-prototype records with
ordinary records. That pre-run issue was corrected at both decode boundaries
using the existing strict normalizer, preserving fields and byte contents. Its
17-file host closure now includes that helper and indirect Wire runtime/package
imports. Runner SHA256 is
`618798c5709d1cd8ba3937efdebf70970c5644d91b187dbc3da05e123e75a72e`.
Whole upload/attempt costs remain primary; committed-region component labels
are separate from any discarded-attempt work. No post-run source or artifact
receipt was edited by the reviewer.
