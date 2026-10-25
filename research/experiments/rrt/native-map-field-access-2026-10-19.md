# NativeMap compiled whole-field access prototype

This native-only experiment starts at selected main `830e9b5f`. It excludes the
descriptor cache and rejected terminal-status layout. The prior
[field-change diagnostic](native-cell-field-edits-2026-10-19.md) found that 48 of
84 parallel Node publications changed only `remaining`, or `remaining` plus
`queued`, out of a 1,632-byte head. Those are small-model counts, not measured
Fourcans frequencies. The [IC access review](../../ver1/research/ic-reviews/native-access-ownership-opportunities-2026-10-19.md)
explains why emitted access/publication work matters more than logical byte counts.

The opt-in Native derive attribute `#[native(fields)]` generates opaque field
tokens using its existing private slot layout. It leaves the slot ABI, graph and
saved contract unchanged. The source record and its field visibility control
token visibility. Neither application code nor the collection API accepts a raw
offset, arena address or mutable slot. The first prototype supports complete
named-struct fields only; no enum or active optional-payload projection exists.
Each field has a generated typed marker. The infrastructure token constructor
is unsafe and requires authorization under the source field's visibility;
ordinary callers use the safe `Record::fields()` selector. Marker implementations
include their concrete field type, so a public record can keep a custom field
type private without exposing it through an associated type on that record.

`NativeMap::project` reads a typed selection with one current-index lookup and
one immutable slot loan, then lifts detached selected values after the loan.
`update` prepares all selected Native values before its one current-index lookup,
so arbitrary custom lowerers can allocate or remove/reinsert entries. Missing
entries remain missing; their new unattached values follow ordinary command
disposal. One combined ReferenceChanges batch cancels cross-field aliases and
attaches additions before removals; one field write loan and ordinary revision
publication finish the logical update. Unselected fields and edges stay intact.

`modify_fields` permits direct read-modify-write of already-Retained values
(scalars and typed handles), with no custom lowering. Its pure callback receives
detached values and no Store capability. One current lookup covers the group;
no backing loan survives the callback or ownership work. This is a synchronous
collection operation, not a new entry cache or a guard held across engine steps.
General Native changes use `update` and its fresh post-lowering lookup instead.
Duplicate selected fields fail a compiled constant check; no runtime overlap
scan, persisted tag, per-slot generation or alternate record representation is
added. The unsafe field hooks belong to the derive/collection author boundary.
Compile-fail examples exercise ordinary `NativeMap::project` and `update` calls,
without manually reading the validation constant. Other compile-fail examples
check readonly mutation, private token access, safe constructor forgery and absent
offset access. Seven focused native tests cover the ownership, custom-lowering,
padding, public/private type, aliasing and rollback cases above.

The first Takt adaptation retains the existing parallel completion order:
project the parent's ID, visit, result-map handle, remaining count and queued flag;
store the branch result; decrement remaining; remove the completed child; queue
the parent when appropriate; publish remaining/queued together at the same point
as the prior full-head replacement. In outline, after those unchanged operations:

```rust,ignore
let fields = Node::<D, E>::fields();
nodes.update(&parent_id, (
    fields.remaining.set(next_remaining),
    fields.queued.set(next_queued),
))?;
```

The source scope is a new Store `retained/projection.rs`, opt-in Native derive,
private-slot/NativeMap adapters, focused author-boundary tests and the narrow
Takt parent publication. Custom Native lowering, alias multiplicities, revision,
padding, readonly lookup, missing/reused entries and native full-image rollback
are focused gates. No IC rollback/KEEP qualification or runtime selection is
claimed.

The initial indexed-token screen at `5c31b716` is historical: it predates the
privacy correction and uses short loops. It is not evidence for adoption. The
corrected marker source needs its own matched head and workflow screen. The
private read helper still requests a full-sized byte window; actual retained
memory lends that window without copying it. Source byte extents therefore do
not establish emitted copies or IC tracking-region savings. A concrete grouped
update removes wide lowering/writes and groups index/revision work, while the
compiler may already eliminate unused fields from a full read. The old coarse
profile predates NativeMap heads and cannot attribute this API's opportunity.

## Matched native screen and decision

The final marker mechanism is `343cc9c4e2ecfc9c2b15ff70751a6e71c439d4e5`;
the single Takt adaptation is
`da4ffd62cd46adc3c8b177e6de4bbdaf2998fefd`. The control uses the final marker
SDK with unadapted selected `830e9b5f` Takt. Only `engine.rs` and the opt-in
attribute in `memory/v1.rs` differ in the workflow pair. No slot field, size,
ABI/graph construction, deadline, payload or call-ledger behavior changes. The
independent SDK source/IC review is `fc7c5611`; it performed no new builds and
does not qualify the subsequent Takt adaptation.

The [compact evidence](experiments/native-head-engine/evidence/field-projections/receipt.json)
pins code inputs, compiler, commands and immutable native binary hashes. The
[head rows](experiments/native-head-engine/evidence/field-projections/head-rows.json)
cover 63 fresh processes, three rotating pairs, 1/16/128 populated heads, 32,768
query commands, 8,192 scalar commands or 2,048 owning replacements per process.
Each command enters an ordinary Module scope. Population precedes timing;
work plus full bounded cleanup is the primary metric. All outputs, aliases,
retirement and allocated/resource/private/backing counters match.

Median paired candidate/control work-plus-cleanup ratios are:

| Operation | 1 head | 16 heads | 128 heads |
| --- | ---: | ---: | ---: |
| Read selected scalars | 0.9488 | 0.9826 | 0.9874 |
| Scalar project + grouped update | 0.7934 | 0.7810 | 0.7671 |
| Scalar single-lookup modify | 0.7738 | 0.7330 | 0.7208 |
| Grouped owning replacement | 0.9687 | 0.9839 | 0.9771 |

The [workflow rows](experiments/native-head-engine/evidence/field-projections/workflow-rows.json)
cover 40 fresh processes, five rotating pairs and 190 case rows. The four-branch,
four-execution, three-round Medium graph improves only 1.38% in work plus cleanup
(ratio 0.98618; median control 2.503ms, candidate 2.468ms). Commands, outputs,
expiry/reclaim work and every recorded memory counter match; retained allocation
is 61,184 bytes in both. Serial controls are mostly near parity. The short first
tiny/control case at N=1 regresses 16.83% by paired ratio (median totals
103.22us and 115.18us); it is preserved rather than excluded. Other serial paired
ratios span 0.9649–1.0335. This weak whole-workflow result does not justify an IC
build or selecting the parent-only adaptation. The scalar mechanism is useful
in isolation; ordinary workflow benefit remains unestablished.

Seven focused Collections tests and six compile-fail examples pass. The actual
Takt source passes 60 tests (four library tests plus seven integration groups),
including parallel declared order, branch identities/history per scope, immutable
payload/fallback, callback/address fences, retry preflight, migration, retention
and cleanup. These are native checks, not new IC lifecycle evidence. Final head
compilation took 56.70s, control workflow binaries 69s, adapted binaries 90s and
Takt test compilation/execution 161s. Head process execution took 1.075s; workflow
rows record work/cleanup times, but runner wall time was not captured. Build and
test durations are separate from those measurements. The old SHA dependency is
identical across both sides; newer selected const-SHA tooling is not mixed into
this pair.

The replay commands below require the isolated candidate checkout at the pinned
commits; the field API and probe are not part of the selected main runtime.
Use `343cc9c4` for the control and `da4ffd62` for the Takt adaptation:

```sh
export CARGO_TARGET_DIR=/path/to/an/exclusive/native-target
source ver1/tools/env.sh
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-collections --release --locked --offline -j4 --test native_projection
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-store --release --locked --offline -j4 --doc retained::projection
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-collections --release --locked --offline -j4 --doc retained::native_map
cargo build --manifest-path rrt/research/experiments/native-head-engine/Cargo.toml --release --locked --offline -j4 --bin fields
python3 rrt/research/experiments/native-head-engine/run-fields.py --binary /path/to/frozen/fields --output /new/head-output
cargo build --manifest-path rrt/research/experiments/native-head-engine/Cargo.toml --release --locked --offline -j4 --bin workflows --bin parallel
# Freeze both binaries at 343cc9c4 as takt-base-{workflows,parallel}.bin,
# then at da4ffd62 as takt-fields-{workflows,parallel}.bin.
python3 rrt/research/experiments/native-head-engine/run.py --artifacts /path/to/frozen/binaries --output /new/workflow-output --models base,fields --control base --candidate fields --pairs 5
cargo test --manifest-path rrt/Cargo.toml -p cdk-rsx-takt --release --locked --offline -j4 --tests
```

Both Cargo content-freshness flags are supplied by `env.sh`, and the target is
owned by this lane. Historical indexed-token measurements and failed draft
compiler checks are retained separately in the evidence directory; they are not
passing final-source gates.

## Additional source opportunities and limits

The normal hot `process`, launch, `wake_node` and `apply_reply` paths need and
change task or data state after their initial scalar checks. Reading a scalar
prefix first would add a second lookup to valid ordinary work. Stale queue
entries do not establish an ordinary-workload opportunity. `readiness` and
physical-handler exit already avoid Node lookups. Scalar-oriented tracing,
retry-preflight and migration scans are maintenance paths; optimizing them
would not substantiate a normal workflow claim.

Two narrower whole-field reads are feasible without another API: `prepare_handler`
needs visit, phase and the whole optional Task, while `receive`'s pre-decode lookup
needs visit, step and the whole Task before its existing fresh `reply` lookup.
Both avoid Node Data and unrelated bookkeeping, but still materialize the roughly
1-KiB optional Task. They are not scalar-only accesses. No such edit is included
or assigned a profile share here. The existing read-only head screen suggests
modest savings, so a relevant native handler/callback fixture should establish
benefit before another application build. Nested active-case projections and
revision-bound entry admissions remain separate design work.
