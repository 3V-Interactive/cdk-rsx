# Minima clear-call and page-publication protocol: batch 9

Base factory `42ccba52`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The final qualified source is
factory `9bc335835778cac88273728ac88b649aa0f307e5`, with the same SDK. Later
Markdown does not relabel that execution. No SDK/runtime code or tool pin changed;
the confirmed runtime-fix counter remains **2**.

## Qualified export and explicit physical gap

This is a **conditional call-protocol and metadata result**, not a completed
physical page-clearing or whole-engine ownership theorem. The runner stages the
unchanged complete actual `Shared::clear` and `Shared::claim_pages` bodies from
[Minima storage](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-engine-minima/src/storage.rs#L879),
with actual Slot/Page, PageDirectory, PageSink and both private destination
implementations. It checks these exact source bytes again at consumption.
Only the allocator parameter uses Global in place of Nyxus, and the unused
Shared receiver representation is a type shell for these two static methods.
No Root/RefCell adapter is replaced inside either checked body.

The verification-only [MemoryCalls model](../../proofs/minima-publication/kani/support.rs)
records successful Memory operations and owns **no physical bytes**. Its write
adapter chooses a universally arbitrary in-range source position and proves
that byte is zero at every actual clear call. It assumes no byte content. The
caller proves exactly sixteen writes, each of length4096, at every indexed
node of physical page1, covering exactly `[65536,131072)`. The complete
`claim_pages` result then establishes:

- Reused page generation increments without wrapping, including MAX-1→MAX,
  while the separately live neighboring slot's generation/membership is framed.
- Both the actual Collection PageDirectory and Hylix retained Vec receive the
  exact Page once, after all sixteen successful clear calls. A counter-only
  observer records completion **before** forwarding the real `push_page`.
- Existing Hylix entries are preserved, no physical grow call occurs for reuse,
  and the real reserve operations execute before publication.
- A valid free-list seed plus a huge real-geometry request fails capacity
  arithmetic before any destination reservation, write, growth or publication.

This recorder/forwarder instantiation is not a generic theorem for arbitrary
Memory implementations. Physical reuse needs an established correspondence to
the exact write-effect law and a nonreturning abort on write failure.
The imported unsafe Memory law still has to connect each successful write to
exact physical byte effects on one exclusive initialized image. Thus the call
ranges/zero inputs identify the missing byte-effect interface, but this result
does not itself prove every payload byte is zero or frame physical neighbors.
The real same-image byte attempts below remain unqualified. Constructing the
physical stable authority, actual Rc/RefCell lifetime handoff, fresh growth,
Block issuance, shared page partition and arbitrary histories remain open.
Native64 compiler/std/Kani memory semantics and allocation success remain trust.
This does not establish compiled Wasm, IC semantics or rollback.

The first three positive callers use supplied two-slot metadata and one reused
page; generations retain their full u64 width. High-generation seeds are
conditional components, not a history of 2^64 allocations. The rejected caller
uses valid free-list metadata and `u64::MAX / NODES_PER_BLOCK + 1` requested
pages. It does not require an exhausted generation linked into an otherwise
invalid free list. The successful writer's zero-input assertion is deliberately
absent from that no-call caller's required manifest: it is unreachable there,
not a proved byte fact. All generated safety checks remain in its report.

## Actual qualification

The [runner](../../tools/minima_publication.py) uses the existing corrected,
content-authenticated Kani profile, normal90-second harness limits and unwind40.
Pointer, bounds, safety and unwind checks remain enabled. The independently
[declared source inventory](../../tools/minima_publication.toml) binds complete
proof files, harness/helper assertion and cover identities and exact locations.
Original receipts, source/SDK identities, parsed manifest, exact selected stage
and tools are rechecked after every actual run.

The complete `all` invocation at `9bc33583` exits **0**. Four positive harnesses
pass **27 authored assertions and seven required covers**; generated safety
checks are retained separately. These counts are not a coverage percentage.

| Actual component | Authored assertions / covers | Ignored output ID |
| --- | ---: | --- |
| Complete clear call ranges and zero sources | 5 / 2 | `minima-publication-20261106T140058Z-clear-519f93f1` |
| Actual Collection destination publication | 8 / 2 | `minima-publication-20261106T140108Z-collection-78491f7a` |
| Actual Hylix linear destination publication | 9 / 2 | `minima-publication-20261106T140120Z-linear-92c47829` |
| Capacity preflight, no effects/reservation | 5 / 1 | `minima-publication-20261106T140134Z-rejected-96f07206` |

Three independent controls each exit1 with only their designated authored
assertion failing at its exact file/line/column; every required cover is reached
and every other check passes or is unreachable:

| Control | Ignored output ID |
| --- | --- |
| Claim that the final clear call is omitted | `minima-publication-20261106T140142Z-omission-1c8b75f8` |
| Claim that the live neighbor's generation changes | `minima-publication-20261106T140151Z-neighbor-e167a768` |
| Claim that collection publication precedes all sixteen writes | `minima-publication-20261106T140201Z-ordering-54d63509` |

The separate body admission control changes only the actual clear offset to
`(node + 1) * NODE_BYTES`, rehashes the stage, then is refused by canonical source
admission: `minima-publication-20261106T140055Z-body-control-99911d21`.
That refusal is a source-binding test, not a semantic proof. The positive
observer proof establishes the ordering; final-state equality alone would not.

All ten focused [runner tests](../../../tests/verification/test_minima_publication.py) pass.
They cover exact complete-body extraction, actual destination forwarding,
research/default separation, explicit no-byte model scope, source/symlink
mutation refusal, full authored inventories and negative-location substitution.
Final reconsumption at the frozen source checks all seven report sets, original
source/stage/tool bindings and exact semantic controls. No compiler or prover
was rerun by that later reconsumption.

## Separate complete-SDK native byte witness

The [native client](../../proofs/minima-publication/native/main.rs) executes the
complete actual SDK with real Rc/RefCell, retained metadata and a sole VecMemory
backing. A counter/trace observer owns no bytes. It dirties an entire physical
page, preserves a separately live full-page neighbor and header page, and
reuses that same physical page first through the actual Collection directory,
then through the actual Hylix linear directory. It reads **all65,536 bytes**
after each clear, verifies all sixteen exact write ranges and no physical growth,
and checks every neighbor/header byte remains intact. The provider drops once.

`stable-authority-20261106T140047Z-native-5355ea57` passes, including its exact
Block-move E0382 compiler control and duplicate-Hylix-view protocol control.
The successful native process exits0; the deliberate duplicate-view panic and
compile rejection exit101 at their designated sites. Its native record SHA256
is `6a4b6120fb98acb8cf042f61ab38c9713eec9c3ce1002077c584a1535992fe62`.
It binds369 source inputs and13 artifacts, including the compiler, locked offline
dependency graph, executable and outputs. All artifact bytes were rechecked.
This finite full-copy execution complements the formal call model; it is not a
universal proof of physical byte effects or IC/Wasm refinement.

## Refused and unqualified attempts

The initial full native-image proof attempts retain the actual three-page
object, arbitrary u16 payload/header/neighbor offsets and complete source loop:

| Factory / output | Frontier |
| --- | --- |
| `bf0c06bc`, `c72dd56d` | Real slice-copy byte effects reached normal90-second cap |
| `56dc61af`, `b4f9cdd9` | Direct native memcpy byte fixture also reached that cap |
| `265bb845`, `c7fa03b3` | Lawful full-byte comparison/memset specialization refused on memcmp unwind40 |
| `8914b8f2`, `3ff986e7` | Per-call universally checked uniform-input/full native-fill refinement also reached the90-second cap |

None is a positive proof or a confirmed runtime defect. Budgets, safety checks
and geometry were not weakened. The remaining full-image harness is explicitly
`byte-clear-research`, outside the default qualified cohort. It is reproducible
research source, not an imported producer or backend theorem.

The first call-model cohort at `c8812042` stopped at required semantic inventory:
its rejected branch made the successful writer's assertion unreachable. That
cohort is not a complete `all` pass. The final source uses the valid capacity
caller and requires only facts that caller actually establishes, while retaining
all generated checks. Earlier individual successes keep their original source.

Reproduce using the already provisioned read-only tools/private caches:

```sh
python3 -B tests/verification/run.py test_minima_publication
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/minima_publication.py all
# Unqualified physical-byte frontier, separate from all:
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/minima_publication.py byte-clear-research
```

Native qualification alone reads the pinned product environment using the
existing installed compiler and private offline Cargo home. Kani does not source
that environment or invoke setup/install/update. No runtime representation,
extra owner registry, journal, continuation migration or performance result is
introduced. Raw results remain ignored for integration review; authored source,
controls and these scope notes are committed.

## Final source-separated replay and integration

The later clean factory `4be1c832124ba72efca68e62ac44f0c3379c4319` separates
unqualified physical-image research metadata from the byte-free recorder scope.
Its fresh complete `all` invocation exits zero; each positive Kani child exits
zero and each designated logical-negative child exits one:

| Action | Final output ID |
| --- | --- |
| Clear protocol | `minima-publication-20261106T140758Z-clear-58f23bd3` |
| Collection publication | `minima-publication-20261106T140807Z-collection-b314613e` |
| Hylix publication | `minima-publication-20261106T140820Z-linear-859410d4` |
| Valid capacity refusal | `minima-publication-20261106T140833Z-rejected-9477d834` |
| Omission negative | `minima-publication-20261106T140842Z-omission-9b84ee16` |
| Neighbor negative | `minima-publication-20261106T140850Z-neighbor-e4416a73` |
| Publication-order negative | `minima-publication-20261106T140900Z-ordering-57adf78b` |
| Exact body rejection | `minima-publication-20261106T140755Z-body-control-c58b9cbc` |
| Complete-SDK native complement | `stable-authority-20261106T140747Z-native-2f2a7cfb` |

The native record SHA256 is
`c0e72ca762d33a50ee288e317c3e122546c06046b9a75fff9543499a073641a2`.
Its positive child exits zero, duplicate-view child exits 101 at the exact lease
refusal, and the ownership compile control has Cargo exit 101 with the exact
E0382 diagnostic. Root independently reconsumed all original source/stage/tool/
manifest/report bindings, the body mutation, native compiler/Cargo/environment,
1,217 dependency files and every recorded artifact/negative identity. All ten
focused tests pass after merge. The earlier cohort is not relabelled, and this
replay does not extend the conditional recorder scope into a generic Memory,
physical-byte, real Rc/RefCell or complete engine theorem.
