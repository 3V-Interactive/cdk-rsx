# Concise authoring qualification

3 November 2026. This follows the eight-app study and the
[layout review](layout-and-provider.md). Qualified implementation:
Newstack `f7f9c7376cdbde844f3cf7f477aacd23f5eac8de`, SDK
`548671901faa292a3125915573fdc99575fa031c`. These are fresh source/artifact
identities. Earlier study apps, measured generations and frozen archives remain
unchanged; this does not claim upgrades from their old SDK images.

## Changes

- Version files own persisted records, managed table/index/relationship rules and
  their complete target converters. Selector modules only select versions.
  The current canister fixture uses `fleet/memory/vN.rs`, opaque root assembly
  and a small app-local `root/storage.rs`. No application-wide schema directory.
- The existing declaration helpers remove repetitive row/projector impls. General
  owner/child wiring moved from Ashroot to SDK `module_memory!`, including its
  exact source/catalog proofs and private keys. SDK users need no Ashroot dependency.
- Public generic helpers use `D: DatabaseSpec, T: TableIn<D>`; writes can name
  `RowInput<'a,T>`. Duplicate runtime schema-chain traits and repeated private
  bounds were removed. Membership remains sealed and statically resolved.
- Migration failures preserve phase, source/target table positions and the original
  cause. Unique conflicts retain index position. One shared cold formatter is
  linked only when migration paths need it; no new successful-operation scans.
- `check-versioned-policy.py` proves the actual installed target catalog changes
  when its converter or an explicitly captured frozen helper changes. It also
  verifies migrated row/index behavior. Comments/test-only changes preserve that
  catalog. All variants keep the same source catalog and physical contract;
  equal-length edits with old timestamps exercise content freshness.

The [SDK convention](https://github.com/Neutrinomic/cdk-rsx/blob/548671901faa292a3125915573fdc99575fa031c/docs/convention.md)
and [Ashroot obligations](../../../../cdk-rsx/ver1/crates/cdk-rsx-ashroot/docs/convention.md) define the layout and remaining
source closure, purity, ownership and work-bound obligations. No new generator,
provider registry, runtime purity monitor, dynamic table dispatch or migration
continuation state machine was introduced. Physical provider configuration stays
explicit, frozen and actually selected by root admission.

## Checks

| Check | Result |
| --- | --- |
| Ashroot all-feature native suite | 80 passed |
| Hylix-only / Minima-only suites | 73 / 73 passed, 5,561 inputs unchanged |
| SDK Store native / compile-fail | 50 / 13 passed |
| Public positive/negative authoring clients | 22 passed |
| Versioned interpretation-capture mutations/controls | 5 passed |
| Canonical Wasm images | 12 passed |
| Actual IC integrity evolution cases | 5 passed |
| Matched sustained calls, three storage arms | 564 passed |
| Measured synchronous upgrades | 6 passed |

Full80/SDK/default-generic results were retained in agent tool transcripts;
`checks/agent-test-receipts.json` identifies their commands and that evidence
boundary. Feature isolation, focused migration tests, authoring/policy checks,
all canonical builds and IC runs have raw retained logs/receipts in the archive.

The complete paged oracle checks source and target rows/indexes, changed field and
relationship interpretations, reorder/add/drop, repeated KEEP, unique preflight,
SetNull and cascade cycles, bounded prefix batches, update traps and failed-upgrade
rollback. Actual IC scalar fixture rows are portable values; owning Hylix Blob
moves are additionally exercised by the clean DAO cohort below.

## Cost and size

Current native and handwritten controls use identical sources, compiler/profile,
Wire interface, populations and useful work. Each executes 188 calls and completes
326 row writes/removals. Full replicated instructions include page charges.

| Current matched measurement | Ashroot native | Manual native | Difference |
| --- | ---: | ---: | ---: |
| Total instructions | 126,097,786 | 120,941,925 | +4.263% |
| Bounded batch instructions | 7,044,389 | 7,035,042 | +0.133% |
| Prepared Wasm bytes | 624,764 | 575,872 | +8.490% |
| Executable Code bytes | 370,728 | 360,326 | +2.887% |
| Deterministic gzip bytes | 132,126 | 124,417 | +6.196% |
| Final Wasm capacity bytes | 16,842,752 | 16,842,752 | 0 |

The instruction difference includes 5,120,000 additional page charges. Scalar
insert remains the least favorable cohort at +10.894%; the full comparison keeps
it. Final accounted memory differs by 7,710 bytes, explained by compressed binary
and one custom-section byte; equal capacity does not establish equal live/peak
allocation. Host timings are local traced diagnostics, not a latency distribution.

Relative to the earlier evolution source generation, current native prepared Wasm
is 1,855 bytes larger while Code is 8 bytes smaller. Caller/module/policy paths
changed, so this is an observation across generations, not an isolated causal
estimate. Base images contain no migration diagnostic formatter; migration images
contain one 374-byte formatter body, not a copy per table. Formatting data/callers
are additional, so 374 is not a total feature-size estimate.

The large source has 200,000 rows across four tables. One synchronous upgrade
preserves 150,000, retires 50,000 and adds two empty tables. Its four DTS slices
charge 6,144,810,321 total instructions, including the observed warm compilation
debit. Prepayment minus refund reconciles exactly. This is the selected deployment
configuration and population, not a universal maximum-size upgrade guarantee.

Exact cost/size summaries link full per-operation, stage,
page, physical/logical accounting and coverage receipts.

## Concrete DAO layout

A fresh copy lives at `playground/ashroot-authoring-20261103/dao/`. It has
`governance/memory/{v1,v2}.rs`, root wiring and provider setup, without `schema/`
or floating rules files. Existing business semantics/tests are preserved; a
public-bound typed helper replaces its page macro. V2 explicitly reuses unchanged
V1 types/rules, and its policy forces their original compile-time bounds checks.

Independent review confirms 17 → 11 Rust files, 1,774 → 1,552 lines, maximum line
length 100 and unchanged original source hashes. Native V1/V2 pass 7/7 each.
Three fresh canonical images pass all eight actual IC lifecycle checks, including
populated KEEP, owning Blob conversion/retirement, post-upgrade voting/treasury,
exactly-once receipt behavior and update/failed-upgrade rollback. This cohort
retains its existing Minima/Hylix physical layout; removing a provider is not a
claimed optimization. Its single recorded install-code quota refusal was retried
after normal scheduler rounds with unchanged limits and data. The original study receipts remain historical evidence.

## Scope

No maximum-population DAO, external deployment, compliance, cross-SDK compatibility,
latency-distribution or SDK-engine/RRT performance claim follows from these checks.
Arbitrary Rust helper closure/purity still needs author review; the tested starter
makes that obligation visible and local rather than pretending to infer it.

Scoped current guides/research links and research navigation pass. The repository-wide
documentation check retains the same 16 pre-existing missing crypto benchmark
artifact links; its exact output is archived. No unrelated artifacts were fabricated.
