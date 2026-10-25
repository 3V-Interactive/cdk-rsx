The packets preserve the authors' original frozen notes and result bytes. Loose
`*-notes.md` files are presentation copies: their opening paragraph provides
portable navigation, and local Markdown links point to the corresponding file
manifest. The [index](manifest.json) records both hashes and each link remapping.
Original commands and absolute paths describe provenance; verification does not
read those paths.

- Raw query notes use “discarded” informally. Ordinary nonreplicated query rows
  actually report `disposition.state = "not_applicable"`; query changes do not
  commit. `attempt.status = "completed"` describes physical completion and does
  not imply commit. Trapped updates report `discarded`.
- The raw per-run query JSON inherited an empty-request template hash. The frozen
  aggregate correctly records `requestSha256: null` and the varying eight-byte
  nonce pattern used to force fresh physical queries. The verifier checks the
  actual execution rows and expected counts; it does not treat the template hash
  as evidence of those varying requests.
- The rollback probe's untouched `grow_then_trap` drops the `memory.grow` return
  value, so it does not prove successful growth. The touched-growth endpoint
  checks success and writes the new memory. Its 34 calls establish actual growth
  rollback. Do not describe all 68 growth-shaped calls as successful growth.
- The superseded collections smoke prose calls heap ranges 4 KiB pages. Every
  retained trace declares 65,536-byte charged heap regions; the full study and
  crossover use that geometry. Four-KiB logical stable pages are a separate unit.
- Raw's initial baseline harness failure and LLVM `readobj` crash, allocator's
  oversized install and cached-query exposure, native first failures, RSX failed
  build/test attempts, and rollback's initial harness assertion remain retained.
  They do not enter successful selected endpoint means. Deliberate invalid-input
  traps are expected rejection evidence, with their instruction costs retained.
- The crossover has 768 fresh calls and 384 reused frozen control rows. The latter
  are references to already-retained full-study traces, not additional physical
  calls. The original collections note predates the follow-up; use the separate
  [crossover note](collections-crossover-notes.md).

Original trace gzip wrappers are hash-only provenance. Exact decoded JSON bytes
are retained in shared content chunks and reconstructed by the [verifier](../verify.py).
Installed allocator Wasm gzip payloads are retained exactly and checked against
both their compressed and decoded module hashes. No compiler/server binary,
target cache, full SDK checkout, full debug source archive or full standard
library bundle is claimed to be retained.
