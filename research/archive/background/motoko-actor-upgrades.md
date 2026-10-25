# Motoko actor-body upgrades, EOP checks and mosup

Research date: 15 October 2026. This is a read-only source investigation, not a
new execution test. Compiler/RTS evidence is pinned to
`9f6ebeedc547e389a0529b4c91442e46b88fcbe0` in
`../../motoko_experiments/motoko_sha`; mosup is Takt's vendored 0.1.1.
The [IC execution investigation](ic-atomic-upgrade-execution.md) establishes the
platform boundary. The [Rust design consequence](root-as-actor-body.md) applies
these findings to our root memory module.

Motoko mechanisms below describe the pinned compiler, not our current Rust
runtime. The implemented Rust contract uses generated SDK hooks, explicit object
contracts, counted ownership and IC rollback; see
[convention](../docs/convention.md), [actor-root installation](actor-root-installation.md)
and [verification](../docs/ver1/docs/verification.md).

## The user's pattern is an actual mosup example

The [bundled actor](../../takt/.mops/mosup@0.1.1/mo/entry.mo), lines 13–17,
declares a stable V1 shell, initializes a new stable V2 shell by upgrading V1,
and binds the runtime facade to V2. This is precisely the pattern under discussion.
Its [V2 memory file](../../takt/.mops/mosup@0.1.1/mo/mo_dules/mymod/memory/v2.mo)
imports the previous version and supplies the conversion.

For ordinary EOP stable-field initialization:

| Deployment | What happens |
| --- | --- |
| Fresh installation of source containing V1 and V2 initializers | Both initializers execute in declaration order |
| Upgrade from source containing only V1 | V1 is restored; its constructor is skipped; the newly introduced V2 initializer runs using restored V1 |
| Another upgrade retaining both fields | Both fields are restored; neither stable initializer runs again |
| Transient initializer or standalone actor-body statement | Executes again; it does not receive the stable-field once-only behavior |

The compiler implements this explicitly. In
[desugar.ml](../../motoko_experiments/motoko_sha/src/lowering/desugar.ml),
lines 969–1004, a stable declaration selects either its restored value or its
source initializer. In
[compile.ml](../../motoko_experiments/motoko_sha/src/codegen/compile.ml),
lines 9480–9501, old fields are recovered and new fields receive an absent marker.
The committed [persistent-default fixture](../../motoko_experiments/motoko_sha/test/run-drun/persistent-default.drun)
and [expected output](../../motoko_experiments/motoko_sha/test/run-drun/ok/persistent-default.drun.ok)
exercise this using deliberately trapping initializers for already-existing
fields. These fixtures were inspected, not rerun.

## Source hooks and generated IC hooks are different

Applications need not write `system func preupgrade` or `postupgrade` to use
this pattern. The compiler nevertheless emits the IC Wasm exports
`canister_pre_upgrade` and `canister_post_upgrade`.

The ordinary EOP path is:

1. The IC invokes the old binary's generated `canister_pre_upgrade`. Generated
   code records the stable actor root and outgoing type description. A supplied
   source-level preupgrade hook participates before stable values are captured.
2. The IC retains Wasm main memory under `keep`, instantiates the new binary,
   and invokes its Wasm start function. This initializes runtime infrastructure
   and reconnects persistent GC state; it does not execute the actor body.
3. The IC invokes the new generated `canister_post_upgrade`. It enters the
   compiler's persistence initialization, checks/restores the prior stable root,
   and executes applicable actor initializers and explicit migration code.
4. A supplied source-level postupgrade hook runs after actor initialization.
   Successful return completes installation of the new application state.

Source anchors in [compile.ml](../../motoko_experiments/motoko_sha/src/codegen/compile.ml):
generated hooks at 5231–5264; actor initialization and source postupgrade at
5199–5207; stable-root save/load at 9503–9519; ordinary EOP initialization at
10890–10902; export registration at 14163–14168; init at 14247–14252; Wasm start
at 14293–14298. Stable-record construction is lowered in
[desugar.ml](../../motoko_experiments/motoko_sha/src/lowering/desugar.ml),
lines 920–945.

Thus the hidden call chain is approximately:

```text
IC install_code(upgrade, keep)
  old generated canister_pre_upgrade
  new Wasm start
  new generated canister_post_upgrade
    Motoko runtime checks the expected source type contract
    restores existing stable fields
    runs explicit migration / newly introduced stable initializers
    runs optional source postupgrade hook
  commit upgraded code and application state
```

There is no separate IC schema-aware compatibility method in this path. The IC
calls standard lifecycle exports; Motoko runtime code inside them checks Motoko
types. The replica's EOP custom-section/`keep` guard is a separate check of the
memory-retention mode, not a comparison of the application's Motoko type graph.

## What the stored signature describes

EOP stores a type description of the stable root and the types reachable through
it. It does not hash or inspect every application object, map entry or data value
to establish compatibility.

The compiler generates Candid type data and relative type offsets in
[compile.ml](../../motoko_experiments/motoko_sha/src/codegen/compile.ml),
lines 9450–9459. The old descriptions survive in persistent metadata; the new
binary supplies its compiled descriptions. The RTS
[update_stable_type](../../motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence.rs),
lines 236–253, invokes the compatibility relation and traps before using an
incompatible representation. The
[compatibility implementation](../../motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence/compatibility.rs),
lines 124–177, traverses type tables with a relation cache. That cache is sized
from old/new type counts, not heap-object counts
([bitrel.rs](../../motoko_experiments/motoko_sha/rts/motoko-rts/src/bitrel.rs),
lines 22–24). This is not necessarily constant work in schema complexity.

`.most` text signatures and the `motoko:stable-types` Wasm metadata used by tools
are distinct from these retained RTS descriptors. `dfx`/compiler compatibility
checks can provide build/deployment feedback; the in-canister check protects the
actual saved state. All the application's type definitions are still compiled
statically. No runtime plugin discovery is involved.

With an explicit migration, the checked contract is the migration's declared
input contract before the typed converter executes. The compiler assembles that
source type and the resulting target fields in
[desugar.ml](../../motoko_experiments/motoko_sha/src/lowering/desugar.ml),
lines 836–897. It does not require V1 bytes to already have the V2 representation.
Structural compatibility does not prove that application conversion preserves
balances, business meaning or other semantic invariants.

## What mosup clears, and what the collector eventually frees

[mosup](../../takt/.mops/mosup@0.1.1/src/lib.mo), lines 7–29, implements a shell
with one mutable optional payload. Upgrade reads the old payload, constructs
the target through the supplied function, then sets the source shell to `null`.
It performs no graph traversal, serialization, deep copy or recursive freeing.

The converter chooses which structures to reuse and which to rebuild. Existing
aliases to the old payload are not revoked. Takt's
[Storage.transition](../../takt/src/memory/lib.mo), lines 23–34, demonstrates
adoption directly: it retains the revisions store while replacing the engine.
Takt's transport/engine retirement checks are additional application machinery,
not behavior supplied by mosup.

Clearing a shell removes one reference. Exclusively old objects can later be
collected; objects shared with V2 or another live root remain. The runtime itself
uses the same distinction: `free_stable_actor` drops a metadata root to permit
later GC ([persistence.rs](../../motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence.rs),
lines 197–204).

Two less obvious limits matter for migration design:

- **Collection does not run in the middle of ordinary synchronous actor
  initialization.** The inspected initialization path contains no GC increment.
  Regular collector increments require an appropriate empty-stack boundary
  ([incremental.rs](../../motoko_experiments/motoko_sha/rts/motoko-rts/src/gc/incremental.rs),
  lines 240–243). IC DTS pause is not a Motoko GC safepoint. The migration must
  fit the existing occupied heap plus new target allocations, temporary work
  and metadata. Clearing V1 does not immediately reduce that peak.
- **Reusing a record under a narrower static type can retain hidden fields.**
  The collector visits physical object fields, not just the new visible type
  ([visitor/enhanced.rs](../../motoko_experiments/motoko_sha/rts/motoko-rts/src/visitor/enhanced.rs),
  lines 31–42). The
  [explicit field-removal fixture](../../motoko_experiments/motoko_sha/test/run-drun/upgrade-remove-add-fields/version1.mo)
  and [design discussion](../../motoko_experiments/motoko_sha/design/OrthogonalPersistence.md)
  illustrate this distinction.

Persistent GC phase and write barriers survive an EOP upgrade; a running mark
cycle can keep an overwritten reference alive until a later cycle. Reclamation
makes storage reusable and does not imply secure byte erasure or shrinking
`memory.size`.

The empty old shell also still has its declared type. Setting its payload to
`null` does not remove V1 from the stable signature. The inspected RTS rejects
implicit discarded stable fields and changed nested record field sets
([idl.rs](../../motoko_experiments/motoko_sha/rts/motoko-rts/src/idl.rs),
lines 851–913). Explicit root removal is separate: Takt's
[RetireV1](../../takt/examples/json/prototype/workflows/evolution/migrations/RetireV1.mo)
consumes the old shell, requires it to be empty, and omits it from the output.

## Separate migration mechanisms and version caveats

Ordinary EOP with new stable initializers, the explicit `(with migration = fn)`
feature, optional `--enhanced-migration <dir>`, and graph-copy stabilization are
different mechanisms. The inspected newer compiler supports the tracked
enhanced-migration chain, which forbids stable-field initializers and applies
missing migration steps using recorded identities. That optional mode is not
how mosup's two stable declarations work. Graph-copy stabilization supports
runtime layout transitions and may use explicit messages; it is not evidence
that ordinary EOP upgrades serialize or migrate the whole heap every time.

The pinned local compiler and current public docs are not entirely aligned:
local docs describe a newer EOP-only mode, while the public page still documents
legacy selection; some field-removal compatibility bullets also disagree with
the inspected RTS and committed regression fixtures. Claims here follow the
identified source revision, rather than assuming all released compilers behave
identically. Official references:
[data persistence](https://docs.internetcomputer.org/languages/motoko/fundamentals/actors/data-persistence/),
[EOP](https://docs.internetcomputer.org/languages/motoko/fundamentals/actors/orthogonal-persistence/enhanced/),
[enhanced multi-migration](https://docs.internetcomputer.org/languages/motoko/fundamentals/actors/enhanced-multi-migration/).

The optional Muck analysis could not run because its installed executable's
Nix loader/library closure was unavailable. Findings use direct source and
committed-test inspection; no Muck result or new test execution is claimed.
