# IC boundary review: direct published ic-wire adoption

2026-10-29. Reviewer `/root/kernel_ic_review`. Read-only source/release research;
no Cargo/build, server, cache mutation or product edits. SDK starting point is
clean `84bfeb47f509230d073338d75b64bf7e91497359`. This is an integration/gate
recommendation, not a claim that the replacement has compiled or passed IC/perf.

**Recommendation:** use the exact published crate directly and keep only the
SDK-owned transport/domain/metadata integration. No codec fork, legacy finite
reader or compatibility shim is needed. Published0.7.21 supports the required
scratch reply API, but it does **not** preserve all fork encoder admission/cost
semantics. Full-capacity endpoint behavior and matched performance need real tests.

## Authoritative release

Root fetched the actual published [ic-wire0.7.21](https://crates.io/crates/ic-wire/0.7.21).
I independently checked its crate archive SHA256 against the saved registry
response: `7d9d4dbea25193bd0b891080e44a0fb8a4538d1d7f695423499fe4d8110a40e3`.
The saved response identifies0.7.21 as latest stable/non-yanked. Extracted
`.cargo_vcs_info.json` identifies commit
`15c8b7ac881c008b2af0bd2c3d79502605a36d0d`, path `crates/ic-wire`.
Local authoritative source is `published/ic-wire-0.7.21/` in this campaign.
The public [requested repository](https://github.com/infu/ic-wire) is useful
context; cached main-branch pages are not the release API/checksum authority.
The package's repository field points to dragginzgame/ic-wire. Pin the released
crate and resolved derive/Postcard/Serde versions/checksums in Cargo.lock; do not
silently use a Git HEAD or retain a renamed local fork/path patch.

## IC behaviors that must stay at the SDK boundary

1. `cdk-rsx/src/wasm.rs::argument_with_limits` must reject argument byte excess
   using `msg_arg_data_size` **before** `msg_arg_data_copy` or a large Vec copy.
   Retain the128-byte stack request scratch and owned fallback. Generated typed
   arguments must remain `DeserializeOwned`: upstream's optional borrowing must
   not let a loan escape the temporary request buffer or cross await. Raw methods
   retain their explicit pre-copy `max_arg_bytes` contract.
2. Replies must complete bounded encoding before **any** `msg_reply_data_append`.
   Keep owned reply destruction before calling the synchronous consumer; a Drop
   trap or serialization/allocation failure must publish no reply. The direct
   public upstream call is `native::with_encoded(value, limits, &mut scratch,
   consume)` with a local128-byte scratch. A thin SDK convenience wrapper is
   transport integration, not a fork. Pass owned `value`, rather than borrowing
   it and delaying destruction until after reply. Do not stream partially
   serialized output into the IC API.
3. `Call::with_response_limits` must still cap successful callback bytes before
   copying them. `ResponseLimitExceeded` means the peer may already have executed;
   it is not a clean reject authorizing a replacement effect. Preserve exact raw
   management/Candid calls and existing response ownership/cleanup semantics.
4. Keep typed requests as the declared parameter tuple, return values unwrapped,
   and existing native controlled frames as eleven-byte IW/u64-little-endian ID/
   direction0-or1 envelopes. Method/direction rejection precedes payload decoding.
   No extra method envelope, schema negotiation or canonicalizing re-encode is
   needed. Authentication and durable outcome/retry identity remain consumers'
   responsibilities. Retain the original immutable encoded bytes for retries.
5. Keep SDK defaults and explicit constructor/request/response limits truthful in
   both host metadata and target code:2MiB encoded bytes,64MiB conservative
   allocation,9,437,184 nodes, depth64 at this baseline. These are consumer
   budgets, not a uniform IC transport limit, allocated buffer or instruction cap.
   Keep compile-time positive/finite checks and public fixed-width integer policy;
   `usize/isize`, including nested aliases, must not acquire native/wasm32 range
   mismatches through new metadata.
6. SDK Nat/Int are consumer-defined **minimal little-endian** magnitudes with
   zero empty and no negative zero; preserve those bytes and Principal's bounded
   raw bytes. Upstream's new-contract advice about big-endian evidence is not an
   instruction to change these existing SDK types. Removed upstream
   `Error::Noncanonical` can map these domain validation failures to `Malformed`;
   keep the validation, not an obsolete error variant/reader.

Relevant current sources: `cdk-rsx/src/{wasm,memory,wire,call}.rs`, endpoint/root
macros, `cdk-rsx-wire/src/lib.rs`, and maintained `docs/{wire,initpath}.md`.
Published codec code has no reason to own ic0 transport, Store frames or callback
certainty. Existing SDK platform geometry and IC ABI widths stay unchanged.

## Real source differences: do not call this a feature-only substitution

| Boundary | Fork0.5-derived implementation | Published0.7.21 consequence |
| --- | --- | --- |
| Reply API | Implicit128-byte inline/spill scratch; one serialization pass | Public caller scratch plus owned fallback; sizing then serialization; Drop-before-consume and no-consume-on-error remain |
| Encode admission | Traversal nodes/depth plus byte-capped output; already-live input sizes are not charged | Two visited value-size charges per value plus text/byte lengths; configured allocation reserves the full byte allowance first |
| Reusable output failure | Capacity retained on failure | Contents empty but capacity may be lost on serialization failure; saved immutable retry bytes still must be separate |
| Decode parser | Postcard Deserializer, no reserialization; accepts overlong integer forms | One-pass strict primitive parser rejects overlong/overflow integers and invalid chars/options as Malformed; no decoded-value serialization |
| Collection normalization | Typed map/set/custom visitor semantics | Still consumer-owned; ordering/duplicate normalization is not globally prohibited or repaired by re-encoding |
| Former finite API | Some obsolete Method/Shape/retained-byte tests remain | Removed upstream; use existing native Serde framed APIs for the SDK's controlled frames, not a fallback layer |

The currently tested fork accepts `[0x80,0]` as u64zero; published parsing rejects
it. Canonical bytes produced by ordinary current Postcard writers should stay
compatible, but malformed-input acceptance does change. Keep shortest-form,
wrong-ID/direction, trailing-input and truncation tests explicit.

The published `with_encoded` source satisfies SDK-owned Drop/lifetime/publication
requirements. Its two passes and higher conservative encoder accounting are
material: existing tests requiring one Serialize invocation or capacity retention
cannot simply be relabelled as unchanged. Custom serializers must remain stable
and deterministic across sizing/write visits; their external side effects are
not constrained by Serde. Pure derived DTOs still need measured cost checks.

In particular, `tests/schema.rs::default_budget_admits_plain_bytes_near_the_encoded_ceiling`
and `decode_allocation_allowance_is_independent_of_encoder_input_references`
encode promises made by the fork. The latter is intentionally no longer the
upstream accounting model. Keep the first as a consumer capacity obligation and
test it with real Serde visitation; encoded length alone does not establish
admission. Do not silently shrink the largest valid request, disable accounting,
or change existing schemas to packed/bulk fields merely to hide a regression.
If consumer budgets must change, make that explicit and prove their valid maxima.
Byte-buffer versus ordinary-u8 schema/client shape can differ even when bytes
coincide; adoption of a different DTO field representation is a separate choice.

Budget units are now divided by8 before subtraction instead of multiplying each
visit by8. This is an internal arithmetic optimization, not permission to drop
allocation/node/depth checks. Published forced-inline tuning is wasm32-specific;
SDK default wasm64 performance is not established by upstream wasm32 results.

## Necessary focused and actual-IC gates

- Preserve/update the meaningful SDK tests in `cdk-rsx-wire/tests/{scoped_encode,
  bounded_decode,schema}.rs` and `cdk-rsx/src/memory.rs`. Verify known native
  request/response bytes against the published codec for canonical scalars,
  extremes, tuples, enum ordinals, options/byte adapters, Principal and Nat/Int.
  Reject shortest-form/width overflow, invalid UTF8/char/bool/option, truncation,
  wrong frame identity/direction and trailing bytes. Map normalization remains a
  deliberate distinct case; Deserialize-only types must work without a Serialize
  comparison pass. Remove obsolete finite-only tests rather than preserving APIs.
- Exercise exact byte/node/depth/allocation boundaries and one-over cases,
  nested structures and forged huge zero-sized collection lengths. Keep the
  ordinary near2MiB Vec<u8> and bulk-byte cases separate. Test default and custom
  constructor/request/reply allowances, plus public usize/isize compile failures.
- Test encoded lengths0/127/128/129 and larger output with the128-byte scratch:
  no ordinary output allocation when it fits, owned fallback otherwise, upstream
  two-pass behavior documented, and Error::Allocation/Limit paths with no consumer
  invocation. Include failure on the second serialization visit, partial buffer
  contents, owned Drop before callback and panicking Drop. Bytes cannot escape
  the callback as a loan or future. No new global scratch/borrow registry.
- On actual wasm64, call a **typed** endpoint with the largest valid request and
  largest valid response for its declared budgets/business count, not just a
  native codec loop. Include primitive-list and serde_bytes shapes, a request
  near the current encoded ceiling, default and custom limits, malformed/oversized
  rejection before business mutation, and a valid follow-up call. Incoming
  `msg_arg_data_size`/transport acceptance, decoder admission and producer admission
  are separate checks. Preserve the owned result across an async continuation.
- Use a controlled peer to return a success larger than response limit; verify
  no oversized callback copy/deserialize and no claim of clean peer rejection.
  Keep raw external Candid/management call tests. For changed persisted Wire
  interpretations, actual matching-candidate populated KEEP/trap checks and saved
  retry-byte verification remain required. Fresh native tests do not qualify an
  old image. Any old→new compatibility claim needs its own explicit qualification;
  WIRE_POLICY must still cover the exact published dependencies/configuration.

IC source support: local `wasmtime_embedder/linker.rs:522` charges argument-copy
CPU/memory by size, and `:588` charges reply append and transmitted bytes. These
facts explain why pre-copy admission and complete-before-append remain relevant;
they do not supply a page/cycle estimate. IC source HEAD49a947 and frozen measured
PocketIC6a9a remain distinct. Persistent mutation failures still trap/roll back;
no local rollback journal or protocol retry replacement is introduced.

## Performance qualification with the other root isolated

Reuse exact qualified SDK84bf controls from
`/dev/shm/newstack-compat-qualification-20261028/perf/{artifacts,results}/{rrt,rrts}`:
RRT91,443,118,419 and RRts368,554,918,082 finished replicated instructions.
Retain their exact source/artifact/server/configuration receipts. The primary
harness currently has another root's Rechain work, so do **not** assume its live
source or Work metrics match those controls. Root should use a frozen complete
harness from the control cohort and substitute only the intended SDK/dependency
change, preserving unrelated worktrees/edits. No reviewer build/cache is needed.

Run matched Heavy16 for both Nyxus RRT and Hylix RRts under the same frozen
PocketIC SHA256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`,
compiler/profile, workload, transport budgets and full work oracle. Report total
finished replicated instructions including normal maintenance, heap page fees,
latency, physical calls, cycles and Wasm/stable highwaters; preserve discarded
query scope and raw tracing limitations. Verify18,000 roots+1,200children,
594,000steps,202,800attempts,180,000messages,27,600dispatches,360,000Wireitems,
1,024canonical blocks, no rejects/traps/reoffers and full drain/retry identity.
Do not reduce work, loosen limits or mix active Rechain changes to win.

Use small encode/decode controls to explain size127/128/129, scalar versus bulk
byte/list and maximum valid admission differences. They cannot replace complete
application evidence. Two-pass encoding can cost more visits while exact-reserve
fallback can avoid growth, and the new parser can reduce decode work; neither a
win nor a regression follows from source alone. New bytes need their own actual
capture. Update the maintained initpath to the new scratch API/two-pass path and
keep old measured costs/source attribution in dated evidence. Do not invent a
runtime cost from stack size, allocation count or logical page geometry.

## Published source receipt

| Relative source path in published0.7.21 | SHA256 |
| --- | --- |
| `Cargo.toml` | `e40c77f27cb6340ac0f1e46eec25bc6e474c336e32400cc7ea9d8821178c28a3` |
| `src/native/mod.rs` | `df8f7c627e77ade866c1b2d8e56d7f4590eae3261f00a3b7b8517809ee149331` |
| `src/native/encode/mod.rs` | `57d078adce76cdc1ad446bb60a5fb676582847f5862e6754fd6564c27ebdd462` |
| `src/native/decode/mod.rs` | `0e23c8bba33c2fbe6d51bf1c1be514b95b3952a5b575c6ccbfcd4c64964b00df` |
| `src/native/parser/mod.rs` | `90effd865fbc06ca6c4cb2681dbd11a0810ec8143e700e56704171c886fdd35a` |
| `src/lib.rs` | `3fab8e43b4442550d5a0eef533fa0b3eb86d5843f86cdf79d741152c8f49e34e` |


## Final coded source review at SDK17022c2

2026-10-29. This separately appended review preserves the initial research
section above verbatim (SHA256 before append
`d456eb476ba68606400830dcb5237dfcff67e2edb08fed5a84b6396ea10bb820`).
I reviewed the clean committed SDK
`17022c294443999c716e1ad5d71bb390b946c7a7` on
`wire-upstream-20261029`; the direct core adoption is commit1f9c0bb.
This is independent source review. I did not execute Cargo, native/Node tests,
canonical builds, IC calls or performance runs and did not mutate SDK sources.

**Source verdict:** no unresolved IC lifetime, cap, domain-format or cached-schema
coherence blocker was found in the reviewed static generated-metadata contract.
The quoted output-filename issue below remains pending. Actual IC and performance
qualification are separate and were still running when this review was pinned.

Resolved implementation findings and preserved behavior:

- Rust directly uses published `ic-wire = "=0.7.21"`; the local codec fork is
  deleted. The host SDK adapter delegates every byte encode/decode to the exact
  resolved crate's exported TypeScript runtime. Its remaining schema traversal
  and value projection cover SDK Principal/Nat/Int semantics; they are not a
  second byte parser. Principal remains at most29 raw bytes. Nat/Int retain
  minimal little-endian magnitudes, empty zero and rejection of negative zero.
- IC argument size is checked before copy; generated typed arguments still
  require `DeserializeOwned`. The SDK reply wrapper provides128 bytes of local
  scratch to upstream `with_encoded`. Upstream completes both bounded passes,
  drops the owned reply and only then invokes the synchronous consumer. The
  callback receives no partial publication after sizing/serialization/Drop
  failure. Successful remote callback bytes retain the pre-copy response cap;
  exceeding it does not prove the peer effect failed.
- Cached domain graphs originally permitted stale interpretation after registry
  mutation. Codec construction now freezes metadata, the top registry and all
  reachable schema nodes, structural arrays and field descriptors. Consumed
  metadata properties are own data properties; alias accessors and inherited
  required/bound/check fields reject before getter evaluation. Unrelated schema
  objects and payload values remain caller owned. Docs state the lifetime
  contract: new metadata requires a new codec. Pure alias cycles reject;
  recursive value work remains bounded. Ordinary schemas bypass value projection.
- The original global replacement of the client runtime-module string could
  alter a legal metadata field label. The generator now accepts the import path
  directly; the `./wire-runtime.mjs` field-name regression remains intact.
- The canonical builder exports official `.mts` sources and uses the recorded
  Node24+ executable's TypeScript transform, with executable identity checked
  before/after. The Wire manifest pins the upstream release, and canonical
  dependency/tooling provenance covers resolved checksums, features and edges.
  No compatibility alias or persisted-admission waiver was added for this change.

The unchanged defaults do not imply unchanged producer admission. The focused
source test `largest_byte_request_decodes_under_defaults_with_explicit_producer_admission`
records that near2MiB plain `Vec<u8>` encoding now returns `Limit` under the
unchanged default allowance. An explicitly bounded producer allowance, or the
bulk-byte producer representation, emits the same full-capacity tuple bytes;
those bytes decode under the endpoint defaults. This is an intentional upstream
accounting difference, not evidence that the largest typed IC request has run.
Nonminimal primitive varints now reject as `Malformed`; no decode/re-encode
canonicalizer is restored. Consumers requiring earlier malformed acceptance are
not promised compatibility.

**Pending output-filename fix:** at this revision,
`ver1/crates/cdk-rsx-wasm/src/main.rs:74` still substitutes the raw output stem
inside the SDK adapter's single-quoted `./wire-codec.mjs` import. A filename-valid
stem containing an apostrophe produces an invalid or injected module specifier.
Normal current canonical application names do not contain it. Root has prepared
an isolated patch and will apply it after the live build, followed by a CLI
regression test. This review does not mark that patch landed or tested.

Root reports a passing full Rust workspace and22 Node SDK/client checks at this
revision, including accessor/inherited-field/freeze cases. I inspected the
corresponding source assertions, including owned Drop-before-consume,
second-pass failure/no consumer publication, exact-capacity decode and direct
binding-path tests; I did not independently rerun them. No actual IC/full-capacity,
KEEP, trap, durable retry or matched Heavy16 performance outcome is claimed here.
The frozen harness and server cohort described above remain the required runtime
comparison; the other root's live Rechain edits must not be mixed into it.

### Coded review source receipt

Paths are relative to clean SDK17022c2. These hashes pin this review, including
the pending quoted-filename source, rather than any later patched revision.

| SDK source | SHA256 |
| --- | --- |
| `ver1/crates/cdk-rsx-wire/Cargo.toml` | `93ff55b7ca2fbfc3d13d5c732ad620cc0de995d93c4d59ceab0901d459994dc0` |
| `ver1/crates/cdk-rsx-wire/src/lib.rs` | `2648bea6668abf86754e6fc95424a659dd78a2ddf95489ea7f1ca6c413612aee` |
| `ver1/crates/cdk-rsx-wire/src/typescript.rs` | `d37f5a83f931c3e186936468685754b4f80ecc24e9301e5d681de9988ab896fc` |
| `ver1/crates/cdk-rsx-wire/src/runtime.ts` | `7d28670f5688d548ad0ab9935bee4988e2db9c4f42fe7ab64566f06379859ff7` |
| `ver1/crates/cdk-rsx-wire/build.rs` | `2bbb5bb75c328bdcfbed56ae3e6ccd716cc5b57a9975fb9010f314994cb290d4` |
| `ver1/crates/cdk-rsx/src/wire.rs` | `0f586a394aa52e4d545e6da37c49e4080da60575cb2609b59687f84882af54b1` |
| `ver1/crates/cdk-rsx/src/wasm.rs` | `15d3684828c043b8cedec0faeca34077288cf3b34a5cf3875133faee99ba87a2` |
| `ver1/crates/cdk-rsx-wasm/src/main.rs` | `343168332dbedfcbb40d6a5cd8f5ff45c492e598a97a7e2ab324877f0b9eda27` |
| `ver1/tools/wire_runtime.py` | `8ee3bbca79e6feba9eb033e879222c16f2a7a69c5a7e29adaeac6e117426749e` |
| `ver1/tools/build-app.py` | `b31eca4262d6f12458eb3cbf4d0e007666a8e53f51dc8aebbe7af5579895c782` |
| `ver1/crates/cdk-rsx-wire/tests/client-runtime.mjs` | `00d592de7b66969ad8762551182583e0d667e3deec8a9ccee11c34627fad6482` |
| `ver1/crates/cdk-rsx-wire/tests/schema.rs` | `5beaad1431bacfca91e17a4227be6c789aac75524f68476db5ca9ca0954ce321` |
| `ver1/crates/cdk-rsx-wire/tests/scoped_encode.rs` | `e8a3400ab364a6aba2fe3dd6648c092c55ac328c43b6d205b6454caec16a647e` |
| `ver1/crates/cdk-rsx-wasm/tests/wire_bindings.rs` | `cbd00665ff25b7317bb8ff8578a49eb81150c1689dd65cb5937447969a98551e` |
| `docs/wire.md` | `dca18044a6458b6c840a9df0c5e9736596933ee472814315b40b28c99537f6ed` |


## Final SDK752637b and actual IC boundary evidence

2026-10-29. Earlier source-only sections are retained unchanged. I independently
reviewed the final two SDK deltas and reconciled the completed root-owned actual
IC fixture, without running a build, product test, server or new IC call.
The SDK checkout is clean at
`752637b4f8db93287b2abaa742e3036bb0360acd`. The quote-bearing output-name finding
is now **resolved in source** by commit
`2732fff88cfe2ee320f4c649902f8f0530cf8bdd`: only the exact static adapter import
statement is replaced, and its module specifier is JSON escaped. The direct
client generator path remains intact. The added CLI regression invokes the real
binary with `team's.wire.ts`, parses the generated import as JSON and checks the
matching codec file. Root reports both focused CLI tests pass; I inspected their
source and did not rerun them.

Commit752637b also records the transformer's binary length alongside its hash.
I independently checked the built receipt against the Node binary: Node24.11.1,
72,503,624 bytes, SHA256
`eb0e7326b8ca3c18ae3ce878566c8c154b88132c28c794f337f0f69b521d7495`.
The actual fixture's canonical manifest verifier now has complete path/length/hash
records. No remaining source blocker was found in the reviewed published-codec,
static metadata and native IC boundary scope.

### Artifact, source and runner reconciliation

The completed result is
`/dev/shm/newstack-ic-wire-upstream-20261029/results/limit-probe-final/result.json`.
It records PASS and exactly7 checks. I read its actual pinned runner and Rust
fixture; checked all394 unique manifest path/length/SHA256 records against their
current bytes; checked the375 source records equal `source-before.json`; and
checked canonicalBuild equals the detached build receipt. Source-unchanged flags
are true. The build uses wasm64, no application features, thin LTO, one codegen
unit, optimization3, abort panics and the recorded nightly-2026-10-15 compiler.
The manifest's umbrella `commit` field identifies the fixture's surrounding
harness checkout, not the SDK; the source hashes and clean SDK revision above
bind the SDK source used here.

The final Cargo.lock selects registry `ic-wire0.7.21` with checksum
`7d9d4dbea25193bd0b891080e44a0fb8a4538d1d7f695423499fe4d8110a40e3`.
The runtime adapter and core Wire source match the earlier reviewed implementation;
only the recorded filename/provenance fixes supersede its pending items.
The runner hash matches its result and manifest source record. Prepared Wasm,
manifest and frozen PocketIC hashes match the actual result. This verifies the
fixture's declared complete build closure, not a universal equivalence claim
for every SDK application or compiler configuration.

### Actual seven-check scope

| Check | What the actual fixture asserts |
| --- | --- |
| Near-cap default request/echo | A bulk-byte typed request encodes to2,096,128 bytes (2MiB minus1KiB), containing2,096,125 payload bytes. Both the update response length and every decoded byte match. Default2MiB/64MiB request/response allowances are asserted from metadata. |
| Exact default reply | `make_reply` returns exactly2,097,152 encoded bytes. One additional encoded byte produces the Wire Limit trap and the saved application counters remain unchanged. |
| Public request cap | The64-byte endpoint accepts its exact encoded boundary. A65-byte request traps at the request-byte allowance; counters stay unchanged. Source places this cap before copy/handler entry. |
| Public reply cap | The64-byte response succeeds; the65-byte response traps before successful publication, with the handler's counter mutation rolled back. |
| Strict primitive decoding | `[0x80,0]` passed to the scalar endpoint traps at generic invalid/excessive argument decoding, leaving counters unchanged. Minimal zero then succeeds. Native tests, not this generic public trap text, establish `Malformed` classification. |
| Owned values across suspension | Self and near-cap peer `roundtrip` calls compare request and decoded owned response, await a second scalar call, compare both again and return the complete payload. No Store view/frame is held across either await. |
| Oversized completed callback | A peer successfully processes a1024-byte payload and produces1026 encoded bytes. The caller's64-byte callback cap returns the exact oversized-response error. Peer accepted count rises from2 to3, so this fixture performs one peer effect and no retry. |

I independently reconstructed the large deterministic payload hashes and their
encoded lengths from the fixture recipe and reconciled the operation counts.
The large request hash is
`d861c274bbbeca706c9664e22a2c6cedf58ff3a8d028c2c5626b5ec94201698c`;
the exact reply hash is
`f211033a4d2288b56eba91d390484458c3ef630fdaafb31ae161624fee035b60`.
Final app state is accepted5/reply_started2/async_ok2/async_rejected1;
peer accepted3 with the other counters zero. These counts agree with the runner's
explicit calls and post-rejection snapshots. The source of the cap check plus
the observed error/state supports pre-handler admission; the fixture does not
instrument the IC byte-copy operation itself. Likewise, reply rejection provides
an error and state rollback rather than a separate low-level append trace.

The request deliberately leaves1KiB for the IC ingress envelope: this is **not**
an exact2MiB transport request claim. Exact2MiB native request decode is the
separate source test already described, and the near-cap actual request uses the
bulk-byte DTO representation. The ordinary Vec producer accounting difference
remains real and does not disappear because this fixture passes. The callback
case proves this fixture does not retry an already completed peer effect; it
adds no durable financial retry policy or general guarantee for arbitrary callers.
No old-SDK→new-SDK KEEP compatibility, migration, persisted Wire interpretation
alias or full application lifecycle claim follows from these seven checks.

**Heavy16 remains pending.** No instruction, heap-page fee, latency, cycle or
capacity win is inferred from this IC boundary fixture. The completed matched
RRT and RRts artifacts/results must still be joined to the frozen harness,
server/settings and exact work oracle before performance qualification.

### Final source and IC evidence receipt

| Receipt | SHA256 |
| --- | --- |
| `results/limit-probe-final/result.json` | `326d862dc29d769e2fcf7f35510b0a9d23e35d08007f1ef8f3628b489cf26644` |
| `artifacts/limit-probe-final/wire-limit-probe.manifest.json` | `422272a55401cd6652a4d4f65ee4e1a24dc4778a4a447436cebd1424f0a1efa2` |
| Prepared fixture Wasm | `5383c0c6b6cb4eca415bf4648468076f57764042c08d4906973d0818a514b58c` |
| Detached build receipt | `2d945b57c4e33f6b107e8a9387cfbd690015723d881c4d9f8bd5208227f6e76d` |
| Source-before receipt | `4d6def5748cc7601b668cd366e93a9b19fb2900bc30a3ce89d5518153b2bed25` |
| Source archive | `23d187a4f9f592a7918b255ecac81749477cbe4699ad6a7c1d11a01e0e54e34a` |
| Generated Wire metadata | `234b103b73fb4f7d61a3cb89fd8f9cdb09e650f08f45b96608f9386c66989573` |
| Actual `limit-probe/run.mjs` | `9588d71b9d238374128d5d60d123ad67d5b359a06162e2af1a6c9b13810e9e49` |
| Frozen PocketIC server | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
| SDK `ver1/crates/cdk-rsx-wasm/src/main.rs` | `c0183623931973a0d477fb5953b09b9e6699294eafe0caf83d48b0107b0ade62` |
| SDK `ver1/crates/cdk-rsx-wasm/tests/wire_bindings.rs` | `8b662b633c560ac0a235b321afe4d7dd5a0392615b6f38c0ecc6928fa8eb1dca` |
| SDK `ver1/tools/wire_runtime.py` | `6d3ef958a9e4e9c86e69f0630fc640721b55eb94e987cba6d66fd918bb5aab7d` |


## Completed matched Heavy16 independent review

2026-10-29. This append supersedes the earlier pending-performance status and
preserves those earlier review bytes. Independent reconciliation is complete for
`results/rrt-short-state` and `results/rrts-short-state` under
`/dev/shm/newstack-ic-wire-upstream-20261029`, against the original completed
`/dev/shm/newstack-compat-qualification-20261028/perf/results/{rrt,rrts}` controls.
Both actual full-work audits are PASS. I ran read-only receipt/hash/arithmetic
checks, not a new benchmark, build, Cargo test or server. Source was still clean
SDK `752637b4f8db93287b2abaa742e3036bb0360acd` during final live hash checks.

**Outcome:** this adoption has small measured instruction regressions in both
engines. Hylix also has higher simulated duration and p95 latency, while using
fewer physical calls, fewer included heap-page instructions and less grown stable
memory. Nyxus timing and physical-call counts are unchanged. The results support
these explicit tradeoffs; they do not establish a performance improvement.

### Reconciled complete metrics

Instructions below are finished replicated Wasm entries for the complete primary
work plus the normal maintenance tail. The heap-page component is included in
the instruction total; do not add it a second time. Time is simulated IC time,
not wall time or a mainnet throughput estimate. Root latency excludes the IC
ingress queue; workflow latency runs from admission to completion.

| Metric | Nyxus control → published codec | Hylix control → published codec |
| --- | --- | --- |
| Complete instructions | 91,443,118,419 → 91,522,889,570 (**+0.08724%**) | 368,554,918,082 → 370,092,109,319 (**+0.41709%**) |
| Included heap-page instructions | 47,635,120,000 → 47,527,440,000 (−0.22605%) | 53,246,880,000 → 52,755,120,000 (−0.92355%) |
| Complete simulated duration | 29,400 → 29,400 ms | 36,600 → 39,600 ms (+8.19672%) |
| Root p95 | 12,600 → 12,600 ms | 26,400 → 27,600 ms (+4.54545%) |
| Workflow p95 | 11,400 → 11,400 ms | 25,200 → 27,000 ms (+7.14286%) |
| Physical calls | 2,434 → 2,434 | 2,160 → 2,080 (−3.70370%) |
| Complete charged cycles | 364,593,148,838 → 364,752,691,140 (+0.04376%) | 914,959,914,759 → 917,787,254,905 (+0.30901%) |
| Grown Wasm memory after drain | 269,484,032 → 269,484,032 bytes | 269,484,032 → 269,484,032 bytes |
| Grown stable memory after drain | 0 → 0 bytes | 245,039,104 → 239,403,008 bytes (−2.30008%) |

These are the exact current control cycle values, including the previously
measured5,660-cycle distinction between the2026-10-28 and earlier kernel cohort.
The Hylix stable difference is5,636,096 bytes. Grown logical capacity is not live
payload, allocator occupancy or resident RAM. No cause for the call, scheduling,
latency or memory changes is proved by this paired observation alone.

Every comparison row in the root's `comparison.json` matches the independently
joined audits/results, including both complete totals, durations, p95 values,
cycles, calls, memory values and percentage arithmetic. Comparison SHA256:
`ee8c0c1a7620a39395bbb6ac91fd0098f13c33622a5d6421da811c3ddad0e26f`.

### Work, settings and isolated source cohort

All four old/new engine runs have exactly18,000 ingress/root workflows,
1,200 children,19,200 total workflows,594,000 completed steps,202,800 attempts,
180,000 processed endpoint messages,27,600 dispatches,360,000 Wire items and
1,024 verified canonical blocks. Ingress rejects, traps and reoffered frames are
zero. I checked those fields in the actual result packets as well as the audits.
The same7 workload graph hashes are pinned in each matching engine pair.

The full recorded configuration objects match:16 cells on one subnet,
1,000 ingress/s for30 arrival rounds,600ms rounds,500M instruction budget,
concurrency4096, batch1024,1,900,000 byte batch allowance,40 callback units,
complete native tracing, DTS enabled and default replica instruction limits.
Compiler verbose identity, target, host, features, feature options, Rust flags,
profile, content fingerprints and Cargo profile match each control. Both use
wasm64 with thin LTO, one codegen unit, optimization3 and abort panics. All8
recorded host dependency package/version/hash rows match, and the Bun launch
command/settings match apart from artifact/result paths and expected Wasm hashes.
This is not an assertion that a Bun executable binary hash was recorded.
The frozen PocketIC binary remains exactly
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

The new benchmark source root is this campaign's frozen `perf-source` at
`bfd3d926037cd00b2ba6f3183a58615ba190d010`; the surrounding live harness
`19a723aa5b2185df60e65dbb290cd3dc1d4ba133` contains another root's newer Rechain
work and is excluded. Controls record harnessd840e6 and SDK84bf. I normalized
source-root paths and compared the actual old/new archived source rows: no
non-SDK runtime Rust implementation source or workload graph changed. The only non-SDK
closure differences are each engine's Cargo.lock, `tools/build.py` and the old
vendored blake3 Cargo.lock no longer being in the new selected closure. The engine
lock diffs replace the fork/derive0.5 with published0.7.21 and its bytemuck
addition. The builder diff exports the official host runtime. The benchmark
source diff only changes which Wire runtime files are archived in its receipt;
Wire-client/adapter/runtime files change as required by adoption. Load logic,
measurement/maintenance helpers and the full auditor remain byte-identical.
The different source/build paths and the SDK/dependency/provenance changes are
included in this qualified candidate; no binary-identity or isolated upstream
microbenchmark attribution is claimed.

### Independent verification depth

For all four cohorts I verified the actual prepared Wasm, every declared artifact
output, every archived source entry's decoded byte length/hash, the source-before
join and closure hash, complete result hash, launch/manifest join, embedded
harness source hash and its launch guard, zero-exit source-unchanged process
receipt, complete/primary trace index sums and tail arithmetic. The old source
archives are used as frozen evidence; I did not assume the now-changed primary
SDK/harness still matches old source bytes. Every new launch guard path was
also hash-checked live before allowing the source freeze to advance.

| Cohort | Source entries | Artifact outputs checked | Launch guard paths | Compressed shards hashed | Raw shards independently sampled | Raw rows sampled |
| --- | --- | --- | --- | --- | --- | --- |
| Nyxus control | 967 | 20 | 1058 | 1648 | 12 | 300 |
| Nyxus published | 952 | 22 | 1059 | 1648 | 12 | 300 |
| Hylix control | 870 | 20 | 961 | 1840 | 12 | 157 |
| Hylix published | 855 | 22 | 962 | 1920 | 12 | 154 |

All trace-index cell/shard ledgers were independently summed, with primary-prefix
identity, sequence intervals and all compressed shard hashes checked. The bounded
raw sample selects cells0/7/15 at initial, middle-primary, end-primary and final
exports in each cohort. Its raw lengths/hashes, exact module identity,
nontruncation/no-drop flags, finished instruction and included-page accounting,
range bounds/dirty containment and replicated-versus-discarded summaries match
the ledger. It contains both replicated and discarded rows. I did not decompress
and re-audit every raw row; the unchanged full auditor reports44,272/44,272
Nyxus old/new rows and43,680/43,702 Hylix old/new rows. Its complete raw audit
remains the evidence for rows outside my explicit bounded sample.

Discarded query/inspection work is retained separately and not added to the
replicated total: Nyxus old/new8,719,716,313/8,662,256,907 instructions;
Hylix old/new18,121,124,522/17,691,485,546. The normal replicated maintenance tails
are included, including the new Hylix2,377,851-instruction tail. Aborted DTS
attempts and scheduler-only accounting are outside these finished-entry totals.
This is a measured page component from the frozen server, not an estimate from
4KiB/64KiB geometry.

The initial `results/rrt` attempt has returncode1, an ECONNRESET at the
`/instances` request and a zero-byte reserved result JSON. It supplies no
completed performance measurement. Root reports using the shorter
`RRT_PIC_STATE_DIR` for the subsequent successful run; I do not infer a server
root cause or prove whether the failed HTTP request created any server-side
instance. Only the completed `rrt-short-state` run enters this comparison.
The failed launch/process receipts and log are preserved separately.

No upgrade occurs during Heavy16. The auditor's `typed-root KEEP` label describes
the artifact's persistence capability; it does not qualify an old fork-built
image for the new SDK. The actual seven-check fresh-image IC boundary fixture
above and these matched performance runs provide no old-SDK KEEP/migration or
unchanged persisted Wire identity claim. The known native producer-accounting
change and strict malformed-input rejection remain explicitly documented.

### Frozen performance evidence hashes

Paths are within the old/new roots stated above. `result` denotes each cohort's
single full `heavy-sustained-...json` packet. Full hashes below bind the reviewed
cohorts; they do not reuse or relabel a previous candidate's measurement.

| Cohort | Evidence | SHA256 |
| --- | --- | --- |
| Nyxus control | heavy16-audit.json | `d83ec2b2e4bf096104be6eaef36f7e40b7df24cc3818ffe488ad1889206fcafe` |
| Nyxus control | complete result | `d9969be10b6621318938618ab2f9bef7e7477e71f9fc0ee9df59d016f6a4afb9` |
| Nyxus control | artifact manifest | `45798255973119c45f89a93a5bf5d1fbe2bdaae42d26e7f9d89fbf1656e62cad` |
| Nyxus control | source archive | `9425833d9dc6b172ab9ed7d90e934d1baabf45878b80d99c3e6313547ce1d1f4` |
| Nyxus control | source-before | `6aaeffc1689cdd2f8de04fcefa479917a1b50dee3c3728c2169f67cdbbba6262` |
| Nyxus control | primary trace index | `c01a4fa7cc8a2852e0a25bce6146e4f7d91d94d2846e6a62d0ac87c3723c8138` |
| Nyxus control | completed trace index | `feb2c485505c376da7161d80c33ffb4ab56275727cc788778f5740398b517a82` |
| Nyxus control | launch.json | `3b2b38a3d2c3e572c524d92379585b3e2b535ea17dccb36472004111b368dba3` |
| Nyxus control | process-receipt.json | `56800d15d821f13a2aafd98094d71123ed48fbd7ae6014c52c25e449c17f9ec9` |
| Nyxus published | heavy16-audit.json | `af8a69b8fdab1ebc7318baacc816bb6541b9f3deec77ecda07d3de4a4b1daf2d` |
| Nyxus published | complete result | `fb4900738b796bbdca95f2499fc3ca2278b693cab1aa5a720ddc16deefc76187` |
| Nyxus published | artifact manifest | `d20c9b1758fa62d4c6621115b408fd1fd2a454389a6dadd94d4bf2aad81f3100` |
| Nyxus published | source archive | `63f228d2cac7d248ed7d8fe33dd85f98d268a9061b4e46b709bbf6810ebd4d1f` |
| Nyxus published | source-before | `863d7eb6b109fbb55531b54db88f0b8e38149e1e07780a1b4d8978301a71efcb` |
| Nyxus published | primary trace index | `1b1e043af7bfb9f1eb0516e6950483d431676bebd2bb123dee3a22d714778756` |
| Nyxus published | completed trace index | `70de26192ad78e17aa74cc06ef05115d9d5070c712018b0b460554d7796e4a2a` |
| Nyxus published | launch.json | `5c0909f788eeae6d381a9db8ccb964d2428ace5e98b742d22b810f5508d10b12` |
| Nyxus published | process-receipt.json | `1e2f8e7bf3d15a204d0efc2cf6edfafdca4d119b3cb313527858692e4e98f038` |
| Hylix control | heavy16-audit.json | `f913e528a06c6b78b45fd2f0d10fe72aaae29ad9a94e868cb01f2e8684918dd3` |
| Hylix control | complete result | `e04886b957bf379f6a42fe242a2eeb17b69bb89516c488e2bdda8f2d5684a42e` |
| Hylix control | artifact manifest | `11a89b8d68629c4fa492f4af5750b7d43d9d93f2eefc106593e814ac20e8f1ba` |
| Hylix control | source archive | `ede64b57c0dfe08a74edca7880bc3cb49aeb1648596afbc9094ab47f377b414c` |
| Hylix control | source-before | `45846871666777e0f9795e76387c06f91473eeb0ada4d04f1853945c305c7a25` |
| Hylix control | primary trace index | `88abaaa20416b1ea87b1f3f83c3edb3de648a6bb9a425a7d2ff900c1c1ee1078` |
| Hylix control | completed trace index | `7815a64bd5bfb313776e45983553e9b49506282bb90740c6a0a17bc833df1a73` |
| Hylix control | launch.json | `2ae48f56a1756aff0e1ac303f4bb1a3ce1fe3e4206aa4b717662abf51e80530c` |
| Hylix control | process-receipt.json | `c436a41a21d71f865fe9e6fc79ba18a79cdc127f1dd8a46443e39aacf0cab09f` |
| Hylix published | heavy16-audit.json | `22f0cff5c595b1e5e88e779ff4be44652678b808b448f06d70a3f25dd097a9f9` |
| Hylix published | complete result | `e39b3e58a63d8bc9a10ae53b1ebc4087a9e76ab0dec8a47c12b9ed0eadc853b8` |
| Hylix published | artifact manifest | `2dc7750d46c0fd82d9837142fc56b7d938fefb8357c941f9c4dbf0c4acab8876` |
| Hylix published | source archive | `61da8228d5ea25009703a8acf8d36729a1706b8ffdc52ad3e39177d1941e009a` |
| Hylix published | source-before | `a7fbc32acaf3bda30e376169188741fe1cfa8d3b6d98bc4eef104c51cd0911a6` |
| Hylix published | primary trace index | `e8a2cce2a6a54c413314d01fabf677e87a7d9ff07157cb21555688e2550de2ae` |
| Hylix published | completed trace index | `fa20e1085dc009d13e7337bca3f6095d0532fa064c1e4501a5c93bad3cc4e4e6` |
| Hylix published | launch.json | `9816ee6874a40b61dcaaedb923eb97a73dc1f4194be278e20ec59f845994de7d` |
| Hylix published | process-receipt.json | `5de8ddb72ce12140845ef1750c963569f17080bc075f6ae1ff4c78fe144763e9` |

New Nyxus Wasm:
`9d8a65c8ec4417d0aec5d0cbef6d32eb5dfb4f5e6c9491158589a9f484f222da`.
New Hylix Wasm:
`88c54de28b0a32d59f66768158028c74223bd0b3b2e3fde9115f035284b91665`.
Control Nyxus/Hylix Wasms remain870bd05c/f462e8d7 with the complete hashes in
those manifests and prior qualified reviews. Full auditor SHA256:
`519c865e8e99ca8f804188e23601ad5754ac4d744c46858030d8b9060f5cf68f`;
trace loader:
`1277b31021170740316182325823249eacd81b0b0fcbedc7948791713c6290f1`.
Initial failed RRT process-log SHA256:
`d5abf37866261c1997ffd46b27165b27667bbe18922aa31b2933a59aba4e7b94`;
failed process receipt:
`2ee94b260d16ca2a5f4e8c26837b407fcf1b3142f557b103e5865f87ec8e33f2`.

The final review is frozen after this append. No remaining receipt/source join
blocker was found; the quantified performance regressions are retained in the
release evidence and must not be summarized as a speed improvement.
