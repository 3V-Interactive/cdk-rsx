# Motoko advantages beyond GC: source audit of frozen RRT and HRRT

Date: 2026-10-19. This is a read-only source investigation, not a new performance
experiment. No compiler, runtime, application or benchmark was changed or built.
GC/KEEP mechanisms are covered separately by commit `bbd2b86e`,
`rrt/research/motoko-tracing-transfer-2026-10-19.md`.

The strongest source-supported differences are **compiled typed wire codecs,
compact small-value representations, specialized collection operations and
allocation placement/lifetime**. Ordinary Rust heap allocation does not reproduce
all of those properties. Both measured implementations use memory64: smaller
Motoko pointers cannot explain the results. Neither the whole-entry measurements
nor this source audit establishes how much time belongs to each mechanism.

During this investigation the user explicitly authorized replacing internal,
Reactor-wire and canonical-block Candid with `dragginzgame/ic-wire`, keeping
Candid for public application interfaces and required IC management calls. The
Candid-preserving cache proposals discussed below describe the prior experiment
plan; they are superseded, not an instruction to build another Candid candidate.
The baseline facts and boundary inventory still explain what that replacement
must preserve. Subsequent performance iterations are matched **heavy Four8**;
Chat and the small Local probes below are existing evidence only.

## Identities and evidence

Repository paths below are relative to `/srv/shared/code/icrustmem` unless an
absolute root is given. `revision:path:line` means that frozen Git blob, not a
possibly newer working file. The companion source receipt pins external files.

| Source/evidence | Exact identity |
|---|---|
| Motoko compiler/RTS, abbreviated **M** | `/srv/shared/code/motoko_experiments/motoko_sha`, `9f6ebeedc547e389a0529b4c91442e46b88fcbe0` |
| Fast plugin source root, **P** | `/srv/shared/code/motoko_experiments/plugins`; current HEAD `d635e59a6dcb23f0ca7a89ddc12b6ec93845e1b3` is not by itself the linked-build identity |
| Linked mutable-map recipe | `rrt/tmp/current-motoko/toolchain/plugins/mutable-map/build.json`: Motoko9f6 clean; plugin revision `f6285effc7db6aee6ebd5915284266202fecdc7b`, dirty=true; reviewed generator/compiler hashes match recipe |
| Frozen heap Four, **H4** | `cbd5bc27440b693cb0b044897d9d6e88b859f1aa` |
| Measured heap Chat candidate1, **HC1** | `bcda133a412feb3efed0894d26f9e16c5778d0cc`; later candidate2 `b40d59539b76eaf9dcea56e83a6d637593602dfa` changes failure Debug text only |
| Persistent helper source cross-check, **R** | `f297780a7911b4e55a5e36f59a5cdda8da340490`; selected623 binary/control pins remain in the saved Chat report |
| Ordinary Candid, **C** | Actual linked registry `ver1/.cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/candid-0.10.38`; VCS `10423fae0c84f6a3f13abf1042f28f2ae40ac3af`, `rust/candid` |
| IC metering source used for measured release | `fc21803c3c3a8dd452b3b58b959751c41fecb89c`, pinned by `research/experiments/2026-10-17-bulk-migration/ic/body-counter-metering-review.md` and its evidence JSON |
| Independent Chat audit | `rrt/tmp/perf-round3/worktrees/counted-ownership/rrt/tmp/hrrt-chat-candidate1-independent-review.json`, SHA256 `7cd77503aa3a9573e9665791f7038e277852710066fe13445f61fc4b4870ab75` |

The compiler recipe records executable SHA256
`24d8d0b951c4d2928c505ed6e91503750c83cf754d9518dcda9a265a8842beb2`;
linked release RTS `8456e47e527bbd584ee2d5d867b0c93f5596d2bcdaa87bba53c04281562c820f`.
The saved Motoko Chat Wasm is `1429db2bd5e7fa26edc838c6471c1ac1d722bbec034b314241ba39873b85ab24`.
This is toolchain provenance, not a newly matched Motoko measurement.

### What is measured

| Existing matched comparison | Persistent RRT | Heap HRRT | Interpretation |
|---|---:|---:|---|
| Four8 complete returning-entry instructions | 710,154,671,751 | 364,588,405,984 | HRRT −48.66% |
| Four8 ordinary rounds / physical batches | 149 / 2,938 | 75 / 992 | Scheduling/batching also changes costs |
| Chat64 complete returning-entry instructions | 1,390,344,540,736 | 2,225,286,334,815 | HRRT +60.05% |
| Chat64 ordinary cycles | 4,602,378,882,432 | 6,270,669,278,848 | +36.25%; cycles are not instructions |
| Chat64 ordinary rounds / drain rounds | 129 / 9 | 129 / 9 | Same offered load, not a maximum-throughput test |

Four checks close 19,200 workflows, 594,000 visits, 180,000 endpoint messages,
27,600 dispatches and 360,000 wire items, plus 512 sampled canonical blocks.
Chat checks close 79,920 unique commits, 323,676 visits, 83,916 task attempts and
9,037 evictions. Both comparisons have zero final work/transport/callback tails.
See `rrt/tmp/hrrt/fourcans-full8-comparison.json` and commit `64a4486f`,
`rrt/research/hrrt-heap-chat-2026-10-19.md`, for workload, build and audit detail.

The Chat cost redistribution is useful prioritization, not a Candid profile:

| Whole observer entry | RRT mean M instructions | HRRT mean M instructions | HRRT minus RRT total B instructions |
|---|---:|---:|---:|
| Reactor receive | 2.685 | 8.356 | +630.551 |
| SDK reply/reject callback | 1.959 | 6.165 | +467.781 |
| Public send | 4.386 | 5.942 | +124.314 |
| Timer executor | 128.719 | 31.686 | −389.615 |

These totals include decoding, application/transport continuation work, reply,
allocation, memory tracking and teardown. Callback entry is not just decoding a
reply. The observed net +834.942B does not isolate allocator, GC, Candid or Store.
Candidate1's failure Debug text differed from623; no failures occur in the timed
successful workload. Candidate2's native exact-string and actual-IC failure/API
checks qualify that formatting fix; its new binary has **no full64 performance
claim**. Candidate1 Wasm SHA256 is
`84d265b0ea545cbe0f8dfe71591817830cc2532515e81b9d2611b1d8d2c8d821`.

## Pointer width, stack and input-buffer theories

**Source facts.** M `src/codegen/compile.ml:1346–1384` uses 64-bit addresses,
8-byte heap words and I64 field loads/stores; `14349–14365` records memory64 and
bulk-memory features. Saved Wasm inspection also reports i64 memory/table types.
H4 `.cargo/config.toml` targets wasm64, enables SIMD, uses a 1MiB shadow stack
and a 6GiB module maximum. Release uses ThinLTO and one codegen unit; the compiler
is pinned nightly2026-10-15, rustc1.101.0-nightly, LLVM23.1.3. The IC management
memory limit is a separate 3GiB setting. Thus **wasm32 versus wasm64 is ruled out**
for these artifacts. Pointer compression would be a new representation experiment.

M `compile.ml:1421–1448` reserves a 4MiB linear-memory shadow stack for RTS C and
scratch work. Motoko is not universally stack-free. Generated locals can stay in
Wasm locals/operand stack; LLVM can also do that. Stack-spill volume and the
number of distinct tracked regions require emitted-code/measurement evidence.
Different configured stack capacities alone do not identify touched pages.

HC1/b40 `hrrt/crates/hrrt-cdk/src/api.rs:27–41` allocates argument capacity,
copies IC bytes into `MaybeUninit` spare capacity, then sets Vec length. There is
already **no zero-fill pass before that copy**. M `compile.ml:5429–5437` also
allocates/copies IC argument data; decoded blobs allocate and bulk-copy their
contents (`8063–8070`, `2980–2986`). Neither path is generally zero-copy.
M `rts/motoko-rts/src/memory.rs:53–62` initializes blob header and length without
zeroing the whole payload. These facts reject a blanket ingress-zeroing claim;
they do not mean other containers or allocator operations never touch zeros.

## Typed codec specialization and the actual Rust caches

**Motoko source facts.** M `compile.ml:7936–7940` generates and shares normalized,
type-specialized deserializer functions. `8742–8898` embeds the expected type
description, parses the incoming Candid header, allocates/checks type relations,
checks depth/quota and rejects leftover bytes. This is a typed compiler codec,
not unchecked trusted-input casting or omission of the incoming wire header.

For output, M `compile.ml:8691–8738` builds the static Candid descriptor at compile
time, computes value size, creates a stream with suitable capacity, emits the
specialized payload and verifies exact fill. It still sizes values, allocates
buffers and copies bytes. Its advantage can include avoiding generic runtime
type-graph assembly, repeated output metadata and serializer dispatch.

**Rust already has caching.** C `src/types/mod.rs:35–50` memoizes `CandidType::ty`
by TypeId. `src/types/internal.rs:747–775` has thread-local ENV, DOC_ENV, ID and
NAME maps. `env_clear` clears ENV/DOC_ENV, not ID/NAME. It is inaccurate to say
Rust recomputes every type fact on every call or has no runtime type cache.

Nevertheless C `src/ser.rs:22–34` explicitly clears that derivation environment
for each new IDLBuilder because equivalent recursive type knots can depend on
builder order. `239–258` creates fresh type-table, BTreeMap, TypeEnv, argument and
result buffers for that builder. `62–72` writes a header plus a separately held
value buffer to the result. The memo table reduces repeated derivation within
its valid context; it is not an immutable precompiled wire-output plan.

On input, C `src/de.rs:349–398` bounds/parses the incoming header, converts it to
TypeEnv/argument types and creates fresh cursor, subtype Gamma, configuration
and recursion state. `52–55` charges the configured header decoding quota;
`58–109` resolves the typed target. This is distinct from the retained Rust-type
memoization. Primitive-vector, text and bignum-vector fast paths already exist
(`332–335`, `1210` onwards); a universal per-byte Serde-visitor claim is wrong.

The actual ordinary SDK helpers call `candid::utils::decode_args_with_config`
(with skipping quota and reduced error detail) and `candid::encode_args`:
HC1 `hrrt/crates/hrrt-cdk/src/memory.rs:14–25`. Response `.candid`/`.candid_tuple`
uses ordinary decode_one/decode_args (`src/call.rs:358–375`).
Rechain canonical output is a **separate CandidX path**. In frozen
`rrt/crates/cdk-rsx-candidx/src/typed.rs:1334–1345`, Sources/Types metadata is
shared between derive and emit visits; the source type environment is cleared
at entry. Those bounded caches are not an endpoint-header cache. No claim about
CandidX header reuse should be transferred to ordinary endpoint helpers.

**Port-specific regression opportunity.** R
`rrt/crates/cdk-rsx-takt/src/types.rs:381–389` and `coordination.rs:96–100`
already use SDK `encode_reply`/`decode_arguments`, which enter codec allocation
scopes. H4 `hrrt/crates/hrrt-takt/src/types.rs:525–531` and
`coordination.rs:91–95` directly call ordinary Candid. The absent scope is an
HRRT port gap, not a new persistent-RRT gap. The Reactor lane is testing all four
HRRT helper calls together; no redundant persistent wrapper candidate is needed.

**Hypothesis, not attribution.** A large number of small nested messages makes
metadata and short-lived allocation attractive targets. Whole-entry Chat means
cannot quantify that share. The now-superseded Candid-preserving proposal was a
bounded cache of immutable parsed *wire* headers, plus schema-specialized output
plans. Correctness would have required identical header bounds, quotas, subtype
semantics, trailing-byte rejection, fresh per-payload state and release of cache
borrows before reentry. The newly authorized ic-wire migration attacks that
runtime metadata work more directly; its gain remains to be measured.

## Small values, collection layouts and compiler plugins

M `compile.ml:316–353` distinguishes vanilla values from unboxed tuple/word and
other stack representations. `1660–1725` uses natural primitive representations
and tagged forms; `2192–2229` avoids allocation for many option injections.
M `rts/motoko-rts/src/types.rs:158–203` uses a machine-word Value capable of tagged
scalars or pointers. Not every Motoko value is unboxed and arbitrary Nat still
needs a large-number representation. In Rust C `src/types/number.rs:13–16`,
Candid Nat/Int wraps BigUint/BigInt. Positive nonzero small arbitrary-precision
values commonly own digit storage even if decoding first takes a scalar fast
path. Existing u64 Rust fields are already unboxed. Replacing a public/wire Nat
with Nat64 changes its contract; a small-inline representation must preserve
the entire supported Nat range and its bytes.

The mo:fast implementation is not a privileged replica host service. M
`src/codegen/plugin_codegen.mli:1–9` says generators run at compiler time and emit
ordinary Wasm, sharing managed-reference barriers and synchronous callback ABI.
`59–79` provides direct local callbacks and compiler-proven scalar comparisons;
`209–221` can return Wasm multiple values without allocating an argument/result
tuple unless the surrounding context needs a managed tuple. The generated code
must obey the no-safepoint contract; a Rust port cannot assume equivalent managed
pointer safety merely by copying a layout.

P `plugins/mutable-map/compiler/generator.ml:10–32,92–109` implements degree16
B-trees with31keys and specialized binary search/shared helpers.
`packages/fast/src/Map.mo:18–24,86–109` stores managed references with direct
Nat/Nat64 ordering; compiler `compile.ml:9699–9769` can replace proven comparator
closures with scalar operations. Queue uses32-reference chunks and one retained
spare (`Queue.mo:1–38`); HistoryRing uses lazy64-slot chunks
(`HistoryRing.mo:11–55`). These are concrete locality/dispatch choices in addition
to GC. Rust BTreeMap/VecDeque monomorphization can also specialize; this audit
does not prove mo:fast universally beats the standard library. Compact reference
slots versus inline wide Rust record values are a useful controlled difference.

## Allocation placement, page charging and continuations

M `rts/motoko-rts/src/gc/incremental/partitioned_heap.rs:877–924` has a bump-style
current-partition allocation fast path. That gives compact allocation placement
while shifting reclamation work elsewhere. It is not evidence that reclamation
is free. Pinned Rust std `library/std/src/sys/alloc/wasm.rs:23–58` delegates the
ordinary non-atomic Wasm allocator to dlmalloc; do not infer OS locks from its
native implementations. Frozen HRRT's SDK codec allocation scope is a no-op
(`hrrt-cdk/src/memory.rs:61–65`). Selected persistent RRT has a32KiB codec pool;
`ver1/crates/cdk-rsx-platform/src/codec_heap.rs:39–76,110–162` preserves ordinary
individual allocation/free lifetimes and falls back to the general allocator.
It is not a reset-at-end scratch arena: returned/queued buffers may escape.

The pinned IC tracker separately charges first access and first dirtying of a
64KiB tracking region,80,000 instructions each in the recorded application
configuration. See the exact saved
`research/experiments/2026-10-17-trial-investigation/ic-runtime/source/rs/memory_tracker/src/deterministic.rs:331–361`
and the metering review cited above. The charges are visible in Counter0, not
just an end-of-message cycle fee. Stack, heap and retained/native-stable memory
can all contribute; total logical Wasm length does not give the region set.
The same pinned instrumentation gives different opcode costs for64-bit memory
access and charges bulk-memory work by length. SIMD/bulk copy can reduce opcode
work without removing first-touch charges. [Pinned IC instrumentation](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/instrumentation.rs#L341).

A mixed read/write buffer can dirty a region containing otherwise long-lived
objects. A small aligned codec pool can therefore help without reducing live
bytes. Conversely, promoting escaped output to general heap may move both copy
cost and future page touches. These are placement/lifetime hypotheses, not a
license to reset a pool while live buffers still refer to it.

The SDK callback does more than decode. HC1 `hrrt-cdk/src/call.rs:985–1021`
updates shared future state and wakes the executor. Frozen executor
`ver1/crates/cdk-rsx-executor/src/machinery.rs:225–274,389–412` polls boxed tasks,
creates wakers and manages task-table/ready-queue lifetimes. H4
`hrrt-reactor/src/ic.rs:230–261` continues transport request/ack work in those
polls. Motoko `compile.ml:10235–10270` emits result-type-specific callbacks,
recalls a continuation, deserializes its typed result and invokes the closure.
This offers compiler specialization without proving the Rust executor dominates.
Timer/self-call boundaries, fairness, cleanup and rollback behavior must survive
any continuation optimization; deleting a message boundary changes the work.

## Candid use inventory: memory versus actual byte boundaries

H4 workflow/business state is already ordinary Rust records, Rc payloads and
containers. Admission uses arithmetic PayloadSize rather than serializing state.
Internal Candid is concentrated in boundary identities and envelopes:

| Use | Why bytes exist in the frozen implementation | Valid optimization boundary |
|---|---|---|
| Public start/send/admin/query arguments and results | Public actor API | Keep public Candid under the new decision |
| Reactor Batch/Ack, Request.args, replies | Actual peer wire and queued retry evidence | New Wire format is authorized; encode once, retain exact bytes/reader contract through retries |
| Child input/request and response | Actual child-canister boundary | Change codec on both generated client and receiver; preserve graph admission and subscription order |
| Encoded Topic | Opaque subscription-map identity and peer contract | Must remain one deterministic identity on both sides; not an expendable object cache |
| Notice and Job.payload | Event delivery bytes retained until acknowledged | Preserve producer, target, sequence, retry and acknowledgement semantics |
| Dispatch identity bytes | Feed framed idempotency fingerprint, not an encode/decode cache | New format permitted; keep canonical identity normalization, framing and original successful-block duplicate result |
| Canonical block bytes | Hash/certification/replay/reader evidence | Change codec/verifier together; keep deterministic bytes and all evidence, never skip block/hash work |
| Inspection response | Public query | Keep its public Candid envelope; inspect the new internal format |
| Constructed local Event envelope | A synchronous local representation bridge | Can remove the roundtrip while keeping all validation and pending ownership |

The last row is concrete: H4 `coordination.rs:488–498` decodes a received Notice,
constructs/encodes Event, then synchronously calls the host signal callback.
`hrrt/bench/fourcans/src/flows.rs` routes to Engine.signal; the child rules decode
that newly constructed Event and then its nested Job payload. Motoko
`/srv/shared/code/takt/src/adapters/ReactorCoordination.mo:135–139` has the same
local envelope pattern. A typed borrowed Event can remove just the newly created
outer encode/decode. Notice and Job bytes still crossed the wire. Engine target,
producer, phase, visit and version checks (`engine.rs:1486–1531`), typed Topic/Job
checks, truthful size admission, pending requeue and no acknowledgement before
acceptance must remain. This is not the cause of Local-only prefix growth and
does not by itself explain the Chat regression.

## Local inline audit and what the existing pool probe establishes

Read-only audit of promotion commit `070c67b0fb2de3a6d5dd077fd4a332251309e4ad`:
Takt `engine.rs:683–739` admits one execution and runs at most32 inline steps on
its own ready queue. Reactor `scheduler.rs:440–499` checks bounded priority driver
state/deadlines; it does not refresh all drivers during inline execution.
Completed-result retention (`engine.rs:519–535`) evicts only at4096; the saved
0/128/512-population probes do not reach that threshold. No full execution or
history scan was found on this Local admission path.

Rechain `lib.rs:207–264` appends/hashes one block, not the whole prior log.
Idempotency expiry work is bounded and due-based (`idempotency.rs:111–207`).
The Local ledger prepares fixed counters. Execution/node snapshots and wider
record clones still exist (`engine.rs:105–119,748–759`); shared immutable Rc
payloads avoid deep payload clones, but this does not prove LLVM emits every
source-level clone or identify its instruction cost.

Local commit also constructs ordinary Candid replay identity, AuditJob payload,
Topic and Notice (`hrrt/bench/fourcans/src/ledger/mod.rs:191,205`;
`hrrt-takt/src/coordination.rs:440–451`). Canonical output promotion alone does
not classify these allocations. The helper-scope gap above is therefore relevant
even to Local commit. Notification preparation may happen before discovering
that there are no subscribers; simply dropping it would need a semantic proof.

The saved `rrt/tmp/hrrt/admission-{control-probe2,codec32-published-probe1}/result.json`
compares fresh four-canister instances with completed populations0/128/512 and
16 fixed135B Local starts per canister. Control decode/drop means grow
0.389/1.471/2.682M instructions; aligned pool plus escaped-output promotion is
0.305/0.305/0.305M. The body still grows: control1.264/1.541/2.268M versus
promotion1.515/3.095/4.026M. At512 the whole mean improves5.832M→5.088M.
Those facts establish placement-sensitive decode/drop cost and remaining body
growth, not a hidden linear scan or an allocator/GC causal percentage. The body
hook includes its own decoded-argument destruction. Reactor's separate15-phase
heavy Four8 profile is the next attribution evidence; do not duplicate its build.

## Highest-value next controls

1. **Implement the authorized internal Wire migration in coordinated lanes.**
   Hold workload, batching, admission limits, retries, identity certainty and
   canonical evidence constant. Keep public Candid. Pin upstream and SDK API;
   prove deterministic internal encoding and reject malformed/trailing input.
   Compare normal heavy Four8 ordinary and unchanged whole-entry observer runs.
   Reduced schema work and smaller buffers are hypotheses until those results.
2. **Keep allocation scope and output ownership explicit across the new codec.**
   Reuse Reactor's existing pool/promotion experiment, avoiding a second allocator
   change in the codec comparison. Record escaped output, fallback and actual
   entry totals. No reset arena, dropped notifications or removed canonical work.
3. **Use the heavy15-phase profile to choose compact hot-record work.**
   If WorkflowAdmission/ReducerCommit dominates, try a narrow field projection or
   separate immutable/wide payload from frequently changed scheduling fields.
   Preserve Rc lifetime/reentry rules and all indices. Do not change global pointer
   width or collection topology at the same time as the codec.
4. **Only then consider specialized local event plumbing or executor objects.**
   A typed local Event removes a demonstrable pure roundtrip. Stable waker/task
   metadata could reduce callback allocation if profiling confirms it. Keep the
   actual message count, callback permits, self/zero-timer scheduling, stale-ID
   protection and cleanup semantics. No new Chat or small-probe benchmark is
   requested while heavy Four8 is the iteration target.

No source fact here supports “GC explains the remaining gap” or “ordinary heap
must win.” The available measurements show workload-dependent behavior; the
compiler and SDK provide several specific, testable differences beyond GC.
