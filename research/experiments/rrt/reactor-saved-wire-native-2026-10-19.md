# Saved outbox bytes: source and native screen

This is an isolated, unselected mechanism candidate. Production/test source is
`18a61152`, on qualified saved-completion source `08a86a7b`; the selected SDK
allocator/cache is not part of these native measurements. No IC or whole-workflow
instruction claim follows from this screen. The subsequent [matched tiny IC screen](reactor-saved-wire-tiny-ic-2026-10-19.md)
uses current selected SDK source and holds this candidate; no heavy RRT build followed.

The old sender prepares an owned `Batch`: it copies saved operation/body bytes
into new `Vec`s and retains that batch until the ACK. Its deferred first poll
builds borrowed DTO vectors and runs ordinary Candid. The candidate prepares
route text and payload scalars at the same point, retains immutable byte handles
whose owning outbox entries remain attached, and streams those bytes into the
same Candid serializer at the existing first poll. It drops staging after encoding
and retains only destination, permit, epoch and sent sequence bounds across await.
No saved format, wire contract, batch limit, budget, timer, ACK or retry setting
changes. A late finish cannot reuse the old staging. No address or Store loan
crosses await. Candid still allocates its ordinary buffers: this is not a zero-copy
wire claim.

The first draft also deferred payload lifting/route decoding and staged a wide DTO
vector. Its complete native result was mostly flat, and that draft is superseded.
V2 removes the duplicate lift/vector while preserving route UTF8 validation in
preparation. Saved body/operation admission and chunk reads now occur as part of
serialization at its deferred first poll. The complete sequence below includes
that work and the extra actor read; preparation-only gains are not the result.

Probe sources are frozen as [outgoing.rs.txt](qualification/reactor-saved-wire-native-2026-10-19/outgoing.rs.txt),
[reference_wire.rs.txt](qualification/reactor-saved-wire-native-2026-10-19/reference_wire.rs.txt)
and [Cargo.toml.txt](qualification/reactor-saved-wire-native-2026-10-19/Cargo.toml.txt).
The measured candidate runtime is `18a61152`, control `08a86a7b`. Restore these
three evidence files to their original paths only inside those isolated checkouts
to reproduce the probe; no Cargo target or held-runtime API is installed on main.
The frozen control uses
an exact research-only copy of the selected borrowed wire serializer; it is not
another runtime API. Both binaries use the same probe source. Every packet is
ordinary Candid-decoded and then byte-for-byte re-encoded with the control DTO,
including origin, sequence, route and body. Setup and those checks are outside the
measured phases. Notify bodies are 0/16/32/33/48/198/304/65,537/1,800,001 bytes,
counts1/16/128 subject to total body <=1,800,001, origins28/257 bytes. The default
64-frame batching is unchanged in this native mechanism. Other payload variants
are covered by the exact-type/all-variant Reactor test. Four's standard reply
bodies are source-derived 48/49 and198/199 bytes, not all large blobs; see the
[saved-completion report](reactor-saved-completion-2026-10-19.md).

Seven alternating fresh processes each run eight repeats. The first repeat is
excluded, leaving49 populations per shape. Reported values are medians. Native
host timings include the tracking allocator and are not IC instructions. Ratio
is candidate/control; below1 is faster. `Whole` includes queue, preparation,
encoding/read admission, ACK/drop and bounded cleanup.

|Body × count; origin28|Prepare + encode ratio|Whole ratio|Whole allocation calls saved|Whole allocated bytes saved|
|---|---:|---:|---:|---:|
|48 ×128|0.9554|0.9954|288|55,894|
|198 ×128|0.9386|0.9896|288|75,094|
|304 ×128|0.9471|0.9934|288|88,662|
|65,537 ×16|0.5871|0.8379|46|1,056,211|
|198 ×1|1.0432|1.0191|11|−731|

Realistic small batched payloads have a weak complete native gain, and singleton
regressions remain explicit. Large-case host totals are sensitive to allocation
placement, including unchanged queue phases, so no stronger conclusion is drawn.
After encoding198 ×128, native allocation delta from preparation+encoding is
81,921 bytes control versus28,483 candidate (includes owned encoded arguments and
allocator/type state). This is not retained-store live memory or an IC heap claim.
All final persistent resource counts equal their empty fixtures and callback units
are zero. V1 failures/limitations and complete48-row comparisons are retained.

Focused checks:36 Reactor tests passed (12.08s compile,0.26s tests), including
all-payload Candid type/bytes, maximum batch decoder, external-byte last-owner
release, partial/lost ACK and reopened ownership. Two new tests force driver
reentry/private-arena growth between prepare and encode, reject consumed receipts,
and cover finish before first poll. Takt coordination3 and addressed-completion2
checks pass with real encode/decode between peers. These are native checks;
actual IC first-poll/rollback/KEEP remains separate.

[Compact receipts, commands and comparisons](qualification/reactor-saved-wire-native-2026-10-19/)
pin the exact source/binary hashes, jobs16, both Cargo content-freshness settings
and external raw files. V1 and V2 raw results remain at
`rrt/tmp/perf-round3/outgoing-saved-native`; no broad SDK or expensive application
build was run for this screen.
