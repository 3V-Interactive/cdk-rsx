# Nested road closures

This local test canister records each accepted closure as one Rechain action.
The [parent](src/notices/mod.rs) advances the serial. Its [Store child](src/notices/totals/mod.rs)
increments the count, and its [Ashroot child](src/notices/directory/mod.rs)
inserts a row with a unique road and a required zone. Each owner prepares
against its own memory. The parent builds a private Store reducer tree
`(serial, (totals, directory))`. The private `record` method wraps the tree with
`recorded::<RoadClosures, _>` and dispatches it to Rechain. Neither child
needs to know about history.

The directory's private Store key guards the
Ashroot child slot. Its plan keeps the original database and scope through
admission. Ashroot checks the zone before road uniqueness and checks the
insert again at commit. A group with multiple conflicts can report a
different first error than ordered scalar inserts. This example checks
one row per notice.

The Store child also holds a display preference. Changing it uses the same
owner's unlogged transition. KEEP must preserve the preference. Replaying the
public actions on a fresh canister must reproduce the rows, indexes, serial
and count while leaving the preference at its default.

The [PocketIC scenario](../../pocketic/nested-owner/rehearse.mjs) checks those
properties, listener trap rollback, application refusals, certified history
and the 64-record limit. Its populated KEEP uses the same image on both sides.

### Two decisions in one message

The controller's `publish_pair` thunk takes two road names. Before each
dispatch it reads the latest serial and count to choose a new number, zone
and reason. Each listener reports the block, serial and count it observed.
Only the recorded action contains the reason. Replay feeds the original
actions to `publish` individually, so it never reruns that selection.

| Installed outcome | New blocks and owner changes |
| --- | --- |
| Both notices accepted | Two, with the second based on the first |
| First road already registered | Zero |
| Both names equal and previously free | One, then Ashroot refuses the duplicate |
| Second listener traps | Zero |
| Generated reply is 16 bytes or 17 bytes under a 16-byte cap | Two at the cap, zero when the server encoder traps |
| One history slot left after KEEP | One, then Rechain refuses the append |

Two installations with opposite display settings run the same pre-upgrade
pairs. The scenario checks literal expected replies, listener order,
owners, indexes, action bytes and the certified tip after each step.
It reads the raw update reply at the cap and checks the trap before
client decoding when over it. These are selected synchronous executions.
The finite graph below covers individual notices and display changes.

### Model and controls

The [native harness](../../../verification/proofs/nested-owner/nested.rs)
installs a second owner without a history and dispatches the same private
tree locally. While history has room, the [model](../../../verification/proofs/nested-owner/Nested.tla)
and native checks compare decisions and owner state across both paths.
The native test also checks that a final directory refusal leaves both
trees and the log unchanged, then accepts a corrected notice with the
same number. The [runner](../../../verification/tools/nested_owner.py)
checks that a dependency on the unlogged preference breaks replay and
that Rust rejects both a parent import of the directory key and an
endpoint calling the private reducer directly.

The [installed graph scenario](../../pocketic/nested-owner/graph.mjs)
checks eight operations on a fresh canister. It reads back both indexes,
rows, counters, the local setting and decoded original actions. The
[runner](../../../verification/tools/installed_graph.py) rebuilds one
faulty variant. Its setting endpoint inverts the requested value. The
native graph must still match and the installed graph must reject the
first step. A separate fresh run exercises the pair before changing the
setting. In this variant, the default display preference changes only the
second recorded reason. The payload comparison must fail at block 2
after the owner and listener checks pass.

Run both tasks from the repository root with the [prepared harness](../../../docs/testing.md).

```sh
python3 tools/test.py run --task downstream:nested-owner --task tla:nested-owner --cargo-home tmp/dependencies
```
