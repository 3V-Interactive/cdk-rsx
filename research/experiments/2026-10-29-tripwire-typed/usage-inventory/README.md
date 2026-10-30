# Maintained Tripwire usage inventory

No remaining concrete known-child/list conversion was found in the **pending
maintained source** after the two SDK test cleanups below. Main was still
`5f7d9f60`/SDK `4af0ec8` during this audit, so these conclusions include the
reviewed integration overlays rather than claiming main already contains them.
No product source, Cargo build, generated workflow or frozen artifact changed
in this read-only inventory task.

[The inventory](inventory.json) records 221 path/revision/SHA256/disposition
entries across main context and pending overlays. It excludes dated research,
playground source snapshots, generated/OUT_DIR outputs, caches, targets,
artifacts and vendor source. Only the intended maintained paths of frozen
integration commits are inspected from their Git blobs.

| Maintained source | Disposition |
| --- | --- |
| `rrt/bench/fourcans/src/protocol.rs` | `14186853`/`3eca7cfd`: bounded `Nested<CommandMessage,1M>` on the present Command/Action carriers and `Nested<DispatchErrorMessage,1M>` on failure. Direct final output writers remove temporary child buffers; selected known variant spans open exact windows. |
| `rrt/crates/cdk-rsx-common/src/tripwire/mod.rs` | Same overlay removes generic whole-child `nested` copying. Shared magnitude contract and typed Common tests use the current API. |
| `bench/protocols/tripwire-20/src/{tripwire_types,tripwire}.rs` | `96d20d0b`: cases13/14 use `List<Row,4096>`, direct parent Args and typed iteration. Raw rows in models/tests are independent cross-codec byte/checksum oracles. |
| `bench/protocols/tripwire-codec{,.test}.mjs` | Same overlay composes nested/list records from native schema references; no duplicated child codec in callers. |
| `bench/protocols/tripwire-nested-lists/src/tripwire.rs` | `c20304fe`/`bc364317`: typed Address and fixed/variable lists, direct Args and source-backed child access. Raw mutations belong to malformed-input tests. |
| `cdk-rsx/ver1/crates/cdk-rsx/tests/tripwire.rs` | SDKb8 already uses `Nested<Payload>` in the facade fixture. |
| `cdk-rsx/ver1/crates/cdk-rsx-tripwire/tests/nested_source.rs` | Follow-up `74b4e6c`: positive `Outer.frame` now uses `Nested<Inner,512>`, direct InnerArgs and getter. Separate `RawEnvelope` preserves genuine opaque Source copy/uninit/empty-range tests. |
| `cdk-rsx/ver1/crates/cdk-rsx-tripwire/tests/structure.rs` | Follow-up `74b4e6c`: selected Partition uses `Message::open_window`; raw Bytes remain essential for injecting malformed child directories. Entered flag changes only after successful open. |

The [75-case/4,324-byte corpus receipt](../usage-native/summary.json) covers the
maintained RRT migration and actual old/new producer equality on SDKb8, with an
SDK4af control. The SDK follow-up [patch](sdk-test-followup-74b.patch) and
[native receipt](../sdk-test-usage/summary.json) cover the two final test-only
changes. Read-only review independently matched their two Git blob hashes to
identical before/after source maps and verified nine passing tests in the log.

## Correct byte and packed fast paths

- Reactor `src/transport/tripwire/{mod,rows}.rs` remains a specialized frozen
  contract: heterogeneous row kinds, principal tails, shared data cursors,
  priority segments and ACK prefixes. It already uses generated fixed row
  records. Generic List would alter count/directory bytes and its validated
  retained-copy schedule. The large parser and its native tests were reviewed.
- Rechain `src/block/tripwire.rs` and Takt `src/coordination/tripwire.rs` are flat
  message records. Rust DTO grouping does not imply an encoded child frame.
  Workflow inputs, topic keys, event payloads, policies and history bodies are
  opaque here; their schemas must not be guessed.
- Fourcans Nat magnitudes, metadata/memos, optional empty spans, packed
  caller/value tails and scheduled block-id sequences remain bytes. The last
  sequence has no count prefix, so List would change its bytes. Prepared Actions
  retain exact saved identity bytes rather than reserializing them.
- Path/storage bodies are opaque uploads; retain direct Global/Nyxus fills,
  stable streaming and early rejection. The100-method generator deliberately
  tests primitive layouts, not nested DTOs. Its generated output is not edited.
- Callback probes open complete Batch/Turn frames with `with_slice`. Raw-u64 echo
  and malformed ACK bytes deliberately test the physical callback boundary.
- SDK `tests/slice.rs` tests `BytesView::Source` borrowing; `tests/windows.rs`
  tests raw-window range/lifetime semantics; `tests/nested.rs::RawOrder` is an
  independent current-format byte-equivalence reference. These current primitive
  APIs and negative/reference fixtures are not legacy compatibility adapters.

## Documentation

SDK `docs/tripwire.md` lines59–64 in b8/54d had recommended an adapter closure
for a known child. [Commit b549's exact guide update](guide-update-b549.patch)
now leads with `Nested<Child>` and the generated getter, and uses
`Message::open_window(field.window(), cap)` inside an explicitly selected tag's
branch. No additional old nested guidance was found in current SDK/harness
usage guides, SCOPE examples or package READMEs.

Keep `Inner::with_slice(span.as_slice(), limit, ...)` when `span` is an entire
already-owned retained frame, and keep ordinary top-level `with_slice` and
`with_source` entry examples. They remain correct; they should not replace typed
known parent fields. The current guide makes that distinction.

SDKb8 through54d changes only three inline annotations in SourceWindow; caller
API and layout do not change. `b549` is documentation only, and `74b4e6c` is two
test files only. Their integration can stay separate from runtime qualification.
