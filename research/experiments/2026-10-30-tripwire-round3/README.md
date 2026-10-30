# Tripwire transport and generated-code experiments — 30 October 2026

Reduce complete Heavy16 instructions and charged cycles, with installed Wasm
near the accepted 3,648,656-byte image (working budget approximately 2%). Keep
the same workload, durable state, admission, authentication, ordering, retries,
scalar domains and scoped lifetimes. No compatibility readers or old formats.

The accepted control is factory `9c58a3e8`, SDK `5f59c5b6`, installed SHA-256
`89c6f4fe6a9b8a84e486aae7603e65edbf000fe72cac02009f3c57eb7c661b60`.
Later factory `c58f99e2` and SDK `ca57c291` add evidence/navigation and a reply-path
documentation clarification. Preserve these exact measured identities when
reusing the control. The previous [selected result](../../benchmarks/heavy16/bench-2026-10-30-tripwire-optimization.md)
owns its numbers and rejected packet-layout experiments.

Independent candidates:

- [Outgoing parts](streaming/): avoid a complete encoded-packet destination;
  coalesce small appends and borrow immutable owned spans.
- [Generated encoders](codegen/): remove provably redundant fixed-area work,
  without removing external bounds or changing the positional format.
- [Validated receive rows](receive/): keep one private validation boundary and
  avoid repeated fixed-header materialization during iteration.
- [Independent IC review](review/2026-10-30-control-costs-and-profile.md): captured
  charges, instruction/page attribution, source and complete-result audits.

Proper sparse factory worktrees and independent SDK checkouts isolate changes;
only compiler/package caches are linked. One owner leases the shared Cargo
target. All runs use frozen PocketIC `6a9a75ad…`, checksum freshness and fresh
artifact/result directories. Native checks select candidates; exact complete
Heavy16 and relevant lifecycle checks select the implementation. Keep failed
attempts, rejected designs and unmeasured scopes explicit.

The bounded [profile](profiling/) is diagnostic, with matched canonical prefixes
and profiling on/off. It does not replace complete workload qualification.
The first launch stopped before creating an instance because a fresh host tree
had no generated Wire runtime; the retry uses the original qualified source's
prepared host runtime. The first fresh-control build likewise stopped before
compilation because `--no-checkout` needed explicit `read-tree` population after
sparse setup. Neither failure changes a source or qualifies a measurement.

## Selection

Select validated receive rows plus borrowed execution/node publication, measured
together at factory `4851c084` / SDK `d0e53afc`, installed image `12f01f91…`.
The [complete report](../../benchmarks/heavy16/bench-2026-10-30-tripwire-round3.md)
owns the seven matched runs and exact identities. Direct generated fixed writes,
the initial packet-parts carrier and its compact boxed variant are rejected:
their complete instruction and cycle costs increased despite useful isolated
code or layout changes. None of those runtime changes enters the product.

[Final qualification](final-qualification/README.md) records five actual
Fourcans lifecycle checks on the selected Heavy image and fifteen callback
checks on a separately identified fixture. Both passed. These are current-class
KEEP tests: the derive addition introduces a different tooling fingerprint from
the older `ca57` control. Stored record fields are unchanged, but cross-tooling
compatibility was not qualified and no alias or digest waiver was installed.
The [review index](review/README.md) distinguishes those admission scopes.

[Versioned evidence](evidence/) keeps exact compressed manifests, run summaries
and the selected complete source/result archive. The
[capture index](evidence/local-capture-index.json.gz) maps full raw artifacts,
trace shards and the callback bundle to byte-verified copies in the gitignored
local playground. Frozen paths remain unchanged. Those complete local captures
are not shipped in Git; the bounded profiles retain their own run receipts.
