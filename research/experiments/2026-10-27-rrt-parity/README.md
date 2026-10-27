# RRT capability and recovery work

This follows the [source audit](../2026-10-27-rrt-port-audit/README.md).
The current libraries add useful missing capabilities while keeping ordinary
execution lean. The SDK remains unchanged at `33f54b62`. Neighboring Motoko,
Showtime and IC sources were read-only. Public/application protocols remain
bounded Wire, with no compatibility readers or runtime schema registry.

| Area | Selected work | Qualification / limits |
|---|---|---|
| Rechain history | Source-bound Reader, archive Store/Coordinator, exact transfer retries, ACK-only bounded prefix release, cold configuration changes | Both engines' native suites; optional host-provisioned owners, not an automatic archive fleet |
| Reactor | Nondecreasing reader advancement, cold schedule restoration, explicit future-reader-only teardown profile | Native tests in both ports; actual RRT KEEP, exact-byte replay, restore-trap rollback and downgrade rejection |
| Takt execution | Generated local/dispatch replay deadlines; consistent custom payload bounds across admission, callbacks and resolution | Both complete native suites, generated behavior and compiler fixtures |
| Authoring | Compiler-enforced memory carriers, typed source/target node references, generator-owned fixtures | Both generators and their compiler tests; seven benchmark graph JSON files unchanged |
| Cold evolution | Typed owner-local Ready/wait/join/result conversion with preserved identities and deadlines | Nyxus native changed-carrier/join tests and actual two-image IC timed-wait/result conversion |
| Inspection | Exact version/signature graph matching; retained Entered events provide real visit identities | Both native suites; unavailable historic detail remains absent; tracing-off execution recording unchanged |

The [guide](../../../docs/rrt.md) owns current API and authoring instructions.
Detailed lane notes cover [Rechain](rechain/README.md),
[Reactor and Showtime/IC research](reactor/README.md),
[Takt/generator](takt/README.md) and [evolution](evolution/README.md).
Source implementation, native tests and actual IC qualification are distinct.

## Selection and performance

The [full Heavy16 record](../../benchmarks/heavy16/bench-2026-10-27-parity.md)
contains exact instructions, latency, capacity and six frozen artifacts. Both
selected engines use fewer instructions than their fresh controls. RRT retains
its latency; RRts trades one completion round for lower instructions and better
root p95. No benchmark work, batching, budgets or transport semantics were reduced.

Rechain carries its already-computed block hash through dispatch instead of
reading history again. Prefix retirement uses the sequence engine directly;
Hylix Vec already wraps that Queue, so this is not a new append algorithm.
Reader/archive owners attach only when used. Source-known generator contracts
compile into typed witnesses; migration and schedule reconstruction stay cold.

The [optional-state experiment](takt/compact.md) is selected only for RRts.
Its Nyxus variant was slightly more expensive than inline state, so that runtime
change and its now-inapplicable inline-layout test were removed. The code trial
is preserved at `3fd63dfb`, rather than kept as a second runtime implementation.
The slower initial RRts inline variant is also excluded from selection.

## Remaining scope

- Archive provisioning, funding, upgrades and automatic age/byte retention policy
  remain host work. Archive/Reader native tests do not qualify a complete IC
  archive fleet; Heavy16 does not exercise archival transfer.
- Migration refuses saved tasks, physical handlers, uncertainty and unresolved
  response/event addresses. Keep their source runner and exact request identity;
  do not manufacture replacement effects. Hylix has typed graph references but
  no definition-evolution installer.
- Full revision archives, historical graph snapshots and unsaved historic
  payload/step/instruction details remain unimplemented.
- Reader-generation recovery has actual IC coverage in RRT; Hylix's corresponding
  profile currently has native coverage. The cold IC migration fixture covers
  timed waits/results, while join conversion is native-qualified.

The cold fixture pins each graph and its actual frozen configuration through its
own root memory version. V2 declares exact V1; V1 excludes future graph/converter
code. An earlier predeclared-pair fixture passed but did not establish that
normal authoring pattern; the revised pair does. Undeclared-downgrade rejection
tests rollback before conversion; the separate Reactor probe tests rollback
after reader restoration writes. It does not explicitly test a new delivery
through the old controller between rollback and the next KEEP.

Showtime's physical disposition/usable-ACK distinction was already present and
is retained; no duplicate generic ACK machinery was added. The finite TLA models
remain source-protocol models, not a proof that Rust refines them. Accidental
chain-ID alias hardening was intentionally outside this task.

The [evidence index](../../benchmarks/heavy16/evidence/2026-10-27-parity/index.json)
preserves native logs, lifecycle results, earlier assertions/launch failures and
independent raw-trace reviews. Build/source guards remained enabled throughout.
