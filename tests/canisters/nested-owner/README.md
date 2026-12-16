# Nested road closures

This local test canister records each accepted closure as one Rechain action.
The [parent](src/notices/mod.rs) advances the serial. Its [Store child](src/notices/totals/mod.rs)
increments the count, and its [Ashroot child](src/notices/directory/mod.rs)
inserts a row with a unique road and a required zone. Each owner prepares
against its own memory. Ashroot checks the zone before road uniqueness and
checks the insert again at commit.

The Store child also holds a display preference. Changing it uses the same
owner's unlogged transition. KEEP must preserve the preference. Replaying the
public actions on a fresh canister must reproduce the rows, indexes, serial
and count while leaving the preference at its default.

The [PocketIC scenario](../../pocketic/nested-owner/rehearse.mjs) checks those
properties, listener trap rollback, application refusals, certified history
and the 64-record limit. Its populated KEEP uses the same image on both sides.
The [native harness](../../../verification/proofs/nested-owner/nested.rs)
exercises the same reducer tree in a bounded exploration.

Run both tasks from the repository root with the [prepared harness](../../../docs/testing.md).

```sh
python3 tools/test.py run --task downstream:nested-owner --task tla:nested-owner --cargo-home tmp/dependencies
```
