# Frame-local decoded stable module records

Historical candidate scope: a later review found zero-size Record allocations
shared NULL identities. The selected implementation fixes that alias; see
[empty-owners.md](empty-owners.md). The recorded nonempty native/IC cases below
remain valid; they do not qualify empty records.

Candidate `8b1a872c`, following the independent record controls described in
[records.md](records.md). Its branch includes prefix-initialized encoding helper
`071cea7e`, the same change as root commit `c1e54919`. This is a separate
performance experiment; native correctness does not establish a Heavy16 gain.

## Design and expected effect

Per-guard stable module reads repeatedly decode the same fixed descriptors and
scalar state. Per-guard publication repeats encoding, provider admission and
stable writes. Narrow field access reduces each operation's bytes, but a hot
module still pays those costs at every short guard.

Each Store Context now owns a transient `FrameRecords` table. A first module
access decodes its complete typed record once. Subsequent read/write and field
guards borrow that current value. A write guard marks the record dirty;
finalization publishes each remaining dirty record once. Read-only frames do
not publish. The table and every decoded value are discarded before the frame
returns; nothing survives across messages or contributes a second durable root.

This preserves the existing application API. `memory.write()` and
`memory.field(State::FIELDS.metrics).write()` keep the same whole-module native
borrow. Field tokens now carry both the positional encoded offset and the
current native `offset_of!`, emitted by the exact Codec derive. They borrow a
typed native field of the decoded record. Their two offsets are separate and
compose together for nested fields. Bounds and alignment are const checked;
there is no transmute from positional stable bytes to native representation.

The table key is exact Block offset/generation plus compiled TypeId, within one
Store Context/provider. Every lookup first resolves the module's binding/key
and takes the original `Data`/`DataMut<Record<T>>` loan. Record allocation
identity is private and has one owner. While a guard lives, that native module
loan excludes retirement, conversion and replacement. Between guards, record
destruction and `into_value` explicitly remove and consume the current buffered
value before freeing the allocation. Reuse therefore cannot leave an entry for
the old generation. A frame epoch or ContextLoan alone is never treated as an
allocation pin.

Entries are boxed, so table Vec growth moves Boxes without moving borrowed
pointees. The table's RefCell borrow ends before a typed Ref/RefMut is lent.
Removal additionally checks that no cached borrow exists. The original module
loan remains in each wrapper until its cached borrow ends. No ordinary guard
or view can escape its higher-ranked actor closure or cross await.

Write finalization checks native loans and stable collection loans before
retiring pending owners or flushing dirty records. Forgotten nested Edit/Cell
loans therefore reject before buffered publication. Pending owners retire
first: their current buffered values supply ownership, and their record entries
are removed before the remaining live records flush. Converters consume current
source fields directly, avoiding an obsolete source publication or stale reload.
Returned errors retain ordinary write-scope finalization, matching the previous
per-guard behavior. Traps rely on whole-message IC rollback. There is no undo
journal, savepoint, retry protocol or partial local recovery.

Encoding/decoding are explicitly pure fixed-record conversions, without Store
reentry or domain callbacks. Compiled codec/source policies pin this contract.
The table uses compiled types rather than discovering schemas from saved bytes.
Stable Record anchors and persisted positional layouts remain unchanged.

The expected benefit is fewer complete module decodes and publications in
long-running Controller turns, without changing workflow ordering, child rows,
delivery or retries. Costs include one transient allocation per accessed module,
a small linear table lookup and one complete initial decode/final encoding.
A frame touching only one small field once can do more work than narrow direct
access. There is no cache eviction policy or field-dirty encoded diff. The net
result must be selected on the matched complete Heavy16 workload.

## Native checks

All checks use the pinned compiler, locked offline dependencies and checksum
freshness. The exclusive target is exported before the environment is sourced:

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/ver1/target
export TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/stable-round3/records/tmp
source ver1/tools/env.sh
cargo test --manifest-path ver1/Cargo.toml --locked --offline \
  -p cdk-rsx-stable -p cdk-rsx-store -p cdk-rsx-collections
cargo test --manifest-path rrts/Cargo.toml --locked --offline \
  --workspace --message-format=short
```

At `8b1a872c`, the SDK screen passes **99 native tests and 29 doctests**;
the complete RRts workspace passes **165 tests and five doctests**. The focused
tests establish:

- One thousand projected counter updates, interleaved with whole-record reads,
  decode once and publish once. The 41-byte parent is read/written once, and
  no buffered publication occurs when the short guards drop.
- Two read-only frames with 1,000 accesses each decode once per frame and make
  no writes. There is no cross-frame reuse.
- A held guard survives table growth through 64 additional records. Dirty
  temporary records retire their replacement owners exactly once, with every
  allocation reclaimed at finalization.
- Conversion consumes an edited source value before publication, moves its
  nested owner and emits no obsolete source write. Stale source bindings remain
  rejected after conversion.
- An ordinary returned error still commits existing writes and retires pending
  temporary owners. No local rollback behavior was introduced.
- Forgetting a module writer rejects before any buffered write. Forgetting a
  nested stable ContextLoan also rejects before publication and quarantines the
  native provider until the test host restores its complete stable image.
- A late trap after owner replacement and retirement restores the original
  scalar and owned bytes after complete provider rollback. Native directory and
  anchors are unchanged in this fixture. Fresh updates work afterward. This is
  native test-host evidence, not an actual IC upgrade/rollback claim.
- Native projected references follow compiler offsets, including nested enum
  fields with padding; existing private-field, query-write and wrong-record
  compile rejections still pass.

Raw logs remain outside the worktree in `rrt/tmp/stable-round3/records/`:

| Log | SHA-256 |
| --- | --- |
| `buffering-sdk-final.log` | `11d2542baac41118bfc5044e734cfd7ec983f30724a4004f56f4226456752b27` |
| `buffering-rrts-native.log` | `8c41999a7d9d12fd83e988ebd6ac4cd51681ae44941c156fc1e54807f55c1b60` |

## Review and actual IC qualification

The IC reviewer found no source-level lifecycle blocker in `8b1a872c`: existing
module loans precede table access, boxed pointees stay fixed, removal precedes
allocation reuse, converters receive current values, pending destruction
precedes dirty flush, and the stable no-loans check covers forgotten nested
guards. Field native offsets are distinct from encoded offsets and require
their exact compiled field and alignment proof.

Actual candidate KEEP, dirty/pending conversion, forgotten-guard rejection,
late-trap whole-image rollback and matched complete Heavy16 remain the selection
gates. The root lane will combine this SDK candidate with the selected
identity/projection code and prefix-initialized encoding helper. No actual IC
performance or stable/retained parity is claimed by this native report.
