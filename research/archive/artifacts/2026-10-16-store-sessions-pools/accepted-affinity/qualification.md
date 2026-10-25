# Qualification: accepted Store with bounded sequence affinity

**Passed on 16 October 2026.** The final format-8 Store includes bounded read
windows, immutable query authority, private sequence pools with a separate active
allocation slab, ABI-2 mixed object layouts and bounded sequence index/chunk
allocation affinity. The complete native/build and
actual-PocketIC qualification below used the selected final implementation.

`qualification-source.json` and its source archive identify 253 source,
configuration, tool and harness inputs. Every hash still matched after execution.
The ordinary app and low-level builds also independently compared their complete
source manifests before and after compilation. `execution-provenance.json`
hashes both executed native harnesses, PocketIC 16.0.0, all final reports/logs,
and the two archives containing the 13 installed Wasms and their build manifests.

| Check | Result |
| --- | --- |
| Workspace all features | 550 passed; three ignored documentation examples |
| Shop V1 | Four passed |
| Store without derive | 278 passed |
| Actual-build static contracts | 75 invalid programs rejected; four valid controls passed |
| Wasm64 authoring contracts | Three invalid programs rejected; one valid scoped program compiled |
| Formatting and source policy | Passed |
| Four application canisters and async fixture | All passed on newly built Wasms |
| Low-level IC qualification | All passed, including the strengthened mixed-object/pool fixture |

The 832 native executions overlap across feature configurations; they are not
a count of distinct behaviors. The earlier pre-affinity native attempt exposed
one stale test that
corrupted a canonical field tag at a hardcoded offset. ABI 2 had replaced that
object framing. Its replacement derives the compiled offsets and corrupts an
actual bounded string length and dynamic-tail descriptor, retaining both
negative checks. The failure log is preserved as `../native-all-attempt1.log`.
`../pre-active-slab/` retains the otherwise successful intermediate native/build
pass. The logs in this directory are a fresh complete rerun after the final bounded
sequence-affinity integration. The successful pre-affinity reports, Wasms and
source snapshots in the parent directory remain unchanged.

## Executed checks

- Workspace all-features, Shop V1 and Store without derive: generated authoring,
  both placements, graph ownership, upgrades, collection behavior and allocator
  invariants. Run with the workspace-pinned compiler.
- Actual-build negative/positive codec contracts, Wasm authoring contracts,
  formatting and source/naming policy.
- Fresh ordinary wasm64 apps in PocketIC 16: Shop's composed V1-to-V2 conversion,
  unchanged-contract binary upgrades, mixed-placement data, root service binding,
  quiescence and callback-trap recovery.
- Fresh low-level IC suite: actual actor installation/DTS, queued calls, late
  conversion failure restoring both arenas and old binary, allocator reuse,
  malformed anchors/source contracts, nested graph/backlog scaling and sparse
  retained/stable addresses above 4 GiB.
- Read-only review of safety boundaries; the final provenance review is recorded
  separately in the parent `review.md` and the accepted benchmark review.

## Bounded sequence affinity

Sequence index nodes use the chunk slot class only when the compiled chunk size
is between 256 and 512 bytes, inclusive. Other profiles retain compact 256-byte
index slots. The added native boundary test covers fixed 7-, 8-, 15- and 16-byte
objects plus externally stored 1-KiB values in retained and stable placement,
including repeated growth/drain, reopen, stale cursors, exact slot-class
accounting and complete retirement. These are allocation-policy tests; they do
not claim that every workload has fewer physical page faults.

The 253 frozen inputs include the three crate README files embedded through
`include_str!`. The actual app/IC before/after source manifests include those
inputs as well. The same accepted Store source is used by the separate frozen
performance cohorts.

## Strengthened actual-IC fixture

`ver1/canisters/memory-demo/src/typed_projection_probe.rs` remains a qualification
fixture, separate from normal application roots. Its two private module records
use retained and stable placement. Each record includes fixed control fields,
an inline bounded dynamic payload, a separately referenced variable Cell,
duplicate child references and a Deque.

The fixture changes a fixed scalar without changing its dynamic neighbor; grows
and shrinks the inline payload through 1, 32768, 0, 4097 and 17 bytes; and verifies
the complete payload and adjacent sentinel after every step. It replaces one
duplicated child reference, moves the old final attachment within one scope and
then removes it. The old child must be rejected after finalization, while the
new child remains attached twice.

Each Deque begins with 768 entries. One mutation removes 512 and adds 512,
crossing sequence chunk and private slab boundaries. Every resulting value is
checked. Native pool tests separately establish actual slot reuse, ownership and
rejection of forged public block handles; the IC fixture tests collection-level
behavior under the platform's rollback and upgrade semantics.

A late explicit trap follows all these changes. The harness compares logical
state, the entire exposed retained Store extent and the complete stable image
with their pre-call values. This comparison excludes the retained platform
anchor, transient runtime and spare Wasm capacity. A successful retry survives a
changed-binary keep upgrade; another mutation after upgrade exercises restored
mixed objects, references and sequence reuse.

The fixture passed for both placements. Each snapshot checks all 768 sequence
values; each mutation removes and refills 512 entries. The pre-trap exposed
retained Store extent is 1,077,248 bytes and stable memory is 1,114,112 bytes.
Both images were restored byte-for-byte. The old child handles were rejected
after their last persistent attachment disappeared.

## Installation, runtime and scale

Shop's generated hooks passed composed V1-to-V2 conversion. Quickstart, Workflow,
World and the mixed-field probe passed changed-binary, unchanged-schema upgrades.
All app Wasms contained exact generated Candid metadata and SIMD operators.
The async fixture passed competing ingress, 64 callback-trap recovery cycles,
the pending-call upgrade gate, stopped/drained upgrade and timer reconstruction.

The actual actor conversion used **4,104,926,853 instructions across three
scheduler rounds**. An update submitted during the pause waited and executed
against V2; a query observed the old snapshot. A separate late failure after
conversion and cleanup restored both saved backing images and the old executable.
Successful conversion returned with no pending conversion or reclamation work.

The nested read over 1,024 children used 1,391,322 sampled instructions with
zero, 1,024 or 8,192 pending retirements, after binary replacement and after
draining the backlog. Store open remained 241,526 sampled instructions. These
are the existing controlled no-global-scan qualification, not random-workload
or complete replicated-message costs. Sparse retained and stable addresses above
4 GiB also passed; this does not qualify fully populated multi-GiB heaps.

## Evidence boundaries

Performance runs belong to the separate measurement owner and dated benchmark
report. Native byte/read/allocation counts are structural diagnostics, not IC
instruction or physical-page-fault measurements. Current fixture schema changes
are prototype changes; no backward-compatibility migration is introduced.
