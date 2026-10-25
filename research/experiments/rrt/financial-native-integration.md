# Financial participant integration after the native retained port

The original token and NFT examples are participant applications, not merely
workflow-generator fixtures. Their original JSON and 40 source IC assertions
remain the acceptance inputs: token 17, NFT 23. The per-test inventory is in
[financial-example-coverage.md](financial-example-coverage.md). No financial IC
suite has passed yet; the earlier token native checks exercised the former
encoded representation and must be repeated against the native application.

## Boundaries retained from the source

Each reducer owns its complete `memory/v1.rs`, validation and CommitToken-gated
mutation. Read-only selectors bind once to that opaque memory; workflow operations
use selectors and normal Rechain dispatch. Ordinary participant methods keep
mandatory transaction metadata and the original 24-hour replay identity. Replay
is checked before business validation, and a duplicate returns its original block
without running a second reducer commit. Selected operation bytes normalize an
absent/all-zero subaccount identically. CandidX belongs only to canonical blocks;
the Reactor request retains its original ordinary Candid bytes.

The read-only Muck review of the source token reducer tree loaded 102 files and
reported complete loading, no diagnostics and no analysis gaps. Its focused
architecture check had 41 satisfied and 16 not-applicable findings, zero violations,
zero inconclusive results and zero suppressions across 26 rules. This checks the
selected declaration/import boundaries; it does not replace compiler, recovery or
participant-behavior tests. The original convention, guide and reducer source were
read before staging this port. No Motoko source was modified.

## Integration sequence

1. Qualify native `BoundedNat<N>`. A private numeric slot distinguishes its contract
   from arbitrary bytes, keeps up to 32 actual bytes inline and owns an immutable
   native payload only for larger values. It preserves 256-bit participant amounts
   and the workflow's larger 16,384-byte admission bound. Its bound is not a
   reservation, and there is no codec fallback in the native path.
2. Publish one reusable token-ledger application crate, shared by the ordinary
   token actor and the source's small-capacity bounds fixture. Delete the old
   in-actor reducer copy. Native balances use fixed normalized account keys and
   inline native numeric slots; allowance records use a derived native slot.
   Ordered expiry keys contain only fixed native fields, so lookup/comparison
   does not read separate allocations. A normalized account key keeps every
   principal and all 32 subaccount bytes; it does not narrow identities.
3. Publish the NFT ledger/application and its dedicated bounds fixture from the
   NFT lane. Its 32-byte big-endian token-ID key preserves numeric order and all
   256 bits. Existing token heads own immutable metadata separately, so changing
   permissions or ownership does not copy 4 KiB metadata. Record changes still
   happen only in the reducer commit callback.
4. Use the shared `cdk_rsx_rechain::cleanup::Cleanup` for token, NFT and Fourcans.
   It schedules Control work only on demand and applies 1–60-second backoff after
   a known maintenance rejection. `changed` only marks a lease, so it is safe
   inside the current root scope. Expiry selectors and pruning run from fresh
   driver scopes. Store errors propagate; they are not classified as ordinary
   participant rejections. Remove the old app-specific timer/driver copies.
5. Derive `Native` on every version-owned financial workflow carrier. Keep JSON,
   external DTOs and full Candid Nat/Int wire types unchanged. Generated engines
   own admissions, saved requests, retry limits and completion bookkeeping; no
   host receipt or child-launch cache is introduced.
6. Re-run reducer and workflow native tests, including replay after reopen,
   normalized account identity, exact max-amount arithmetic, bounded allowance
   pruning, state-capacity rejection before effects and commit-only initialization.
   Then build ordinary and bounds canisters through the canonical artifact tool
   and run all original IC assertions against the original IDL clients. Keep
   source hashes and each actual artifact receipt.

## Remaining gates

The native numeric and opaque-handle additions change current SDK/module source;
previous native Reactor and benchmark artifacts remain frozen evidence for their
recorded revisions. New financial actors need their own artifact qualification.
Numeric KEEP, incompatible-root rejection and trap rollback should be exercised
on actual Wasm alongside participant recovery; native reopen alone is not an IC
upgrade test. No performance claim follows from moving the application to native
collections: record complete public-endpoint instructions, queue drain and memory
for the source-matched financial workloads once behavior passes.

The remaining work is application publication/qualification, not permission to
weaken replay, notification durability or reducer privacy. Full source scheduler
statistics and inspector/profile APIs must report real measured state; missing
counters must remain explicit instead of fabricated zeros.

## Staged native build feedback

The financial native conversion is staged under `rrt/tmp/financial-native-workspace`
and has not changed the real workspace membership or the frozen benchmark input.
The combined ordinary-token/bounds/ledger native build reached concrete workflow
contract evaluation but failed the compiler's `long_running_const_eval` threshold
at the generic Takt memory contract (`memory/v1.rs`, `Memory<D,E>`). No application
type error remained at that attempt. This is an SDK build-experience gate, not a
passed financial suite, and no application-level lint suppression was added. The
exact log is `rrt/tmp/market-token-native-staged-final.log`.

The reusable native token ledger was then tested independently of the blocked
workflow actor: all five source-derived tests passed. They cover replay before
changed-balance validation and reopen, normalized account identity, delegated
approval replay, bounded allowance/account capacity and pruning, full 256-bit
supply arithmetic, and canonical block/action wire contracts. The log is
`rrt/tmp/market-token-native-ledger-tests.log`. The four workflow-rule tests and
17 original IC cases are still separate open gates.
