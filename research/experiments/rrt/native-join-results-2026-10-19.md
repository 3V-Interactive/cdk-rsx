# Pool private parallel outcomes with NativeMap

**Follow-up:** the [full IC qualification](qualification/takt-join-results-full-ic-2026-10-19/README.md)
passed and the representation is selected in `8b239b71`. The measurements below
remain the earlier isolated native screen, with their original baseline.

The isolated native engine screen supports testing this change on the IC.
Four branches over three rounds and 64 executions take 18.41% less work time;
the serial controls remain approximately unchanged. The representation removes
one resource per completed branch. It preserves application payload lifting and
owning-reference accounting. Small joins trade fewer resources for a minimum
4 KiB private slab, so the change is not an unconditional space reduction.

## Source and semantic boundary

Production candidate `4cf66eba2b74991bf1b173982d525a335e81f280` changes only
Takt's `engine.rs`, `memory/v1.rs` and `migration.rs`, plus one regression test.
It is based on frozen native control `edbcb837023b6eb8670a000ed3c4557d678d94b9`:
selected main `9b51a378` with only the qualified const-SHA research lock and a
parallel-fixture CLI. No SDK runtime, mailbox fence, discard, TinyVec, cache or
field-projection change is part of this comparison.

Previously, `Node.results` held `Map<u32, Cell<StoredOutcome<D,E>>>`. Those Cell
identities occur only at creation, ordered join reads and typed migration. They
are absent from snapshots, callbacks, tickets, contexts and physical-handler
accounting. The candidate uses `NativeMap<u32, StoredOutcome<D,E>>`, the existing
qualified private-slot collection already used for execution and node heads.
Each outcome remains an opaque `ValueSlot<D,384>` or failure containing
`ValueSlot<E,64>`. Large native slots retain the ordinary Cell fallback; dynamic
payloads keep their tracked owning references. No application `D::lift`,
`E::lift`, validation, handler or destructor is skipped by this change.

Completion retains the duplicate-result guard, insertion, checked remaining
decrement, child removal, queue condition and parent publication in that order.
Join still obtains all stored outcomes in ascending branch-key order before
loading application values, selecting the first failure or calling `join`.
Migration still preflights the batch, maps branches explicitly, lowers all
converted outcome payloads before publishing any result-map entry, and only
installs the converted root after the batch succeeds.

The private persisted contract changes: this does not accept KEEP from the old
Cell-result layout. It adds no legacy adapter or prototype-format migration.
Public workflow types, Candid, limits and business behavior are unchanged.

## Native behavior and engine screen

The pinned compiler and exclusive warm `target-terminal-nodes` target used both
checksum freshness and content fingerprints. The focused command ran 59 tests
across library, engine, typed migration, embedded/native payloads, Reactor
addresses, retention and the new parallel-result fixture. All passed. Command
wall time was 54.77 s including compilation; reported test execution was under
0.3 s. The separate release workflow build took 50.63 s.

The new test retains two completed siblings while a third waits, reopens the
Store and recovers, then checks success order or the first failure by declared
branch order. Both Data and Error contain a 1,024-byte fixed field plus 60 KiB
of dynamic bytes, exercising fallback Cells with nested owning payloads. The
test also checks immutable input, deadline, terminal node removal, expiry and
cleanup with one-unit budgets. Existing migration tests reorder completed
results together with unfinished children.

[`run-results.py`](experiments/native-head-engine/run-results.py) verifies the
exact three-file production delta and hashes of both compiled artifacts. It
executes five rotating fresh-process pairs per profile, 30 processes and 1,030
rows altogether. Each fixture asserts exact payloads, branch order, zero
logical/physical tails and bounded cleanup to the initial resource count.
Storage columns are compared separately rather than treated as workload.

| Native profile | Candidate/control work | Work + cleanup |
| --- | ---: | ---: |
| Serial, one execution, 16 trials | 0.998772 | 0.998625 |
| Serial, 128 executions | 1.000289 | 1.000198 |
| Four-branch parallel, 64 executions | 0.815864 | 0.818680 |

These are medians of five paired ratios, not IC measurements. Parallel work
ratios range from 0.7973 to 0.8572. Serial profiles include tiny, 304-byte native
slots with external bytes, and 1,024-byte fallback slots, in Control and Local
modes. The parallel fixture uses the 304-byte case, four branches and three
rounds. Its terminal sample has 725→717 allocated blocks,
339,968→333,056 allocated bytes and 69,632→65,536 pool-reserved bytes. Final
allocated bytes and backing capacity agree. Terminal samples do not represent
peak join occupancy.

## Populated two- and twelve-result mechanism

[`join-result-slots`](experiments/join-result-slots/src/main.rs) is a separate
raw-Store kernel, not an application benchmark. Its source is frozen at
`63ac112b1bafa3c3625f5fcf9fab2853902a1dcd`. One binary selects the old Cell map
or the new NativeMap, creates each result in a returning write scope, reads
all ordered values, detaches the map and reclaims with one-unit budgets. It
tests native slots of 8, 304 and 1,024 bytes, either independently lowered or
sharing one immutable ValueSlot. Every outcome slot measures 392 bytes. The
existing private pool fits ten per slab; twelve results require two slabs.

Five rotating pairs for each count/alias profile give 40 fresh processes and
3,840 rows. The mechanism build took 14.70 s and all runs together took 0.53 s.
All ordered values and cleanup assertions pass. Reference multiplicities remain
valid when twelve outcomes share one dynamic/fallback payload.

| Populated case, independent values | Live resources, Cell→pool | Allocated bytes, Cell→pool | Work ratio | Work + cleanup ratio |
| --- | ---: | ---: | ---: | ---: |
| 2 tiny | 5→3 | 22,784→24,064 | 0.63355 | 0.56979 |
| 2 medium | 7→5 | 24,320→25,856 | 0.73229 | 0.72010 |
| 2 fallback | 7→5 | 27,392→29,440 | 0.77152 | 0.73355 |
| 12 tiny | 15→3 | 33,024→28,160 | 0.39328 | 0.27826 |
| 12 medium | 27→15 | 39,680→37,632 | 0.68874 | 0.64394 |
| 12 fallback | 27→15 | 60,672→59,136 | 0.68689 | 0.64261 |

With aliases, twelve medium results use 36,864→29,184 allocated bytes and
twelve fallback results use 38,144→30,976. Two-result alias cases still use
1–1.5 KiB more allocated bytes. All cases return to their initial live-resource
count with no retired resources. Whole backing capacity stays equal in this
small kernel. Pool-reserved bytes overlap allocated bytes and must not be added
to them. Neither native timing nor byte counts predict IC tracking charges.

## Reproduction and decision

The immutable baseline binaries are reused by SHA-256; their source manifest and
build evidence are already archived in research commit `4e10ca77` at
`experiments/native-head-engine/evidence/discard/baseline-source.json`. This
report does not select that discarded runtime change.

Commands, raw measurements, source/artifact hashes and summaries are indexed in
[`evidence/join-results/receipt.json`](experiments/native-head-engine/evidence/join-results/receipt.json).
The native decision is to proceed to a matched IC experiment, with the small-join
space tradeoff explicit. The canonical candidate is separately rebased onto
qualified cache306 main `ab4c53ac`; its native result must not be described as
this older SDK's incremental IC gain. Actual IC partial-join KEEP, fallback,
trap and cleanup qualification is separate from these native results.
