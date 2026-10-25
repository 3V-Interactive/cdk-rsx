# Startup descriptor cleanup: actual IC lifecycle

The unchanged 17-case descriptor-cache lifecycle protocol passes on exact SDK
`c12487e6a57b7601ce7c2e7637b3aaab1459fbb1`. Actual IC execution takes **5.911
seconds**. Three full canonical builds take **71.705 seconds** in total, with
319 unchanged source inputs and zero Cargo cache-lock messages. Each binary has
a fresh native-derived interface; all three DID files have the same hash.

This retargets the [existing fixture](../descriptor-cache-ic/README.md), frozen at
`1895bd59` for this run. Its canister contracts, operations and assertions are
byte-identical to the previously qualified protocol. Only the runtime identity
and receipt scope labels change. The source snapshot in the archive contains
all compiled local inputs; 306 SDK/tool/configuration inputs match `c12487e6`
exactly. No production code or test-only runtime hook is introduced here.

The actual Wasm uses the root macro's generated `canister_init` and
`canister_post_upgrade`. Initialization reaches `initialize_actor`; KEEP reaches
`ActorMemory::install` and `open_actor`. Thus the two new startup cleanup calls
are exercised. They occur after successful root creation/open checks and the
normal ownership/reclamation drain. Conversion also ends in `open_actor`.
Cleanup drops only decoded descriptor scratch; it changes no persisted bytes,
ownership finalization or reclamation budget. Normal updates retain their cache
through the existing `HostedStore` lifetime and finalized Write boundary.

The seven warm-cache cases verify returning updates with colliding full keys,
current-root/revision replacement, late-trap rollback followed first by another
Write without reopening Store, two changed-binary KEEP upgrades and subsequent
writes, incompatible-contract rejection preserving the old binary and state,
and exact-slot serial reuse with stale-handle rejection. The retired descriptor
drains in two budget-one units. The ten existing owning-value cases retain full
4-KiB payload/alias and 64-KiB fallback checks, same-write moves, scalar changes,
late rollback, KEEP and rejection, stale copies, and three 32-payload cleanup
batches of exactly 160 budget-one units each.

The [receipt](receipt.json) indexes all 39 members of `evidence.tar.gz`: three
ordinary Wasms and their 18 canonical output hashes, DIDs, build logs, source
snapshot/post-IC guard, the unchanged runner and helper/package pins, raw results
and startup-path review. The exclusive warm target was released before the IC
run and remains available. Existing controls and broad native tests were reused.

This is lifecycle qualification. The fixture has no cache-hit counter; actual
reuse follows the audited SDK path. The startup helper releases admissions at
successful actor installation, before bindings and application restoration; it
does not promise that arbitrary later startup logic never allocates metadata.
No throughput conclusion follows from this run. The SDK screen's remaining
small deterministic instruction increases stay in the separate performance
report; this packet does not subtract or dismiss them.
