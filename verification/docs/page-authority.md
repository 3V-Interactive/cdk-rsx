# Page-authority verification

The fresh integration at factory `fc2548d6` and SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4` passes **148 proof files, 519
reported goals and 2,061 discharged solver leaves**, covering **25 actual Pool
methods**. Strict source erasure is enabled. The checked target is native
x86-64 little-endian memory under the explicit resource assumptions below.
This is not a proof of the complete allocation engine or its Wasm execution.

The [parallel report](parallel.md) preserves component commits and earlier
qualification identities, including the previous 101-file checkpoint at factory
`3055228a61f24a93713692ddbf7b514c91df0c51` and SDK
`757bf506bb84c6487d6b367d56bb7f7bed96aea3`. Reported solver leaves depend on
proof decomposition; they are not a coverage percentage.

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
| `claim` | Originally free, bounded, absolutely aligned exact allocation; precise owner/head/end changes; saved-format preservation and exact growth/error count effects |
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
hypotheses. General earliest-fit optimality and an iff exhaustion theorem remain
open; see [claim](workstreams/claim.md).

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

The model uses a nonduplicable `Perm<*const [u64]>` tied to the backing identity,
with an independently represented physical count. An arbitrary ghost sequence
cannot substitute for that permission. Pinned growth/control operations require
an already-exposed, live, aligned full control page: **page_count >= 1**.
Owning initialized capacity alone does not establish that condition. Its
allocation must remain pinned and disjoint from the pool/configuration objects.
Validation may still observe a zero count and reject the saved image.

Raw word access, physical count/pointer observation, bounded pointer addition,
metadata memset and payload-zero calls remain explicit physical primitives.
Growth assumes the documented exact, failure-atomic count contract and preservation
of existing words. The zeroing bridge bounds each call's payload range and
preserves the control-page frame. The exported claim contract does not record
the zero request or prove initialized Store bytes; both that handoff and actual
payload-byte contents remain open. The [independent review](reviews/claude-foundation-20261105.md)
explains the distinction between a checked call-site condition and an exported
consumer guarantee.
The [initialization note](workstreams/initialize.md) records the exposed-page
admission correction and the open empty-memory provisioning step.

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

The [engine work](workstreams/engine.md) separately checks four actual buddy
geometry/bitmap contracts and three local bin-link contracts. Full split/coalesce,
slab, resize and arbitrary allocation histories remain open: the bounded span
research timed out and is explicitly unqualified. Native synchronization and
caller ownership/liveness of released pointers are further obligations.

The [platform work](workstreams/platform.md) checks eight native arithmetic/query
harnesses, actual Run byte geometry and both real profile constants under an
explicit Wasm primitive-count model. Actual wasm32 compilation is checked;
that is not a formal target proof. Allocating/relocating Vec operations, initial
permission construction, raw byte/word representation and payload preservation
remain open. A higher layer may reuse only contracts with matching assumptions.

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
