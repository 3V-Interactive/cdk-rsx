# Immutable payload materialization: source and counter diagnostic

`NativeMap::get<Node>` does **not** decode the application Data or allocate its
byte/vector fields. It reads the fixed native Node slot and lifts engine
machinery. Node.data, Task.input, saved outcomes and execution.input are
`ValueSlot`s implementing Retained; their Native lift is an identity copy. An
active optional Task lifts keys, flags, counters and opaque payload slots. None
of those operations recursively calls Data::lift. Metadata admission/cache work
can still allocate; this finding concerns application payload materialization.

The explicit `ValueSlot::get` boundary calls Data::lift. For inline Data it
reads Data::Slot from the embedded bytes; larger slots read the ordinary Cell
fallback first. A derived struct/enum lifts its active fields, using native tags
and offsets rather than Candid or Codec decoding. Fixed fields are values;
dynamic `BoundedBytes`/String/Nat fields create owned buffers. Even a nonempty
byte string of at most 32 bytes uses `.to_vec()` when lifted. Larger byte fields
admit their immutable NativeBytes and copy its chunks into a Vec. Text also
checks UTF-8. Nonempty BoundedVec lifts a NativeSlice to a temporary slot Vec
and collects lifted domain elements; allocator reuse may eliminate a separate
allocation for some element layouts. It is not a zero-copy borrowed vector.

The opposite boundary is important too: Data::lower creates new native dynamic
payloads for changed Data. A nonempty BoundedVec currently creates a NativeSlice,
including scalar vectors of length one. Byte fields longer than 32 bytes create
NativeBytes; shorter bytes stay in the ByteSlot. Data/Request Clone recursively
copies ordinary Rust Vec/String fields. Copying an opaque ValueSlot or a typed
NativeSlice handle does none of that work. Generated carrier ports already
return `Option<&I>`; they do not clone Request just to unpack Progress.

## Counter evidence, not timing evidence

Diagnostic source is `6e9167ac` on isolated `research/takt-materialization`, based
on final-marker `343cc9c4` with unadapted selected `830e9b5f` Takt. The projection
and parent-only experiment snapshots remain unchanged. The diagnostic adds a
fixed counter table to NativeMap reads and wraps fixture Data's ordinary Native
and Codec operations. It never changes a Node/Task layout. The wrapper forwards
the underlying complete Native slot and Codec contracts. Its three payload
shapes are a 304-byte slot with 16- or 96-byte bounded bytes, and a 1,072-byte slot
with 96-byte bytes using ValueSlot's Cell fallback. These are existing fixture
shapes, not linked Fourcans/Chat applications.

All 12 cases pass exact input/result, runtime tails and full root-resource
cleanup assertions. The [raw counts and source receipt](experiments/native-head-engine/evidence/materialization/receipt.json)
retain the command, compiler log and output. No timing from this instrumented
binary is a performance result. Build time is 107s; there is one harmless unused
Future import warning. A full Node slot extent of 1,632 bytes, or a Data slot
extent below, is not a measurement of emitted memcpy bytes or IC region charges.

A metadata-only trace operation in every case performs one Node get and one
Execution get, with **zero Data lifts, lowerings or byte-buffer reads**. This
holds for both inline and fallback Data. Active-Task handler reply/exit phases
also perform their Node gets without any Data lift. They lower the newly owned
reply; that is a separate operation.

Work counts for three transition/parallel rounds are identical across the three
payload shapes:

| Model | Node gets | Data lifts | Data lowerings | Data clones | Size callbacks |
| --- | ---: | ---: | ---: | ---: | ---: |
| Control loop | 4 | 4 | 4 | 4 | 4 |
| Local loop | 4 | 7 | 4 | 4 | 7 |
| Four-branch parallel | 34 | 34 | 31 | 31 | 31 |
| Native handler loop | 16 | 10 | 4 | 4 | 4 |

Each Data lift in this fixture creates exactly one owned byte buffer. Thus the
96-byte local case lifts 672 byte-payload bytes, versus 384 for the control case;
the corresponding 16-byte totals are 112 and 64. Separate domain clones copy
384 or 64 byte-payload bytes in both cases. These are exact fixture payload
copies established by its one bounded byte field, not total allocation traffic.
The fallback's Data lift additionally reads its 1,072-byte Cell slot; inline
Data reads a 304-byte slot. No top-level Data Codec encode/decode callback was
observed. The source native path does not use those codecs to read Data.

The handler needs an owned Data for its `'static` future: three prepare calls
account for three of its ten lifts. Its other lifts are the four ready visits
and three stored-reply consumptions. Keeping an arena slice across that future
would be invalid. Whole-head Task reads cannot be equated to those ten payload
materializations.

Replay the diagnostic with the pinned compiler and an exclusively owned target:

```sh
source ver1/tools/env.sh
export CARGO_TARGET_DIR=/path/to/exclusive/native-target
cargo build --manifest-path rrt/research/experiments/native-head-engine/Cargo.toml --release --locked --offline -j4 --bin materialization
# Freeze the binary, then run it once; stdout is JSONL, stderr checks each case.
/path/to/frozen/materialization > counts.jsonl 2> work.txt
```

## Required work, avoidable work and one bounded proposal

Normal ready processing needs owned Data before calling existing application
step/policy hooks. Join needs the parent and branch values. Handler construction
needs an owned immutable input independent of Store growth, node removal and
await. Public inspection intentionally materializes submitted/terminal values.
Those reads cannot disappear merely because the enclosing payload is immutable.
The current process already carries one loaded input between initial task
safe-until evaluation and its step call. There is no new opportunity there.

There is a narrower redundant-looking path: Step::Local checks the fresh outcome
against the payload bound, stores it as an immutable slot, and immediately calls
consume. consume lifts the just-saved successful Data only to check its bound
again before forwarding the same slot through advance_saved. The local fixture
therefore has three extra lifts/owned buffers. A potential first change is to
carry a same-command validated reply slot until an actual application operation
needs Data, keeping the slot lazy rather than creating a second owned value.
This requires no persisted proof, layout change or cross-command cache.

That proposal is **not selected or implemented**. Size callbacks must be pure
and truthful, as the workflow authoring contract requires. More importantly,
Native::lift is fallible and custom implementations have no infallible,
exact-roundtrip capability. Skipping the second lift could suppress a custom
lift error after a local business effect, changing the command's rollback
behavior. A previous successful size check alone proves neither that lift nor
its error behavior redundant. Any future implementation must prove this for
the selected compiled native implementation or keep the ordinary path; it
must not infer purity from a type name. Counting callbacks here is diagnostic
instrumentation, not permission for impure application size functions.

Returning borrowed arena bytes is not a general replacement for owned Data.
NativeBytes::with_chunks already provides a scoped read, but its loan cannot
survive Store mutation/growth or await. A future lazy view must keep only an
admitted immutable slot/typed identities between reads, lend each byte chunk
lexically, preserve its owning root for the full use, and explicitly detach an
owned value before a handler future. A generic cache, GC or view framework is
not proposed by this diagnostic. Motoko's input fields point to immutable heap
values, so shallow record changes can share unchanged arrays; this is different
from repeatedly lifting an owned Rust Vec and lowering it to a fresh resource.

## Actual application scope

The seven Fourcans success graphs have Local visit counts of local=2,
sequence=2, parallel=1, scheduled=1, child=2, relay=3 and fanout=1. Retries,
scheduled routing and child admission determine dynamic frequency; these static
counts are not a new IC profile. The normal start request uses an empty topic,
so the 96-byte byte-only fixture is not a Fourcans cost projection. All seven
Request schemas instead contain `blocks: BoundedVec<u64,32>`. Rechain's separate
source audit finds terminal lengths 2/4/3/1-or-2/2/8/1 respectively; fanout's
read-only branches update observations without appending blocks, and only its
Close appends one. Every changed
Request re-lowers its nonempty vector. Its isolated inline-small-vector candidate
owns that experiment and does not overlap this diagnostic.

Chat has a Local delivery on its local route and an optional Local direct-copy
step. Remote delivery takes its separate owned input/reply path. Its immutable
body and failure fields use bounded byte/text values. Neither real workload's
per-entry Data-materialization cost is measured here. There is no new IC run and
no speed percentage from these counters. The simpler identified duplicate
mailbox-result materialization is being audited separately before adding any
validation proof or lifetime state.
