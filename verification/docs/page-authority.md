# Page-authority verification

The fifth-batch proof checks **25 actual Pool methods** at SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The full repaired-tool positive at
`29d92b04` closes **180 reports, 657 independently inventoried main/imported
goals and 2,613 leaves**. All eleven common, seven resource and two native-zero
controls qualify at their recorded `29d92b04`/`a7bcc7d6` identities.
Twenty original-derived files with twenty-five goals remain separately
**unproved**, not closed proof reports. Formatting follow-up `c9e82b9d` passes
fresh strict translation and reproduces all 200 complete printed theory files
byte-for-byte; the full prover result retains its `29d92b04` identity.
Strict source erasure remains enabled. The checked target is native x86-64
little-endian under the explicit physical trust below.

The [parallel report](../../research/verification/qualifications/batches1-5.md) preserves earlier qualifications, including
factory `fc2548d6`'s 148 reports, 519 goals and 2,061 leaves, and the earlier
101-file checkpoint. Those historical whole-page word-resource results are not
relabelled as new byte-resource proofs. Solver leaf counts depend on decomposition
and are not a coverage percentage.

## Checked implementation

The [Creusot harness](../proofs/page-pool/creusot/README.md) checks annotated
shadows against the actual production bodies with `--erasure-check=error`.
Staging adds proof-only attributes to original methods, retains their complete
bodies and checks that removing those attributes recovers the original source.
Originals are unverified erasure targets, never assumed high-level callees.
Checked methods call checked producers or the declared primitive bridges.
Administrative immutable aliases in the allocation shadow preserve exact call
order, closure captures and effects under the same strict comparison.

| Actual methods | Checked guarantee |
| --- | --- |
| `word`, `set`, `header` | Bounded control-word arithmetic, exact reads/writes and other-word frames |
| `committed_pages`, `installed`, `install_store` | Exact header projection, installation checks and transition; rejected installation preserves metadata |
| `owner`, `bit`, `boundary`, `free_summary`, `owners`, `mark` | Exact packed-table effects, owner/bit extraction and framing; initially correct summaries remain correct |
| `contains`, `first_occupied`, `next_free` | Ownership coverage, earliest occupied page and exact first free page under their admitted bounds |
| `adjacent_boundary`, `containing` | Nearest inclusive boundary and exact committed run, including separate adjacent same-owner runs |
| `initialize` | Complete initial headers, reserved/protected Control coverage, partition/summaries, root-byte frame and classified errors |
| `claim` | General effects view: originally free, bounded, absolutely aligned exact allocation; precise owner/head/end changes; saved-format preservation, exact growth/error counts, zero-request history and just-returned Store initialization. Current specialized committed Runtime view combines success/count/alignment/page bounds, saved validity, exact run/mark/free frames and physical identity/readiness in the same call; Store initialization/handoff remains separate. |
| `release` | Exact current non-Control run acceptance iff; precise removal, invariant preservation and unchanged rejection |
| `validate` | Ok iff arbitrary saved words satisfy the complete format, partition and summary invariants, using an independent physical count |
| `recover_runtime` | Validates before writes; corrupt rejection is unchanged; removes all and only Runtime runs while preserving every exact Store/Control run |
| `allocated_pages` | Exact per-page owner cardinality from the actual packed-word scan, including the partial final word |
| `attach`, `into_backing` | Exact construction/projection and ownership transfer; neither creates a memory permission nor establishes format validity |

The allocation contract exposes exact boundary frames, so callers can preserve
unrelated allocation identities. Invalid inputs return Invalid; Exhausted leaves
control words and physical count unchanged and requires otherwise valid
owner/count/alignment arguments. A checked no-growth client proves successful
allocation from a fitting free prefix. A full-size valid image witnesses those
hypotheses. The historical
[batch-7 committed-fit view](workstreams/claim-completeness-batch7.md) proved
success from an admitted candidate without exporting the post-state effects
needed by a second claim. The current
[batch-8 Runtime contract](workstreams/claim-chain-batch8.md) checks success,
saved validity, exact run/mark effects and free-space frames together for the
same actual call. Its real owning caller derives a second fit from the first
frame, claims twice and releases the first run while preserving the second.
It does not conjoin independently checked views. Store completeness/zeroing and
payload-token transport remain separate, as do general earliest-fit optimality,
growth-success completeness and an iff exhaustion theorem; see
[claim](workstreams/claim.md). Provider refusal
must not be interpreted as absence of all logical free intervals.

Both claim views require the proof-side `ResourceBacking` bound, currently
implemented only by `BorrowedBacking`. They do not admit production Vec/Wasm
backings. The current Runtime owning seed derives both one-page/alignment-one
admissions from actual initialization and the first call's frame on a three-page
Vec image, then rejoins its root/metadata/payload loans. The broader
fragmented/aligned/Store/origin cases
are native fixtures, not universal formal owning witnesses.

Recovery starts from arbitrary saved words, not an assumed valid image. Its
prefix invariant proves each reclaimed Runtime run starts at the cursor, and
preserves separate adjacent Store runs. Accounting defines cardinality per page,
independently of the packed scan. Its input requires bounded committed count and
free padding; a checked saved-valid client establishes those conditions.
See [recovery](workstreams/recovery.md) and [accounting](workstreams/counting.md).

Checked clients also connect initialization to validation and marking to the
concrete packed partition. Positive images and malformed-image witnesses check
that the logical admissions are meaningful; they do not manufacture physical
permissions. The actual production capacity is 98,304 pages, not a reduced arena.

Loop variants check progress. Whole-function termination is checked for the
eligible table queries, nearest-boundary search and pure transfers. Operations
that depend on missing standard min/max, iterator or Try termination contracts
retain partial-correctness scope. No termination waiver is introduced.

## Primitive and target boundary

The private `PhysicalState` borrows a nonduplicable `Perm<*const [u8]>` over
metadata **[512,65536)**, with an independently bound physical count. Its word
view decodes little-endian bytes without an aligned u64 cast. Indices below
512/8 are virtual zero padding, not observations of Store roots. Real root
preservation follows from disjoint authority, rather than padding values.

The [fixed native constructor](workstreams/resources.md) starts from an actual
exclusive byte image, splits root/metadata/payload permissions and retains a
shared root loan through actual source-erased initialization, optional Store
claim and installation. Current and ultimate payload/control frames reconnect
the final bytes to the original owner. A dirty three-page witness checks cleared
allocation endpoints and untouched root/neighbor bytes. This proof-side
BorrowedBacking owns one quiescent payload slice; it is not SDK bootstrap or
arbitrary live application-payload admission.

The [claim handoff](workstreams/initialization-handoff.md) exports the exact
ordered zero request on the previously exposed Store prefix, and initializes
the returned Store run using clearing plus conditional fresh-growth zeros.
Runtime allocation and explicit handout conservatively invalidate clean flags.
The flags/events are ghost data; they do not promise zero bytes after caller
writes. Concrete native zero bodies are separately checked using the named std
Copy-fill contract.

Generic raw reads/writes, pointer observation/addition, metadata memset,
payload zeroing and pinned exact/failure-atomic growth remain explicit physical
TCB. Separately checked concrete methods qualify matching laws by source review;
they do not mechanically replace the generic trusted leaves. The pinned growth
subclass is stronger than production Backing, which permits native relocation
when loans have ended. `page_count >= 1` still requires an already exposed live
control page. Built-in Vec/Wasm admission, empty provisioning, moving growth,
actual VM/world authority and typed callback transport remain open. A pure
receiver-only page function cannot model changing memory for unit WasmBacking.

Six narrow comparison imports require fresh actual-source Kani results, matching
native targets, checked model correspondence and derive-body checks across the
three pinned compilers. Two numeric imports additionally qualify actual
`u64::count_ones` and division rounded up by 32 over their full native domains.
Kani and Creusot consume the same ordinary oracle bodies; checked shadows connect
those bodies to mathematical cardinality and wide rounding. Unchecked oracle
calls, aliases and function pointers are rejected by the source audit.

Every consumer freshly checks all seven producer/control suites and their
source/report hashes. These imports remain explicit cross-verifier assumptions;
the tools do not share a proof kernel. A narrow audited `Option::is_none_or`
stdlib declaration is also trusted. See [composition](composition.md).

The [frontend qualification](creusot-toolchain.md) covers the pinned verifier
extensions, including exact tail-loop target correspondence. Production bodies
are not rewritten to hide unsupported operations. The verifier, compilers,
standard specifications and solvers remain trusted components. Native proofs
do not establish wasm32/wasm64 ABI, pointer provenance, flat-address lifting,
IC execution or upgrade quiescence.

## Other checked layers and remaining work

The [Verus proofs](../proofs/page-pool/verus/README.md) establish 32 mathematical
word obligations and 12 abstract authority obligations. They are not silently
imported as axioms into the source proof. The actual claim/recovery/accounting
methods above have their own checked connections and arithmetic lemmas.

The [allocator refinement](workstreams/allocator-refinement.md) checks actual
geometry helpers, metadata producers and the complete coalescing/insertion
fragment with real owning clients. Its seven cross-verifier leaves remain
explicit. [Global bins](workstreams/global-bins.md) cover both heap policies and
a separate conditional history model. Complete acquire/release, physical span
ownership and search completeness still require composition. The [slab checks](workstreams/slab.md)
retain their stated local-list and ordinary-Heap class-zero bounds. The
[sixth batch](../../research/verification/qualifications/batch6.md) adds same-execution universal split/coalesce
contracts, selected two-policy allocation/nonfinal release and facade paths,
larger native stable I/O windows and retained-region projections. Each retains
its physical ownership, target and representation boundary. The known
[LINK verifier discrepancy](workstreams/slab-release-batch6.md) remains
unqualified; no downstream import may consume that diagnostic.

The [platform](workstreams/platform.md) and [target](workstreams/targets-config.md)
checks distinguish native arithmetic, real target compilation and one actual
PocketIC wasm32 saved-header example. They do not prove general Wasm execution.
[Stable bytes](workstreams/stable-bytes.md) have full scalar bounds/operands but
explicitly finite byte windows; exclusive stable authority and Hylix/Minima
ownership remain separate. Consumers may reuse only matching guarantees.

## Bugs and runtime cost

The unsafe growth contract was clarified in SDK `ff9fdbd3`; its allocator
instructions and layout did not change. A separate concrete
[native image bug](workstreams/native-image.md) was fixed in SDK `409a7176`:
partial-page images are rejected before retained initialization can expose an old
tail byte in a new Store page. All 44 actual platform unit tests pass.
That guard runs at VecMemory initialization, not per allocation. Normal Wasm
retained-provider bodies are unchanged; no matched performance measurement is
claimed for the repair.

All proof source and annotations stay outside normal SDK builds. They add no
runtime proof checks, allocations or stored metadata. Fresh report membership,
all imported goals and deliberate bad-case rejection are mandatory. Generated
solver output is removed after concise findings are preserved.
