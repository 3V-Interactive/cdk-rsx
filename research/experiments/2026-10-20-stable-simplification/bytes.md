# RRts immutable carriers and saved request bodies

Frozen source `740e46183ab0a522467fd65fc0e4b2a3f78ce876`, canonical Wasm
`77ec1b8ca179bbe937a12e48b1cb1480b044afae725d161f9b89cbc5b41d85f8`.
The complete matched Heavy16 audit passes. This candidate uses **5.56475% fewer
instructions** than the qualified stable baseline, while grown stable capacity
increases **14.86486%**. It remains **10.16385×** current retained instructions.
This is an incremental improvement, not stable/retained parity.

## Implementation

Dynamic immutable carriers persist a `Block` and their immutable byte length:
24 bytes instead of 16. Length and allocation-identity access do not read stable
memory. Fresh data access still validates the live allocation generation and
requested extent through `Storage::read_with`; an inline length grants no byte
access capability. Fixed `Rc<T>` descriptors remain 16 bytes because `T::SIZE`
already defines their complete record length.

`Payload<T>` and `SharedSlice<T>` decode directly from the provider workspace
into one transient typed cache. They no longer retain an intermediate raw byte
Vec. Generic slice codecs remain supported. Codec-owned bulk methods copy `u8`
directly and lend an original input byte slice during encoding; custom element
codecs keep their own interpretation. There is no size-based cast, TypeId
specialization, persistent decoded cache or allocator prefetch policy.
Owned native call arguments are built as `Rc<[u8]>` directly from the checked
workspace, without filling a second slice cache. Fixed shared records use the
bounded encoding workspace during construction.

The private `Started` carrier retains the original immutable saved-request
handle during synchronous preparation. Inline admission and the shared driver's
queued Reactor branch use it immediately, without materializing a call DTO or
looking the task up again. The adapter shares the original body into Reactor's
new durable attachment. This adds one counted owning edge and preserves the
exact body, route, caller, reader version, expiry and operation identity.
Reactor acknowledgement and send rejection retire only their own body edge.
The existing address commit, uncertainty and replay decisions remain in place.
Public `run_one` and native launches still produce owned DTOs before leaving the
Store scope. External `launch_reactor` validates the current saved task, attempt,
phase and unresolved-address state before sharing or queuing an effect.

Opaque `Identity(Block)` tokens compare existing edges without encoding their
values or changing refcounts. They identify allocations within the existing
stable arena; they do not keep an allocation alive or grant access to it.
Dynamic descriptor changes intentionally change the compiled carrier/collection
policy. This unreleased format has no compatibility reader or migration.

## Native checks

The complete RRts workspace at `85f9aed4` passes **172 native tests and five
doctests**. After applying the encoding-workspace prefix fix and the final
fixed-record construction change, the affected Common/Takt/Reactor packages at
`740e4618` pass **105 native tests and two doctests**. Locked offline dependency
metadata and `git diff --check` pass.

New checks cover descriptor-only length/identity access, direct owned call
buffers, a one-byte custom codec whose representation differs from `u8`, reopen
and exact final retirement, stale-generation rejection on fresh materialization,
and nested shared-record/payload retirement. Transport tests verify saved body
identity through retry, queue growth and acknowledgement; the original body
remains readable after acknowledgement. Both UnknownPeer and TooLarge rejection
return a shared body's refcount to one. A stale attempt and an already addressed
task fail before another outgoing frame appears.

The small counted-provider checks establish zero provider reads for repeated
length/identity access and one checked read per cold slice or owned call-buffer
materialization. Reusing the temporary slice cache performs no further read.
These are correctness/access-path assertions, not a Heavy16 cost attribution.

## Matched Heavy16 result

| Complete workload | Instructions | Rounds | Physical peer calls | Grown stable capacity |
| --- | ---: | ---: | ---: | ---: |
| Qualified stable `839eeb49…` | 1,132,909,046,630 | 179 | 5,616 | 324,927,488 B |
| This candidate `77ec1b8c…` | 1,069,865,439,113 | 176 | 5,526 | 373,227,520 B |

All 19,200 workflows, 594,000 visits, 202,800 attempts, 180,000 endpoint
deliveries, 360,000 transport frames and 27,600 blocks complete. Seven workflow
graphs remain byte-identical; 1,024 canonical blocks are independently verified.
There are no traps, admission rejections or reoffered frames. The auditor checks
all 54,721 trace rows. All 586 build inputs remain unchanged and the public Wire
interface matches the reference. The post-run source guard also passes.
An independent IC reviewer rehashed all raw trace files, the 586 archived/current
source inputs and 18 outputs, and recomputed the complete instructions and
function totals without a mismatch.

Admission-to-completion p50/p95/max are 84.6/96.6/100.8 seconds, versus
78.6/99.6/103.2 seconds for the qualified stable baseline. Grown Wasm capacity
remains 269,484,032 bytes. Capacity is neither live payload nor resident memory.
The wider descriptors change collection geometry; this run does not isolate the
cause of the capacity increase or of each latency change. Instruction selection
follows the user's complete Heavy16 priority.

The frozen source includes supporting workspace/bulk-codec/typed-field commits
`53d95fb0`, `44b4c199` and prefix-initialization fix `c1e54919`, in addition to
carrier commits `9723126a`, `85f9aed4` and `740e4618`. Thus the comparison qualifies
the complete candidate, not an isolated percentage for byte materialization or
saved-body sharing. The full application lifecycle, rollback/KEEP and combined
lane integration still require their selected-artifact gates. No upgrade from
the prior compiled policy is claimed.

## Evidence and reproduction

Outputs remain outside the worktree under `rrt/tmp/stable-round3/bytes/`:
[build manifest](../../../rrt/tmp/stable-round3/bytes/build/manifest.json),
[Heavy16 audit](../../../rrt/tmp/stable-round3/bytes/heavy16/heavy16-audit.json),
[post-run source guard](../../../rrt/tmp/stable-round3/bytes/heavy16/process-receipt.json),
[complete native log](../../../rrt/tmp/stable-round3/bytes/native-workspace.log),
[final affected-package log](../../../rrt/tmp/stable-round3/bytes/native-final-focused.log).
The [compact receipt](bytes-receipt.json) hashes these files. No binaries or duplicate trace archive
are committed. The canonical SDK build stage took 161.80 host seconds; Heavy16's
host process took 207.38 seconds while other lanes were active. Neither is used
as a performance comparison.

All Cargo commands export
`CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/stable-round1/targets/allocator`
and `TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/stable-round3/bytes/tmp` before
sourcing `ver1/tools/env.sh`. This selects the pinned compiler and content
freshness, including proc macros.

```sh
cargo metadata --manifest-path rrts/Cargo.toml --locked --offline --format-version 1
cargo test --manifest-path rrts/Cargo.toml --locked --offline --workspace --message-format=short
cargo test --manifest-path rrts/Cargo.toml --locked --offline -p cdk-rsx-rrts-common -p cdk-rsx-rrts-takt -p cdk-rsx-rrts-reactor --message-format=short
python3 rrts/tools/build.py --app fourcans --output /srv/shared/code/icrustmem/rrt/tmp/stable-round3/bytes/build --target-dir /srv/shared/code/icrustmem/rrt/tmp/stable-round1/targets/allocator --pocket-ic /srv/shared/code/icrustmem/rrt/tmp/perf-round9/servers/1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c/pocket-ic --reference-interface /srv/shared/code/icrustmem/rrt/tmp/store-round2/final/rrts-build/reactor_cell.wire.json
RRT_PIC_SERVER_URL=http://127.0.0.1:42653 python3 rrt/tools/run-heavy.py --artifact /srv/shared/code/icrustmem/rrt/tmp/stable-round3/bytes/build --output /srv/shared/code/icrustmem/rrt/tmp/stable-round3/bytes/heavy16 --source-root /srv/shared/code/icrustmem/rrt/tmp/stable-round3/worktrees/bytes
```
