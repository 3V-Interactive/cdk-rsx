# Same-image sparse payload composition (B10-1)

Qualified on 6 November 2026 against SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This changes no SDK code,
representation, runtime check or toolchain, and makes no performance claim.

The export connects the actual sparse metadata query to the same initialized
physical Vec owner, ends its metadata loan, then obtains safe mutable payload
loans and rejoins their byte frames into the ultimate Vec. It is a proof-side
owning composition. The complete production `VecMemory::bounds` /
`check_range` / direct-callback connection through `Vec::as_ptr` remains open.
The batch-9 root-only result is neither imported nor relabelled as this theorem.

## Source and owning contract

The [runner](../../tools/sparse_payload.py) stages the complete original Pool and
exact VecBounds comparison targets. The checked query and its transitive pure
helpers come from current authored source, with strict executable erasure and a
fresh complete goal inventory. It imports no historical core/query producer map
or deleted batch-9 receipt. Unrelated initializer, claim/release history and
resource-provider contracts do not enter the checked call graph.

The unconditional [caller](../../proofs/sparse-payload/creusot/owner.rs) builds a
fully initialized, explicitly specified five-page byte image: Control page 0,
Store page 1, Runtime page 2, Store page 3 and free page 4. Pages remain the actual
65,536 bytes; the root is 512 bytes, `MAX_PAGES` remains 98,304 and production
table geometry is unchanged.
This fixed source is supplied context, not a proved production initialization or
allocation history. The native companion compares every fixture byte against
full production initialization plus three real claims, validates it and reopens
it. That construction correspondence is finite native evidence.

Extent comes from the actual Vec length. `Perm::from_ref(&image[..])` supplies a
real shared permission, split into root, metadata and payload parts. The exact
metadata origin and header/owner words are checked before consuming the actual
non-root Store query result. All these loans and the query descriptor end in a
lexical scope before mutable payload access. The later slices come from the
original Vec through safe `split_at_mut`; neither a numeric address, Copy
descriptor nor successful boolean creates permission. No `Vec::as_ptr` origin
law is added.

The owning mutation selects the single byte at `PAGE_BYTES + 7`, using its
checked endpoint and admitted range. Before that callback, the caller sets root
byte 0 to `0x5a` and Runtime-neighbor byte `2 * PAGE_BYTES + 7` to `0x77`.
Both references remain live and usable across the selected Store-byte mutation.
Ordinary Ok and Err outcomes preserve those live values, retain the callback's
write and carry the expected result. A checked pure `join_frame` lemma transports
the actual split subsequences and local complements through head, payload and
whole-Vec joins. Its premises contain no physical ownership or callback promise.
The ultimate Vec equals the initial image outside those three intentional write
positions. Returned Err is not rollback.

The general checked query preserves the production root/control, Store,
Runtime/free-hole, reversed-range, extent and empty-boundary rules. Empty ranges
at page boundaries touch no owner; empty ranges inside Runtime/free pages still
reject. The caller also checks native addition overflow. These query contracts
do not establish the complete production u64 `check_range`/callback bridge.

The live formal neighbor begins at Runtime page 2. The
[native public-callback companion](../../proofs/sparse-payload/native/main.rs)
uses a Store neighbor at page 3, checks Runtime refusal, compares complete byte
complements through Ok/Err writes and reopens the resulting image. Those scopes
remain distinct.

## Frozen qualification and controls

The original positive, native, origin/Err/Ok controls and standalone erasure
control belong to factory **`f4bce4af83c6a24f1946f9a29ffa25cfe2ac2927`**.
The repaired frame control alone belongs to factory
**`4d26e721f0de06fa78996e9b4df4613eff6abaf7`**. Both use the SDK revision above.
This later notes-only closure is not a new qualification.

Every non-erasure formal action independently inventories all **43 raw theories**:
22 checked report files with 84 complete main-and-imported goals, plus 21
explicitly unproved original/derive files containing 26 goals. Those unproved
program helpers remain unavailable to checked clients. Counts below are separate
scopes, not additive coverage percentages. Output IDs are relative to this
worker's original ignored `verification/tmp/` beneath
`playground/verification-20261106-10/sparse-payload/`.

| Original action | Checked result | Output ID |
| --- | --- | --- |
| Positive, factory `f4bce4af` | 22 reports / 84 goals / 259 closed leaves / zero open; translation/prove 0 | `sparse-payload-positive-8a40715f` |
| Full native source/constructor/direct-callback/reopen, `f4bce4af` | Compile/run 0; original executable, logs and sentinel bound to source/compiler | `sparse-payload-native-95844d34` |
| Wrong physical origin, `f4bce4af` | Complete 22/84 context; 257 closed / exactly one designated open; translation 0, prove 1 | `sparse-payload-origin-9e2914fe` |
| False ordinary-Err rollback, `f4bce4af` | Complete 22/84 context; 262 closed / exactly one designated open; translation 0, prove 1 | `sparse-payload-error-549170cd` |
| False Ok effect, `f4bce4af` | Complete 22/84 context; 263 closed / exactly one designated open; translation 0, prove 1 | `sparse-payload-success-af5c808e` |
| Changed query executable body, `f4bce4af` | Exact strict-erasure target rejection; translation child 1, action 0 | `sparse-payload-erasure-4fe7b6c9` |
| Original false frame, `f4bce4af` | **Refused**: 261 closed / two open, one for each result path; no accepted negative qualification | `sparse-payload-frame-67c0321a` |
| Repaired false frame only, factory `4d26e721` | Complete 22/84 context; 262 closed / exactly one designated open; translation 0, prove 1, action 0 | `sparse-payload-frame-0a9dffe0` |

The original `all` invocation exited 1 at its two-open-leaf frame-control gate;
it did not reach erasure. Erasure subsequently ran separately at the unchanged
original factory. After integration independently approved those originals, the
only code change was one frame-control template line: condition the false claim
on the reachable Err path. The positive theorem still covers both results.
All other function/command ASTs, targets and canonical positive/native/origin/
Err/Ok/erasure stages remained byte-identical. Only **FRAME** ran at `4d26e721`.
There is no claim that the current `all` command ran or passed.

All 75 focused/shared tool tests passed at the original producer. All eight local
staging/mutation tests passed after the one-line repair. The integration owner
independently reconsumed original sources, stages, tools and process records,
enumerated exact temporary Coma copies, checked all report populations and native
artifacts, then separately approved the repaired frame. These audits ran no new
compiler, SMT search or native witness.

## Original artifact identities

The following author-local maps retain original receipt, report and inventory
hashes. They are review aids, not new checkpoint seals, host attestations or fresh
builds. All paths are under the original worker's ignored `verification/tmp/`.

| Map | SHA256 |
| --- | --- |
| `sparse-payload-completed-artifacts.json` — original positive/native | `69600d951118cddf8509ca8eed6ed3a2929cfe1d41a607aa126ad0c482336f48` |
| `sparse-payload-f4-control-artifacts.json` — original controls and refused frame | `4d3e0cc278f4d79f4f605c272f0fd828162aeb5a6a9903942cff96c79a18fe15` |
| `sparse-payload-frame-repair-identity.json` — exact one-line change and unchanged-stage checks | `be59e6e6a13b47d1a6f93ac1beb14bc62024ef39c0ccb2790a0f01daa43b0c5e` |
| `sparse-payload-frame-repair-artifacts.json` — new frame-only producer | `dcb23ea5493fc393b31a52a67531143c940127100a006c6551f705c25ad9e2f7` |

Original positive `qualification.json` SHA256:
`058d8245c6fc2d20d4580b4fa2a722dcff41c3dfd5247ca3cab8f107da142a00`.
Original native `native.json` SHA256:
`e19c99f8224b6f7750c201d00ca457e37cd61701b3c5ca52088556f78bb1bfda`;
its executable SHA256 is
`dae189e2be44a67e43195d9e46f6ec4fda86717ad71de203e452435247271381`.
Repaired frame `qualification.json` SHA256:
`e5dda067fba0cd0112085f969a8876f156e648b4dd7162f71a9f1a03d66356a7`.

Generated evidence remains ignored for owner-managed cleanup. These historical
absolute-path receipts cannot qualify a relocated checkout or later source.

## Trust, bounds and remaining frontiers

The contracts cover normal return on native64 little endian. Compiler/verifier
correctness, the pinned
frontend and standard permission/reference, slice, allocation and pointer
semantics remain trusted. The query has one explicit raw-read leaf: its exact
production `read_unaligned` body requires the real metadata permission at the
correct origin. The explicit `usize::div_ceil` arithmetic law and pinned standard
trailing-zero contract remain library leaves. No whole-query, callback or
physical-owner contract is trusted; the new sequence-join lemma is checked.

Earlier mutable raw-permission projections left unqualified final-ward goals;
the qualified route uses shared metadata loans and subsequent safe Vec borrows.
Inline head/payload/whole complements initially remained open; checked local
snapshots and the pure join lemma close those exact obligations. Failed or
interrupted attempts are not positive producers. Normal prover caps and tool pins
were preserved; approved scheduling changed from one to four proof jobs.

Optional metadata-prefix experiments remain explicitly unqualified and excluded
from default acceptance: an initialized 648-byte prefix with descriptor count 5
owns no five-page image, constructs no valid full VecMemory and grants no payload
reference. No large constructor or five-page Kani callback timeout was retried.

Production constructor/history and general saved-image validation, the complete
VecMemory/as_ptr callback route, dynamic RetainedBounds regions, relocation,
growth/release/reentry, arbitrary allocator histories, general Rust provenance,
Wasm/IC execution and installed upgrades remain outside this export. There is no
runtime registry, rollback journal, SDK refactoring or application-memory
substitution. Synchronous ownership, no loan across await and IC rollback policy
are unchanged; no SDK/runtime fix is counted here.

For fresh reproduction with preprovisioned private tools, run the individual
`native`, `positive`, `origin`, `error`, `success`, `erasure` actions at the original
factory and `frame` at the repaired factory using
`python3 -B verification/tools/sparse_payload.py ACTION`. Tool tests use
`PYTHONPATH=verification/tools python3 -B -m unittest test_sparse_payload test_vec_bounds test_creusot_report test_creusot_diagnostics`.
