# HRRT Wire conversion

The current experiment is based on the qualified heap runtime `070c67b0`, with
latest Chat source imported but only the heavy Fourcans8 benchmark selected.
The explicit user format change replaces internal Candid messages and canonical
block payloads with `ic-wire = 0.4.4`; no previous queued-message or block reader
is retained. Public application actor APIs and native public participant calls
remain Candid. No Store or persistent allocator was added.

Reactor receive/ACK and private continuation calls use the shared 11-byte Wire
method/direction envelope, common IDs and limits. Exact queued request bytes,
sequence/ACK prefixes, authentication, retries, scheduler priorities, physical
permits and budget accounting retain their prior behavior. Shared immutable
frames serialize directly without building copied outbound projection vectors.
Takt inner requests, event/coordination payloads, idempotency memo identity bytes
and canonical actions use typed headerless Wire. Blob fields use bulk byte
serialization. Arbitrary peer integer values use the shared checked Nat/Int
carriers; stored finite-domain fields and child addresses keep their actual
u64/u32 domains. Oversized business values still reach the reducer’s rejection.
The new child request has only its twelve actual request fields, with no prepared
operation carrier. Its topic/block bounds still apply.

Canonical Fourcans Envelope serializes only its action, excluding transient now
and prepared identity. Native Wire allocates its final canonical output directly
on the ordinary general heap so published blocks do not occupy the small codec
pool. Other SDK Wire operations use the existing safe 32 KiB ordinary System
locality allocator, with its normal free/realloc, pool-full fallback and escaped
ownership behavior; there is no reset or retained-memory startup.

Native SDK/Reactor and workflow/Rechain tests pass. The plain builder requires
a copied, hash-pinned native Fourcans action verifier in its output manifest; the
unchanged graph completion, 512 block checks, block hash and certificate checks
remain benchmark gates.
Archive fleet/Reader support is still explicitly absent from HRRT. Upgrades are
unsupported and discard heap state; reinstall starts fresh ordinary heap state.


## Matched heavy Fourcans8

Frozen runtime `230e996d` has 270/270 build inputs matching Git. The normal and
complete-entry observer runs both passed the full 18,000-root workload: 19,200
total workflows, 594,000 steps, 180,000 endpoint messages, 27,600 dispatches,
360,000 logical wire items and 512 typed canonical block samples. All errors,
traps, pending work, permits and callback units ended at zero. Both runs had
identical final rows, round series, latency and placement.

| Measure | Prior heap `070c67b0` | Wire `230e996d` |
| --- | ---: | ---: |
| Complete successful-entry instructions | 314,069,012,312 | 194,932,653,844 (−37.93%) |
| Ordinary charged cycles | 807,919,309,677 | 557,849,018,287 (−30.95%) |
| Rounds | 67 | 62 |
| Physical batches | 1,011 | 1,268 |
| Admission-to-completion p95 | 24 s | 21 s |
| Raw Wasm file | 3,348,487 B | 2,616,884 B |
| Packaged Wasm file | 3,363,443 B | 2,630,846 B |
| Bun gzip installation bytes | 802,402 B | 660,117 B |

The instruction total includes returning update/timer/callback entries,
allocation/drop, executor work and IC tracking charges with the matched observer
overhead. Installation and the native block verifier occur outside measured
load. It is not replica-only accounting or a mainnet throughput prediction.
Management `wasm_binary_size` matches the Bun gzip installation size, rather
than the uncompressed Wasm file. Logical heap memory is recorded separately.
Public Candid changed only by removing the two internal Reactor methods and
their protocol-only types from the advertised service.

Evidence is in main `rrt/tmp/hrrt/fourcans-icwire-full8-comparison.json`; raw
ordinary SHA is `1b56a1232d0138edc52bf981918776ce8ecc6f9fca6c7f16466c6f16654480e7`,
and raw observer SHA is `4a7fdfc2d77bac84c8c28df494de10d064122e3d6cce04d78af224e59b5830ea`.
The unchanged observer preserves all 2,617 original function bodies and redirects
exactly four actual callback table slots. Independent source, artifact and full-run review receipts are archived beside
that comparison. The full-run receipt SHA is
`be3a98f43308caa6bf6d12da50506f8af80ccf8f9a1473471f0f6399c2e3b0fd`. A first deep-worktree launch
stalled before IC instance creation and submitted no work; its empty output is
preserved separately. The same frozen runtime and harness succeeded from the
shallower HRRT worktree.

After measurement, the sole changed HRRT Rust source is the disabled
`codec-qualification` probe:
its private `codec_ping` self-call now uses raw framed Wire too. That optional
probe was not compiled in the measured `codec-locality` artifact. This is a
source completeness fix, not an additional performance result; measured source
remains reproducible exactly at `230e996d`. The optional probe passed an
all-features wasm64 Cargo check; no extra IC/lifecycle run was performed.


The path-only import's [bounded qualification index](../../../hrrt/qualification/icwire-heavy8/README.md)
preserves all 270 measured input hashes and explicitly accounts for documentation,
workspace ordering and existing main host-tool dependency differences. It does
not claim a new build or measurement after those import/documentation changes.
