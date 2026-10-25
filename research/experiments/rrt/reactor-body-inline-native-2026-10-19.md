# Body-only inline bytes: native mechanism screen

This isolated candidate raises Reactor's private body slot from 32 to 256 bytes
and stores widened inbox, completion and publication records in the existing
`IndirectMap`. It is not selected. The 32-byte batched cases regress 20.6–25.1%
in the native model; 304-byte cases regress 3.0–6.6%. A matched tiny IC screen is
needed before judging the substantial 48/198-byte gains. There is no heavy RRT
build or production performance claim in this native receipt.

The control is selected `8b239b71`, with its runtime sources unchanged. Candidate
commits are `7e7f9601` (typed ByteSlot policy), `584133b4` (body-only widening)
and `44babe7b` (private indexes, typed `first`, tests). The held saved-wire
prototype is absent. Routes and origin operations retain 32-byte slots. The
256-byte choice is a private constant, with no application setting.

The existing 32-byte slot allocates a separate NativeBytes resource for each
larger body, including descriptor, blocks, owning edges and retirement. This
extra resource is unnecessary for bytes that fit inside the containing record.
Motoko uses immutable Blob references in these saved records; this experiment
changes Rust's internal representation while retaining the same immutable bytes
and logical identities. Four's source-derived ordinary reply sizes are 48/49 and
198/199 bytes, as recorded in the
[saved-completion comparison](reactor-saved-completion-2026-10-19.md).

These are compiled 64-bit widths, not encoded wire sizes:

|Body inline bytes|SavedFrame|Incoming|Completion|Publication|First incoming Map leaf, before block header|
|---|---:|---:|---:|---:|---:|
|32|240|256|152|184|3,964|
|64|272|288|184|216|4,444|
|256|464|480|376|408|7,324|

Standard Map uses ordinary segmented allocations, not private slabs. Adding the
64-byte block header makes the widened incoming leaf require an 8 KiB buddy block
instead of 4 KiB. The widened completion/publication leaves also cross that boundary
at 256. The outbox's first 8-value backing doubles 2 KiB→4 KiB, and 128-value data
backing doubles 32 KiB→64 KiB. Directory and unused-capacity costs remain additional.
The native measurements below account for actual allocated backing rather than
assuming dense leaf occupancy.

Plain 256-byte bodies retain 872,704 bytes after 128 request/replies, compared with
673,024 bytes in the 32-byte control. Plain 64-byte slots cover 48-byte bodies but
retain 894,208 bytes for 198-byte request/replies while still allocating external
body resources. These exploratory variants are not nominated.

`IndirectMap<u64,V>` keeps a compact key/address tree and one owning resource,
with V in existing collection-private slots. The full 480/376/408-byte records
fit the 3,968-byte private-slot limit. Incoming keys, completion addresses and
publication IDs remain logical keys; their values were already returned by copy,
with no public independently owning value handles. This preserves the original
aggregate map ownership multiset. Whole-map retirement remains bounded Store
reclamation. The only collection API addition is typed `first`, which copies
the current minimum value after full typed index admission. Startup recovery
still walks owned 256-item pages, with no loan across nested collection access.

ByteSlot's default 32-byte ABI is pinned unchanged. Its configured inline width
participates in the checked saved graph, and a saved root with the wrong policy
is rejected before access. The opaque Reactor handle remains 32 bytes with the
same handle ABI. A changed private layout does not adopt old retained bytes.
The external NativeBytes representation and actual-length allocation are
unchanged, including the unbounded declared owed-output capacity. There is no
new migration or compatibility implementation.

The native probe uses two actual module-backed Reactor instances. Every transfer
performs ordinary Candid encode/decode, compares the decoded batch, receives its
stored prefix and finishes the real ACK path. Request/replies deposit and consume
the exact body once; operations contain a 28-byte ordinal. Queue, transport,
consumption and bounded cleanup are all timed. Each case returns live resources
to its empty fixture and callback units to zero. Manual synchronous turns and
an unoptimized native build make this an allocation/mechanism screen, not an IC
instruction, scheduler-budget or end-to-end RRT throughput result.

Seven alternating fresh processes run all 20 shapes. Ratios below are candidate
median whole time / control median whole time; values below 1 are faster. There
is no warm-repeat exclusion. All rows, phases and raw samples are retained.

|Bytes|Singleton Notify|Singleton request/reply|128 Notify|128 request/reply|
|---|---:|---:|---:|---:|
|32|0.9956|1.0732|1.2062|1.2511|
|48|0.7822|0.8010|0.2521|0.2934|
|198|0.7929|0.7990|0.2669|0.3036|
|304|1.0304|1.0549|1.0589|1.0659|
|65,537|0.9898|0.9734|0.9733|0.9709|

For 198-byte request/replies ×128, queued backing falls 417,792→209,408 bytes,
processed backing 869,376→307,712, and post-cleanup backing 673,024→258,560
(−61.6%). Notify ×128 falls 320,256→160,256 bytes after cleanup. External-body
resources disappear for 48/198 bytes, and explicit remaining cleanup units fall
258→0. These counts reflect work avoided by representation; they do not omit
cleanup from either timed sequence.

Small-message costs remain material: the fresh two-peer fixture uses an extra
1,024 allocated bytes/four blocks, and 32-byte singleton request/reply backing
rises 93,696→101,120 bytes. Its 128-value final backing falls 573,696→258,560,
but wider copies and private-index access cost more native CPU. At 65,537 bytes,
Notify ×128 final backing rises 160,256→184,064, while request/reply falls
344,832→239,616. Logical arena high-water bytes are recorded separately; they
are not live payload or actual IC heap usage.

Focused gates pass:34 Reactor tests, four byte-policy tests and seven indirect
map tests, plus two invalid-policy compile-fail cases. Coverage includes 257
inbox/completion/publication records across recovery pages and reader upgrade;
minimum/empty/stale/contract-checked `first`; 2 MB shared external aliases and
bounded whole-container retirement; 1.8 MB completion rollback/retry; and 1.95 MB
owed replies/publications with lost/partial ACK and reopened ownership. Native
rollback remains the test host's full-snapshot simulation, separate from IC.

[Compact receipts and frozen probe sources](qualification/reactor-body-inline-native-2026-10-19/)
pin source/binary hashes, complete rows, raw logs and build commands. The pinned
compiler and 16 jobs use both Cargo content-freshness flags. Final native build
walls were 21.00 s control and 17.12 s candidate; test execution is separate. Probes
are archived `.rs.txt` sources, with no new Cargo target or feature on main.
