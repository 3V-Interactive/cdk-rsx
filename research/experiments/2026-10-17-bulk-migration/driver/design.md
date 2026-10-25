# Installation-only consuming driver research

Baseline `1eadee26811bbee62521ae24abee52154adda695`; research began 18 October
2026. This is an explicit, narrow API prototype, not an accepted general graph
upgrade or a change to replayable staged conversion.

## Execution and Rust authority

IC entrypoint traps discard execution effects; pre/post-upgrade form one atomic
sequence, preserving stable memory and optionally KEEP Wasm memory. Ordinary
internal Store write scopes do not create IC commit boundaries. These are the
[interface specification's guarantees](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades).
The [message execution properties](https://docs.internetcomputer.org/references/message-execution-properties/)
and the IC peer's pinned PocketIC16 replica review distinguish suspended execution
from a new execution attempt. A normal DTS resume preserves the running Rust
continuation. A replica abort/restart can discard that execution and begin again
from clean source. “Once” here means once per installation execution attempt,
not durable exactly-once external effects. Converters must be deterministic and
must not initiate external effects.

Rust [`FnOnce`](https://doc.rust-lang.org/std/ops/trait.FnOnce.html) consumes the
declaration closure. A mapper/owned continuation bound by `'static` cannot retain
the declaration context's borrowed reader; this follows Rust's
[type lifetime bounds](https://doc.rust-lang.org/reference/trait-bounds.html#lifetime-bounds).
It may capture owned scalar snapshots. The compiler checks these lifetimes;
`'static` alone does not prove logical purity against arbitrary global/unsafe
access. Collection implementations and codecs remain trusted infrastructure.

## Smallest explicit prototype

`module::consuming::upgrade_actor` uses existing `Migration::apply_atomic` for
publication, reference accounting, cleanup and trap handling. The normal actor
driver and `CollectionConversion` are unchanged. No feature mode, storage format,
journal, or normal-operation guard was added.

The root declaration receives a `consuming::Context` with read-only source access
and `consume(adapter)`. It runs once; consumption is deferred until the complete
target record has been checked and the context destroyed. There is one flat task
and no nested `_with` mapper. Other root attachments may be adopted unchanged.
The selected source must occur once directly in the saved root and have exactly
one inbound retaining occurrence. The complete target must omit that source and
directly attach its replacement once. These dynamic checks happen before any
source destruction; they are not an attempted proof for arbitrary graphs.

Only the driver can mint the non-Copy `Exclusive<Source>` token. The separate
`ConsumingCollection` trait consumes it when opening a bounded owned continuation.
It is not a destructive implementation of the source-preserving adapter trait.
Its constructor creates one empty target; processing creates no child resources.
Consequently the existing atomic birth list stays constant for this flat probe.

The experimental Map adapter compile-checks reference-free K, V and U. It saves
the first leaf, old cardinality and groups, then detaches the source metadata
(`root=None`, `len=0`). Later traversal follows only captured next-leaf identities.
Each whole leaf's values are decoded/mapped and written with ordinary target
`put` before its slab and index allocation are freed. `free` plus bounded
`trim_group` returns source-owned fragments to shared allocation; target reuse
receives new ownership/incarnations. Source branch blocks remain on its allocation
list and generic post-cutover disposal reclaims them without following dead Map
links. This needs no tree removal/rebalancing or source scan after consumption.

Transient production state is one task, one source leaf, ordinary target insertion
workspace, scalar counters and mapper captures. It does not collect the source
or build a whole-graph birth vector. A research observer receives numeric progress
and released block IDs after target writes/free/trim, without Store authority;
the zero-sized default has no observer work in the primary performance artifact.
Instrumented allocator/reservation peaks must be reported separately from that
artifact and separately from transient-frontier or replica memory.

## Why not replace the ordinary actor driver with complete-budget apply

`UpgradePlan::apply` already calls the root converter once. However,
`MigrationWrite.created` and `superseded` are captured into the existing job ledger
only after the complete conversion. Dynamic child construction can grow those
vectors with total graph size; DTS does not reset that memory. Current nested
tasks also serialize active operations/values even when they immediately finish.
An unconditional default-actor swap is therefore not part of this prototype.
One possible later direction periodically pins/captures births into the existing
job ledger while preserving a bounded transient frontier and once-entered
ancestors. It needs separate dynamic-child/large-memory qualification.

## Omitted and prospective cases

The initial direct-Map root is a kernel research fixture, not normal application
composition. An ordinary root attaches opaque module handles. Before supporting
one opaque child, every replaced ancestor on the selected path must have the
corresponding direct occurrence and sole-inbound proof; each once-declared target
ancestor must omit its old identity and attach the replacement. Map inbound=1
does not prove exclusivity when its old parent module has a surviving alias.
An explicitly bounded path could support this without replay or a whole-graph
scan, but it is not implemented or qualified here.

There is no claim for nested collections, reference-bearing values, arbitrary
alias graphs, committed multi-message consumption, source-preserving abort after
consumption, destructive ownership handoff, or migrations exceeding finite IC
instruction/page budgets. The existing staged source-preserving path is a
different contract, not legacy code. Acceptance requires actual target reuse,
complete data and normal-operation checks, and first/middle/final traps restoring
callable V1 on the IC; native rollback snapshots alone are not that qualification.
