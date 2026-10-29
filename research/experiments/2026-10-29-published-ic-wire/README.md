# Published IC Wire adoption

The SDK now resolves `ic-wire = "=0.7.21"` from crates.io. Its verified registry
checksum is `7d9d4dbea25193bd0b891080e44a0fb8a4538d1d7f695423499fe4d8110a40e3`;
the published source records commit `15c8b7ac881c008b2af0bd2c3d79502605a36d0d`.
The local `cdk-rsx-ic-wire` fork is deleted. No older codec or queued-byte
fallback is retained. SDK source: `752637b4f8db93287b2abaa742e3036bb0360acd`.

## Integration

`cdk-rsx-wire` retains SDK domain types and host endpoint descriptions. Native
encoding/decoding delegates directly to the published crate. The SDK reply
wrapper lends a 128-byte scratch buffer to upstream `with_encoded`; owned
results are dropped before reply publication. Upstream performs sizing and
serialization passes and charges visited input geometry during encode.
Existing 2 MiB encoded and 64 MiB allocation defaults remain unchanged.
Bulk byte fields use the Serde bytes adapter; a near-cap ordinary byte vector
needs an explicit producer allowance, while default decoder admission is tested
independently. No global allowance was increased to conceal this difference.

The client adapter projects Principal/Nat/Int values into upstream schemas;
upstream implements byte serialization and parsing. Codec metadata is immutable
for its lifetime, checked and frozen once at construction. Payload values remain
mutable. Node 24's TypeScript transformer produces the JavaScript runtime from
the resolved crate's source. Canonical receipts bind the transformer binary,
generated assets and complete dependency closure. Active consumers and 18
additional workspace locks were updated; historical evidence was preserved.

## Qualification

- SDK workspace: 1,031 passing tests and 10 ignored, followed by the two passing
  CLI tests after the quoted-filename fix (one additional distinct test).
- All 48 JavaScript client, graph-artifact and crypto packet tests passed.
- Current primary RRT workspace: 287 passing native/generator tests; RRts: 264.
- Builder/concurrency tests: 56 passed; compatibility tests: 12 passed;
  crypto builder tests: 11 passed. HRRT workspace and the Wire crate for
  wasm32 passed compilation checks. Actual IC checks used wasm64.
- Seven actual PocketIC boundary checks passed: a request of 2 MiB minus
  1 KiB, an exactly 2 MiB reply, request/reply rejection with rollback,
  malformed primitive rejection, owned values across two awaits and a completed
  peer response rejected by its callback cap without retry.

These checks establish a fresh-install baseline. They do not qualify an
old-SDK KEEP upgrade or create an admission alias.

The [Heavy16 comparison](../../benchmarks/heavy16/bench-2026-10-29-published-ic-wire.md)
records the instruction and latency tradeoffs. Workflows and library
implementation sources are frozen at harness `bfd3d926`; this isolates the
codec replacement from the concurrent Rechain changes later committed as
`19a723aa`. Primary RRT native tests also passed with those newer sources.

## Preserved failures and evidence

Review found and corrected mutable alias metadata, inherited/accessor schema
fields, and runtime-import replacement that could alter legal labels or produce
invalid quote-bearing module paths. The first IC artifact verifier rejected a
Node provenance record missing its byte length; the final artifacts include it.

The first Heavy16 attempt failed at PocketIC instance creation with a socket
reset and produced no workload result. Using
`RRT_PIC_STATE_DIR=/dev/shm/rsx-wire-pic-20261029` allowed both runs to complete.
Use a short state path for deep experiment worktrees. This changes host temporary
storage, not the workload or replica instruction limits.

`evidence/run-packet.tar.xz` preserves actual artifacts/tools, source archives,
native/client logs, the IC probe, failed-run receipts and complete Heavy16 trace
shards. Its `FILES.json` binds every contained input before packaging. The
[comparison JSON](comparison.json) contains exact control/candidate totals.
Controls are reused from the separately qualified
[October 28 run](../../benchmarks/heavy16/bench-2026-10-28-compatibility-tooling.md),
not rebuilt or rewritten. See the adjacent peer review for independent joins.
