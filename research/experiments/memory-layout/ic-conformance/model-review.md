# Python heap-model conformance review

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

Reviewed snapshot `e25aacaf30ab986d62a5d0fc99718fd612b870e8`;
`model.py` SHA-256 `f6a8cec5680c581f704dc0ac18e2f23a9f337bc881eeacf795fd2fbbb5b4a442`.
[heap_probe.py](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/ic-conformance/heap_probe.py) and [heap-results.json](heap-results.json) record
the exact model, probe, contract, calibration and recheck-document hashes.
No Cargo, PocketIC, replica-source execution, production edit or commit occurred.

**Verdict:** the supported successful-replicated heap range model conforms to
the verified Linux first-access/first-write mechanics. No new page-accounting
defect was found. Two input-boundary gaps admitted misleading external traces;
the parent corrected them after the frozen probe. Existing self-copy overestimation is
an explicit model limitation, not a newly discovered arithmetic error.

## Independent checks

The oracle enumerates every byte in each small range and derives read/access/
dirty sets independently of `model.region_range` and `PageSets`. Every prefix
is compared with `Execution.record` at both 4 KiB and 64 KiB geometries. A replay
observer additionally recounts every actual allocator/payload/copy touch in one
joint set without substituting category sums. Fifteen primitive cases include
300 deterministic boundary ranges; eight replay cases cover the public trace
path, metadata, copies, reuse, setup exclusion and independent canister spaces.

| Transition | Added heap projection | Result |
| --- | ---: | --- |
| Cold one-byte read | 80,000 | Pass |
| Repeat read or another 4 KiB bucket in the same 64 KiB region | 0 | Pass |
| First write after read | 80,000 | Pass |
| Write first | 160,000 | Pass |
| Repeated writes or later reads | 0 | Pass |
| Two-byte access crossing 4 KiB only | Read 80,000; write 160,000 | Pass |
| Two-byte access crossing 64 KiB | Read 160,000; write 320,000 | Pass |
| Empty range | 0 | Pass |
| Distinct source/destination regions, 4 KiB copy | 240,000 | Pass |
| Overlapping copy within one region | 160,000 | Pass |

The same persisted byte was read in seven distinct entries: committed update,
timer, heartbeat, self-call receiver, reply, reject and cleanup. **Each entry
pays 80,000 again.** The corresponding write-first sequence pays **160,000 per
entry**, despite previous entries having written the same object. Repeats within
each entry pay once. Ordinary-function, direct-export-call, future-poll and DTS
markers inside an entry do not reset its sets. These test caller-supplied
physical `begin`/`end` boundaries; descriptive phase labels do not discover IC
execution boundaries automatically. DTS slices must stay inside one entry.

The result agrees with [the heap recheck](../../page-profiling/heap-charge-recheck.md),
which pins the tracker, Linux price, counter-debit and execution-instance paths.
Addresses here are offsets from Wasm linear-memory zero, including offsets above
4 GiB, never raw host virtual addresses or allocator-relative coordinates.
No immediate instruction-limit trap is simulated at a touch; ordinary Wasm/API
costs and metering checkpoints remain outside this projection.

The probe replays **44 existing calibration rows / 132 paired differences** from
the saved [16.0](../../page-profiling/calibration/pic16-results.json),
[16.1](../../page-profiling/calibration/pic161-results.json), boundary, high-address
and copy packets. Forty-two rows match all paired deltas. The other two are the
documented identical-address copy case: the logical model predicts
`[160000, 0, 160000]`, while the saved native deltas are `[80000, 0, 80000]`.
This comparison uses identical-operation first-minus-repeat differences;
it does **not** compare logical fees with complete Counter0/body totals.
Actual unchanged stores still pay first-write fees, as repeated committed
fill/store calibration entries show; self-copy is a specific optimization.

## Concrete input-boundary findings

**Actual validation/reporting bug:** `begin.canister` accepts integer `0` and
string `"0"` as distinct allocator keys, then [output serialization](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/model.py#L850)
uses `str(canister)` for both. A four-operation allocation trace with one
16-byte object in each reports only one object and 16 bytes instead of two and
32. Minimal fix: require one documented canister-ID representation, preferably
nonnegative integers with booleans rejected, before creating an execution.
This does not affect the built-in generator's integer IDs.

**Scope-hardening gap:** replay ignores unknown fields. Annotated stable
alloc/read/write/copy, `api:"query"`, trapped/`committed:false` end, a new
`begin` labeled as a DTS continuation, and a read carrying another canister ID
are accepted under ordinary heap-success semantics. Explicit `stable_read` or
`trap` kinds, nested entries, reused execution IDs and genuinely unknown local
objects already fail. These annotations are outside the documented input
contract; their acceptance is not evidence that generated traces have wrong
costs. Minimal fix: a closed event-field schema preserving existing descriptive
`phase`/`time` fields, plus a machine-readable scope receipt declaring Linux
logical heap charges, successful physical entries, and unsupported stable/query/
failure/DTS-boundary inference. Validation remains unmetered host assurance.

In particular, no stable-call result is validated by this heap oracle:
[stable helper/bytemap/native tracking](../../page-profiling/stable-charge-recheck.md)
cannot be represented by a flat heap read fee.

Run `PYTHONDONTWRITEBYTECODE=1 python3 research/memory-layout/ic-conformance/heap_probe.py`
against the frozen source to regenerate the original receipt. Preserve it when
checking later fixes, because the invalid-input outcomes should become errors.

**Fix independently rechecked:** model SHA-256
`f830e188c30248c42a9eee11757a819b1fc67021c814e1072105576b85340f69`
rejects all 14 invalid-input cases. All primitive, replay and calibration
outputs remain identical to the frozen receipt; no supported fee arithmetic
changed. The original `heap-results.json` was preserved unchanged.
