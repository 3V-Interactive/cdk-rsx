# Candid boundary audit after the Wire conversion

This is a source audit, not an execution or performance qualification. It reads
RRT `5938b76080e0f1c0677ce0974db7b0c8d062dc83` and HRRT
`230e996d91d81b43236e98e8baae92bc62cbd968`, without modifying either frozen
benchmark source. Searches covered codec calls, Call argument/reply helpers,
generated transport selection, constructors and self-calls in the runtime,
examples and Fourcans sources. Candid imports and `CandidType` derives alone do
not establish that an internal operation encodes Candid.

The selected policy is Wire for controlled Rust messages, Reactor transport,
Rechain payloads and selected identity bytes. Public actor interfaces and external
protocols requiring Candid remain Candid. There is no decoder that tries both
formats. Wire decoding retains upstream's own canonical comparison; the
conversion does not add a second consumer canonicalizer.

## Converted runtime paths

- RRT and HRRT Takt `types.rs::encode_message` / `decode_message` delegate to the
  common Wire API. Generated Reactor requests and replies select these helpers.
- Reactor receive, acknowledgement and continuation self-calls use raw method
  frames. They explicitly supply request bytes instead of using Call's empty
  Candid default; response bytes go through the matching Wire decoder.
- Rechain canonical payloads, replay identity projections, archive append,
  archive initialization and internal Reader polling use Wire. Public
  `get_blocks` remains a separate Candid interface from `get_blocks_wire`.
- SDK timers use a private Wire task-ID request and unit response, with the same
  existing executor/callback machinery. Raw endpoint metadata declares the
  executor export.
- Zero-extent `WireProtocol` markers in the RRT Reactor, Rechain and Takt memory
  contracts change root admission even where a queued byte buffer's geometry is
  unchanged. They reject old queued formats before resume; they are not old-queue
  converters or per-message schema parsers.

## Frozen Candid findings and current follow-ups

The first two columns preserve the source inspected at 5938/230e. The final column
records subsequent source changes; it does not relabel or rerun the frozen
benchmark artifacts.

| Source at the frozen revision | Frozen classification | Current follow-up status |
| --- | --- | --- |
| RRT `cdk-rsx-takt/src/types.rs::encode_native_message` / `decode_native_message`; HRRT equivalents | Explicit public/external actor transport. Generator `emit.rs` selects these only for the declared Native method branch; the Reactor branch uses Wire. Selection is compiled, never inferred from failed decoding. | Retained public interface, not an internal fallback. |
| SDK and HRRT `argument`, `encode_reply`, `decode_arguments`, typed endpoint macros and Call Candid helpers | Public actor encoding and reusable external-call API. Controlled internal callers explicitly supply raw Wire bytes. | Retained for declared public/external contracts. |
| IC management `install_code`, canister status/settings and other management calls | Required external interface. Its outer Candid message is distinct from the installed canister's opaque `arg` bytes. | Outer management calls remain Candid; private archive arguments are Wire below. |
| RRT `rechain/src/ic.rs::ArchiveDriver::work` empty KEEP `arg`, plus SDK `root.rs::__upgrade` | **Private lifecycle Candid remained in 5938**: archive `encode_reply(())` matched generated Candid-unit decoding before Store reopen. Changing only the caller would fail. | Follow-up `074c37bc`, imported as `1c5247ef`, adds paired `upgrade_decode` / `upgrade_max_arg_bytes` and the framed Wire-unit archive caller. No Candid fallback. Source/native/Wasm checks are separate from the 5938 heavy result; that workload does not exercise archive KEEP. |
| RRT market normalized participant identity and local transaction memo | **Internal Candid remained in 5938**, outside the heavy Fourcans/Chat path. | Market continuation `466c6be3`, imported as `dce24cb5`, converts these and private financial DTOs to Wire, preserving public actor DTOs. Its two lock dependency edges are separate from the frozen revision. Native source checks do not qualify the unrun original IC scenarios. |
| HRRT Fourcans `codec_qualification.rs::codec_await` → `codec_ping` | **Controlled diagnostic Candid self-call remained in 230e**. It is gated by `codec-qualification`, excluded from normal heavy artifacts. | `c5207ec6` converts the request/reply to framed Wire. The all-features wasm64 check is a source follow-up, not a new measurement or an edit to the frozen heavy artifact. |
| RRT `examples/reactor-probe` direct roundtrip/response/count endpoints | Deliberate public Candid Call/response fixtures, separate from Reactor's raw controlled transport. | Retained tests of declared public methods. |
| HRRT `admission_profile.rs`, public actor/native tests, Rechain public settings roundtrips, DCID conformance examples | Public wrapper diagnostics or tests of the external representation; no retained internal reader found. | Public-interface scope remains explicit. |
| Inspector/public query DTOs, Candid numeric/principal types and `CandidType` derives | Public projections and ordinary Rust values; references alone do not perform codec work. Private Wire adapters avoid `deserialize_any` while preserving arbitrary integer range. | No codec fallback is implied by these types. |

The frozen archive source also exposed a relative `init_decode` path expanded
inside the generated lifecycle module. The same `074c37bc` follow-up resolves
init/upgrade callbacks at their root declaration and checks their result types in
native compilation. Fully qualified init paths already worked in the original
canonical proof. This fix and the new Wire-only upgrade hook introduce no
legacy reader or queue migration.

## Obsolete codec removal and current documentation

No consumer Cargo dependency or runtime use of `cdk-rsx-candidx` remains at 5938.
Its workspace package existed only because `crates/*` included the abandoned
crate and its own tests. This cleanup removes that crate, its tests and its lone
lock entry, plus the stale source-guard directory name. The RRT catalog, basic
example and generator schema description now describe the selected format.
The reserved `TaktCandidX` source-validation token remains a source-policy fixture,
not an executable reader. Historical dated reports, frozen controls and their
recorded byte formats remain historical evidence.

The SDK authoring contract is in [`ver1/docs/wire.md`](../../ver1/docs/wire.md).
It documents limits, owned byte values, raw endpoint and init signatures,
private timer framing and the public DID/raw-inventory union. This audit makes
no claim that source conversion alone qualifies raw exports, upgrades, workload
behavior or performance; those require their separately frozen artifacts and
matched measurements.

Cleanup validation uses native offline workspace metadata and locked wasm64
metadata. The lock delta removes only the unused local codec package; there are
no dependency version changes and no new runtime benchmark or lifecycle run.
