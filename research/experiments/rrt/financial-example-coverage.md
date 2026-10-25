# Original financial four-canister example coverage

This is the original `examples/fourcans` market application, distinct from the
`examples/reactor/fourcans` throughput suite. Generator acceptance alone does not
port its actors, reducer ownership, APIs, or recovery tests. Source repositories
remain read-only. This file tracks implementation evidence separately from plans.

## Contracts and composition

- Each canister has one declarative root attaching Reactor, Rechain, the shared Takt runtime, private reducer modules, and typed workflow engines.
- Business validation reads only the action, immutable configuration and the owning reducer memory. Rechain CommitToken authorizes mutations after all validation passes.
- Public actor DTOs preserve the original Candid Nat/Int types, case-sensitive names and variant labels. Private Reactor DTOs use Wire and preserve those values through canonical arbitrary-magnitude numeric adapters. Store records use bounded 256-bit natural values where the source bounds them; no narrowing to nat64.
- Omitted subaccounts and 32 zero bytes normalize to one identity. Invalid lengths reject writes and produce zero on balance queries. Ordering follows raw principal bytes.
- Rechain Idempotency owns the sole temporary success index. The selected normalized operation uses Wire; identity includes caller and exact metadata, excludes changing receipt time, and expires 24 hours from creation.
- Duplicate success returns its original block before changed business eligibility is validated. Metadata-free mint is installation-only; ordinary value APIs require creation time. No Once endpoints or parallel receipt caches.
- Chain0 records business effects. Chain1 is unrecorded, self-authorized bounded maintenance. It prunes at most1000 transaction/permission records per owner callback; saved indexes restore idle cleanup after upgrades.
- Workflow JSON is copied unchanged. Each workflow owns frozen memory/v1 carrier and stage types; generated code only aliases/wires them.
- Wire routes use the authenticated Reactor peer as authority and preserve origin.caller as identity/evidence. Only controllers authorize our peer canisters.

## Implementation order

1. Token wire/contracts and private balances reducer, replay composition, selectors, root initialization, maintenance driver, public APIs.
2. Unchanged distribution and sweep JSON, typed memory and operation/rule bindings, generated runtime drivers.
3. Native source-derived tests followed by real PocketIC token install/replay/expiry/upgrade tests.
4. NFT in a separate lane: ownership/approval/reservation/pending-approval reducer, then unchanged gift and revocation graphs and coordinated child receiver.
5. Shared account/shop integration and original indexing/market flows. Keep coverage honest until actor tests pass.

## Source test ledger

The following original cases are staged under `tmp/market-tests-stage` but are
**not yet qualified on the native Rust canisters**.

### fungible_token

**distribution.test.mjs** (3 cases; source SHA256 `9593e69f873b3dbb577f2869d1681d6cf01af2044610f7821e720ae0f30346a5`)

- [ ] distribution retains a twenty-day deadline across upgrade, then pays each recipient once
- [ ] insufficient funds retries and blocks without repeating earlier payouts, then resumes the same operation
- [ ] distribution validates admission, inspection is private and completed results are bounded

**idempotency.test.mjs** (6 cases; source SHA256 `f936288e07c55a01b2c6532ad622ba5ac11f293e01ba46b8a4ee46d15c5bc0fe`)

- [ ] FT transaction retries return the original block after spending the balance and after upgrade
- [ ] FT approval and delegated-transfer replay happen before changed expected allowance and depleted allowance validation
- [ ] FT memo-only requests fail, selected metadata separates effects, and old IDs cannot execute after the 24-hour window
- [ ] FT admission expiry rejects new work while replay retains the original success
- [ ] FT normal value methods reject missing creation time before any effect
- [ ] FT idle transaction expiry removes physical records through maintenance without changing history or certificates, including after upgrade

**storage-bounds.test.mjs** (5 cases; source SHA256 `0251030db355c394a2051b1c2816eba5de3ad0d43668f0f90a826a37eb4cc1ab`)

- [ ] FT account capacity preserves funds, replays old success and admits transfers that free their source slot
- [ ] FT allowance capacity excludes zero approvals and replaces expiry entries before authenticated maintenance frees expired state
- [ ] FT 256-bit value bounds reject oversized initial supply, approvals and transfers before recording or committing
- [ ] FT expiry backlog is physically collected in bounded maintenance batches and resumes after upgrade
- [ ] FT idle allowance expiry survives upgrade and removes its physical entry and index without changing business history

**sweep.test.mjs** (3 cases; source SHA256 `5f24e948f7e29c9f3f44417c087d9a39f1bc32cfcc2148ad4ea6e889fd98b192`)

- [ ] sweeps retain a balance, resume original deadlines and record only actual transfers
- [ ] concurrent sweep executions cannot spend below their retained balance
- [ ] sweep admission is bounded, inspection is private and empty rounds create no blocks

Workflow sources:

- `fungible_token/workflows/distribution/distribution.takt.json`: SHA256 `76cbadff40eefc7d41004b2f0b243a8cbd1bbcf9a380118462e2ebf3f1524a75`.
- `fungible_token/workflows/sweep/sweep.takt.json`: SHA256 `8cc8e82f252324fec3ead3d67924dc19abf55c37b958b57bcee2b6e1f07e48da`.

Historical encoded-representation progress: `examples/market-token` passed five native reducer tests
covering replay ordering, normalized accounts, reopening, delegated transfers,
capacity, bounded cleanup and 256-bit values. The unchanged distribution/sweep
JSON files, pure rules, bound operations and shared runtime wiring pass four
additional native tests: preserved distribution deadlines across reopening,
paid-prefix funding retry, admission versus execution amount bounds, and atomic
sweeps with empty rounds. The current native-retained and Wire conversion passes
the nine market tests again, plus two private contract tests. Public actor DTOs
and both workflow JSON files remain unchanged; the private tests cover zero,
arbitrary-size signed/unsigned numbers and optional values. The focused
`466c6be3` continuation is source/native evidence, separate from the heavy
Fourcans artifact. Actual financial IC qualification remains open; see
[financial-native-integration.md](financial-native-integration.md).
The checkboxes above intentionally remain open until their actual source IC
scenarios are run. The shared source-compatible Inspector API is being integrated;
no replacement application-only history protocol is introduced.

### nft

**gift.test.mjs** (4 cases; source SHA256 `2a5830096183c0546b4500e4e9687d7b7969feca66c6582dd22e666bb22e8c6d`)

- [ ] scheduled gifts respect reservations, preserve deadlines through upgrade and never repeat an earlier gift
- [ ] a spender delivering a reserved NFT causes the gift to skip it and continue safely
- [ ] overlapping gift requests produce one transfer and observe the changed owner on the other
- [ ] gift admission rejects duplicate IDs and unauthorized ownership; results and history are private

**idempotency.test.mjs** (5 cases; source SHA256 `854505ae474c32a9cd20de0a926e3f39730964e81a034ba8b48a37ec998589f2`)

- [ ] NFT direct success replay precedes changed ownership checks, normalizes accounts and survives an upgrade
- [ ] NFT delegated success and approval replay never restore a cleared approval or retransfer ownership
- [ ] NFT success settles after explicit admission expiry and stale transaction IDs fail after 24 hours
- [ ] NFT rejects malformed identity accounts and memo without a bounded creation time
- [ ] NFT idle dedup expiry removes records after upgrade without changing ownership, business blocks or the certified tip

**reactor.test.mjs** (2 cases; source SHA256 `41f8a1afced25107737914a4e2bb4a19d584fc8979dff78e34fb60ce2b01868a`)

- [ ] Reactor reservations use approved peer authority and retain the original user in the block
- [ ] Reactor gift admission authenticates a business request and initializes workflow progress locally

**revocation.test.mjs** (5 cases; source SHA256 `f258df1d758973a9a9f3cde1935f63929bbf0a952f827fdbdb0793a8b1cad382`)

- [ ] revocation waits for an existing reservation across upgrade and prevents the spender from reserving again
- [ ] a newer approval supersedes saved revocation across upgrade without a business-state mutation
- [ ] expired approval cleanup preserves reservation rights and revocation waits without another block
- [ ] ownership changes and duplicate schedules do not revoke a later owner decision
- [ ] revocation admission and inspection remain owner-only

**storage-bounds.test.mjs** (7 cases; source SHA256 `9849aa6379d3519573234837a46818d2b18fa4ac3c116beecac046fbddc57b99`)

- [ ] NFT token capacity rejects the entire initial collection before minting and IDs are bounded to 256 bits
- [ ] NFT metadata is bounded by UTF-8 bytes and failed configuration never partially mints
- [ ] NFT permission maintenance preserves live delivery rights and never resurrects expired queued approvals
- [ ] NFT reservation IDs have a physical per-record bound independent of the actor adapter
- [ ] NFT idle approval expiry resumes after upgrade and leaves ownership and the certified business history unchanged
- [ ] NFT idle cleanup drains expired approval payloads and reservations while a live hold remains usable until its fixed deadline
- [ ] NFT far-future Nat64 approval deadlines schedule safely without overflowing the timer runtime

Workflow sources:

- `nft/workflows/gift/gift.takt.json`: SHA256 `2a20394a856b8589c4bd07a1f86fb3afa163ae85e8c7e212d11623d1ef8ca65e`.
- `nft/workflows/revocation/revocation.takt.json`: SHA256 `b2593e3dbebf3d6f37497f75102569009195ddb75cac21db589cfb834da1c127`.


NFT implementation status: the app, shared ledger, source bounds/wire fixtures
and independent actor/wire contracts are staged under `tmp/market-nft-stage`,
`tmp/market-nft-ledger-stage`, `tmp/market-nft-bounds-stage`,
`tmp/market-nft-wire-stage` and `tmp/nft-contracts-stage`. Publication was paused
for the native-retained conversion. Constructors and frozen workflow carriers
now use the native APIs, but remain uncompiled. The token index stores native
Cell handles under fixed 256-bit big-endian ordered keys. Each token owns its
immutable metadata separately, so permission/ownership changes preserve that
payload. The private reducer includes fixed reservation delivery rights,
pending approval replacement, per-token nearest-expiry indexing and bounded
maintenance. Gift/revocation remain unchanged JSON. Shared Rechain cleanup is
referenced instead of maintaining a separate app driver; that common export is
still a publication dependency.

Five native participant tests, three actual-engine workflow tests and one
256-bit native-key order/boundary test are authored, not executed. The 23 source IC cases (five files) are copied into the
shared market test harness; four of seven storage-bound cases require the
separate small-limit fixture, and Reactor gift admission uses the wire encoder
fixture. No case is marked passing based on source inspection or generated-code
acceptance. The SDK now has a native BoundedNat representation under independent
qualification; the financial carriers preserve their full source values. See
[remaining port checklist](remaining-port-checklist.md).

One source assertion fixes Gift's namespace to numeric 1. RSX intentionally uses
Store-issued automatic module identities, so the adapted check will verify a
consistent saved identity across KEEP instead. It will not introduce manually
assigned namespaces. Installation DTOs are transient until synchronous mint;
root memory owns only the resulting reducer state and library attachments.
