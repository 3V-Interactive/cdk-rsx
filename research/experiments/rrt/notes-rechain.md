# Rechain RSX friction and issues

- **Certificate scheduler notifications:** source `TipCertification.recorded`
  refreshes its Control registration only when the absolute publication deadline
  changes. Rust now follows that rule when archive maintenance is disabled.
  Its shared archive/certificate driver still refreshes every recorded block on
  archive-enabled hosts so durable retention readiness remains current. This
  removes needless Control dirtiness during coalesced writes; canonical bytes,
  published tips and their fixed deadline are unchanged. Focused native checks
  cover the existing certificate/coalescing behavior. IC performance measurement
  is pending; this is not a claimed explanation of the Chat high-load drain cap.
- **Dispatch chain binding reuse:** dispatch keeps the chain Cell binding from
  its initial lookup and uses it for the final tip/counter save. This removes a
  second read of the same immutable chain directory. The binding remains scoped
  to the synchronous dispatch; reducer preparation, append, commit and listener
  ordering are unchanged. All 33 native behavior checks and the authority
  compile-fail doc-test pass. IC instruction/throughput measurement is pending.

- **Resolved crate setup:** Store's Principal codec is feature-gated. The first
  isolated Rechain build found that its SDK dev-dependency had accidentally
  supplied the feature through Cargo unification. Rechain now explicitly enables
  `cdk-rsx-store/principal` and tests without that unrelated dev dependency.
  This was a manifest bug in the port, not a Store codec bug.
- **Resolved native harness:** storing a separately typed closure for
  `Actor::read` inferred a single lifetime rather than its higher-ranked scope.
  Passing the closure directly fixes inference without API or persistence changes.
- **Good fit:** opaque child memory, generated field access and bound collections
  support independent reducers, history, replay indexes, archive receiver and
  reader cursor without raw Store arguments in business methods. No SDK edits
  were needed for these non-generic services.
- **Physical capacity semantics:** Store has no Rechain-style `canAppendBytes`
  that predicts per-library physical pages before allocation. The port uses
  record and payload-byte caps and reports this difference; it must not pretend
  these cap allocator metadata/pages. A future shared quota/reservation policy,
  if needed, belongs in Store, not a second Rechain page allocator.
- **Async qualification passed:** shared Reactor drivers own reader/archive
  physical permits and certification deadlines. Native checks and actual
  PocketIC fleet creation, partial rollover, reader callbacks, ledger/fleet KEEP,
  post-dispatch trap rollback and BLS query certificates pass. Archive versions
  and installed gzip hashes are captured in `qualification/rechain-ic.json`.
  Delayed/send-failure and full source fuzz suites remain separate unfinished
  coverage; no private timer or executor was added.
- **Wire comparison:** public block/certificate counters now preserve source
  Candid `nat`, with bounded internal addresses. Source-like action DTOs retain
  `Nat`/`Int`. RSX archive append and chain-info physical policy metadata differ;
  they must not be presented as interchangeable source archive binaries.
- **Cleanup-chain correction:** the first replay implementation incorrectly
  required the business chain's token even for identity-free bounded pruning.
  Source uses a separate unrecorded maintenance chain. Identity insertion remains
  restricted to the business chain; metadata-free cleanup may commit through a
  private maintenance reducer. Its action type/validation rejects business work.
  A dedicated regression test covers rejection, expiry and unchanged business
  state. This is a port bug, not a Store change.
- **Provisioning uncertainty:** lost archive-creation outcomes stay blocked.
  A known created principal can be reconciled through the host authority and
  subsequent status/install operations are retryable. The library never clears
  pending transfer bytes or invents a replacement principal to resume progress.
- **License discrepancy:** source LICENSE says MIT, mops metadata Apache-2.0.
  MIT source license/copyright preserved; crate metadata corrected to MIT.

- **Workspace authoring:** creating a directory matched by Cargo's `tests/*`
  glob without its manifest breaks all workspace metadata commands. Add the
  manifest and a valid target together before other files, even while deferring
  compilation for a shared build window. One incomplete directory briefly
  blocked sibling builds and was fixed immediately.

- **Resolved canonical-build visibility:** the descriptor helper calls public
  `app::root::candid()`. Native domain tests do not catch `mod root` being private;
  both fixtures now expose `pub mod root` and pass the native descriptor phase.
- **Immutable archive artifact / static-data limit:** the first raw `include_bytes!`
  embedded a 1,416,085-byte archive and the canonical validator correctly rejected
  overlap with protected zones. The SDK reserves 1 MiB stack + 1 MiB statics.
  The ledger build now deterministically gzips the whole validated artifact.
  IC `install_code` accepts gzip directly, verified in local replica
  `rs/embedders/src/wasm_utils/decoding.rs` and its canister-status tests, and in
  existing actual PocketIC16 control installs. No SDK limit or overlap check was
  weakened. Compression is build-time; raw/transport hashes have distinct meaning.

- **Unrecorded query parity corrected:** source dispatch IDs advance even with
  recording disabled, while `get_blocks`/`get_chain_info.log_length` report the
  actual history length (zero). The port initially conflated these counters;
  getters now preserve the distinction with a regression test. Business dispatch
  and its instruction path are unchanged.

- **Public settings tag correction:** the original chat correctness suite reads
  `recordTransactions` and `archiveEnabled`, while the first DTO used snake_case
  field tags. Matching settings now preserve source Candid names via serde tags,
  including real retention policies. RSX-specific physical caps remain explicit;
  no fake Motoko page/heap cache settings or persistent-layout changes were added.
  Native source-shaped decoding tests cover both disabled and enabled policies.

- **Profiling candidate, not a measured finding:** dispatch currently reads and
  replaces `ChainState` in the runtime's chain map. That record includes immutable
  bounded name/description fields alongside hot counters and handles. After the
  matched app baseline, measure this metadata traffic; a root-attached per-chain
  module or separate immutable configuration could let bound services write only
  hot fields. Do not claim this accounts for a benchmark difference without
  profiling, and preserve the single runtime/typed-chain ownership model.

- **Custom codec allocation integration, implemented:** ordinary transport Candid
  uses SDK helpers. Canonical `block.rs::encode` and `Block::validate` now also
  enter the public `cdk_rsx::codec_allocations` scope before calling the copied
  `cdk-rsx-candidx::{encode_one,canonicalize}` implementation. The SDK selects
  its existing codec allocation arena; no second allocator or codec rewrite was
  introduced. All 27 CandidX tests, 23 Rechain tests and six full fourcans tests
  pass, including exact canonical payload/hash equality with the fresh Motoko
  oracle. Paired actual-IC performance measurement is still required; native
  byte equality does not establish an instruction saving.

- **Retained collection representation:** placement is distinct from native
  representation. The old encoded-on-retained port is replaced by specialized
  native Maps/HashMaps/logs/Cells with tracked owning values and immutable Bytes.
  No placement flag silently selects an encoded retained fallback. The native
  ownership foundation is shared Store/collection machinery, not a Rechain-only
  allocator or heap side table.

- **Reader callback scope corrected:** typed action decoding and transient last
  accepted timestamp now compose above the same verified cursor and transport.
  The full batch decodes before application writes. Error/cycle callbacks are
  macro expressions; errors are delivered after the Store scope exits so their
  observers can open a fresh root scope. Native tests and the expanded actual-IC callback/cycle fixture pass, the latter
  on its own unchanged-source artifact guard. Evidence:
  `qualification/rechain-typed-ic.json`.

- **Shared cleanup adapter corrected:** source cleanup uses Control priority and
  bounded 1–60 second backoff after known dispatch rejection. The first local
  Fourcans helper used Maintenance and converted rejection into a storage error.
  Shared `rechain::cleanup` now preserves the private unrecorded dispatch result
  and replaces that helper. No extra timer, index or business state is added.
  `changed` receives the already-known earliest expiry; a transient cache skips
  marking Control dirty when expiry is unchanged, so ordinary commits do not
  needlessly inhibit Takt inline work. Fresh-scope readiness refresh keeps the
  cache exact; retries remain deadline-driven. Expiry at 24 hours is outside the
  short throughput window, but scheduler dirtiness can affect that hot path.

### Native retained conversion and qualification

Rechain constructors no longer accept a Storage selector. Replay records use
native HashMap with a native ordered expiry index; chains use native Map to
native hot-state Cells, separate cold descriptive Cells and native AppendLog
slots. Canonical payloads use immutable retained Bytes, and archives use the
same native descriptors and bytes. Archive append prepares accepted slots and
appends them under one native writer. No per-entry payload Codec is involved.
The private module envelope remains a root-attached ModuleRef; selecting an
encoded backing placement is not an alternative collection representation.

The source-derived basic and multichain examples use native object Maps and
Bytes, preserving arbitrary Nat counters, complete DCID keys and unchanged
wire types. Native Rechain 24 tests plus authority doc-test, four application
tests and eight dynamic-byte foundation tests pass. The actual native ledger
fleet/reader/certificate/KEEP/rollback suite also passes on exact artifacts
built before the compile-only ModuleRef constant-evaluation fix, then repeated
on final guarded current-source artifacts. The separate basic/multichain IC
suite also passes; see
[rechain-native-retained.md](rechain-native-retained.md) for exact evidence.

The canonical builder assumes unchanged sources rather than hashing them.
`tests/rechain-ic/build.py` now fingerprints relevant SDK/tool/library/application
inputs around every build and records the archive artifact provisioned to the
ledger and multichain. An earlier multichain build spanned the compile-only SDK
change; it is explicitly excluded from frozen-source qualification.

Opaque library handles previously composed as fields but lacked Retained on the
outer wrapper for use inside native parent Maps. After artifact qualification,
the four wrappers gained repr(C)+Retained; a focused parent-map lifecycle test is
passing, including stale transient handles after final alias retirement.
ModuleRef supplies the required owning graph. This does not justify
exposing their private memory fields or coupling services to root attachment
paths. Typed Reader callbacks/cycle observer and shared cleanup are now implemented.
The final descriptor-domain native gate passes 33 Rechain behavior tests plus the authority doc-test
and two typed-ledger tests; actual callback/cycle qualification now passes on
separately guarded artifacts against the final descriptor-domain fix. Inline observer expressions keep architecture cfgs inside the
library macro and error delivery outside the Store scope. Fourcans uses shared
Control cleanup with known-rejection backoff; its old local helper was removed.

The shared cleanup cache refinement passes six focused native tests, including
new earlier/later/empty deadlines, preserved retry deadlines and unchanged empty
expiry allowing inline Interactive work. It avoids a Control dirtiness side
effect on ordinary unchanged business commits. Evidence:
`rrt/tmp/rechain-cleanup-tests.log`. This is a scheduler-path correctness gate,
not a standalone throughput measurement.
