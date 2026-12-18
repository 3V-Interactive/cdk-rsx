# Compose laws for nested private owners

The [road register](../../../tests/canisters/nested-owner/README.md)
advances a serial, increments a counter and inserts one directory row in
one dispatch. Each change can look valid in isolation. If the first notice
increments the count twice, the count still increases and stays within
its allowed range. Comparing the count with the directory exposes the error.

[OwnerLaws](../../proofs/app-kit/OwnerLaws.tla) in the [TLA+ kit](app-kit.md)
applies app predicates across an ordered tree. It uses
[Rechain](../../proofs/app-kit/Rechain.tla) for both the local Store and
recorded decisions. See [Nested.tla](../../proofs/nested-owner/Nested.tla)
for the complete model.

## Try the example

Set `jar` to the absolute path of the [pinned TLC JAR](async-delivery.md#run-the-checks).
From a new directory, export the kit and copy the two editable modules.
The CLI supplies the shared library.

```sh
cdk-rsx model export --target portable kit
mkdir proof
cp kit/verification/proofs/nested-owner/*.tla proof/
printf 'INIT Init\nNEXT Next\nINVARIANT Safety\n' > proof/OwnerChecks.cfg
cdk-rsx model check --target portable --model proof/OwnerChecks.tla --tlc-jar "$jar" \
  --witness NeverCommitted --witness NeverStopped --out-dir result
```

Inspect `result/NeverStopped.log`. After the first notice, the model tries
another notice for the same road with a new serial and a missing zone.
The serial and counter accept. The directory reports the missing zone
before the duplicate road, even with no room in history. All owners and
the recorded prefix remain unchanged.

To try a broken design, append `JointLaw` to the invariants in
`proof/OwnerChecks.cfg` and run the check with a fresh output directory.
The counterexample starts by enabling compact display. At that state
the control tries a faulty child that counts the first notice twice.

## Declare the tree and its laws

Give each private slice a unique key in a record or finite function.
Concatenate each subtree in preparation order. Declare the required keys
in order independently of the tree under test. Here the Rust tuple is
`(serial, (totals, directory))`.

```tla
EXTENDS Sequences
R == INSTANCE Rechain
L == INSTANCE OwnerLaws
Children == <<"count", "directory">>
Owners == <<"last">> \o Children
Required == <<"last", "count", "directory">>
```

`L!Wiring(memory, Owners, Required)` rejects an empty tree, duplicate keys,
unknown keys and any difference from the required order. Both dispatch
checks include it. Flattening preserves the order of the first refusal.
Keep each child's control flow inside its reducer if its behavior depends
on more than tuple order.

| App predicate | What to check in this example |
| --- | --- |
| `Private(owner, data)` | Check one slice. Directory roads are unique, zones exist and serials increase. |
| `Joint(memory)` | Count equals the number of rows. The last serial matches the newest row. |
| `Change(owner, old, a, next)` | On commit the counter increases, the serial advances to the requested number and the directory appends exactly `a` with its earlier rows intact. |
| `Together(before, a, after)` | Check the resulting state and relate the new row to the old count and the action. |

Use `L!State(memory, Private, Joint)` at initialization and in every reachable
state. It checks every key in the image, including passive slices. Give
`Private` a case for each. Only `Joint` and `Together` need a view across
owners. Keep the reducer a pure function of the key, its old slice and the
common action. The app supplies the business meaning of a valid change.

## Check each dispatch

Apply the laws to the final observed result, including writes by any other
code in the turn. Use a record with exactly `kind`, `reason` and `state`
as returned by the corresponding Rechain operator. A local state is the
memory itself. A recorded state contains `memory` and `history`.

```tla
CheckLocal(m, a, trap, actual) ==
    L!Local(m, Owners, Required, a, Reduce, trap, actual, Change, Together)

CheckRecorded(chain, a, admitted, trap, actual) ==
    L!Recorded(chain, Owners, Required, a, Reduce, admitted, trap,
               actual, Change, Together)
```

The result must agree with the ordered decision. The first refusal
preserves the image and carries its reason. Once all owners accept, failed
recording admission returns `"busy"`. A trap rolls back the whole turn.
On commit, every participant must satisfy `Change` for the same action,
other slices must remain identical and `Together` must hold. Recording also
requires appending exactly one action. Check `R!Replays` separately for
chains retaining all original actions. Include unlogged settings outside
that replay image and check their preservation on each recorded step.

Put these checks in an invariant over all inputs at each reachable state.
Using them as guards on `Next` could hide a faulty action. Require reachable
successful and refused executions. If the model computes `actual` with the
same reducer used as the reference, agreement alone cannot expose a shared
mistake. Write independent business laws and check the replies as well.

## Run all controls

From the directory where you exported the kit, check the original models
and all controls together. Choose a fresh output directory.

```sh
python3 -B kit/verification/tools/owner_laws.py --jar "$jar" --output owner-laws
```

In a source checkout, run `python3 -B tools/test.py run --task tla:owner-laws`
from the repository root.

The [runner](../../tools/owner_laws.py) checks
[OwnerChecks.tla](../../proofs/nested-owner/OwnerChecks.tla). Its 74 states
and 20 inputs cover three serials, two roads, two valid zones, one missing
zone and two display settings. Each state also checks all four combinations
of admission and trap for every notice. These additional checks leave the
[native comparison](reducer-graph.md#check-nested-private-owners) at 1,480
edges. One witness requires a state with two committed notices and compact
display enabled. The other requires a populated state with a late refusal,
blocked admission and a trap on separate attempts.

Ten controls must each fail at their named invariant. They cover an invalid
private row, overcounting that passes every private check, a child switching
to another valid zone, a reordered tree, local and recorded writes to an
unrelated owner, incorrect refusal precedence and partial writes after
refusal, failed admission or trap. Safety also checks malformed declarations
directly. Inspect `summary.json` and the individual logs for the paths.

These are finite model checks. They assume the stated image, ordered
preparation and synchronous IC rollback. They cannot discover omitted
writers, prove reducer purity, identify physical aliases or establish that a
compiled application follows the model. Compare the native graph and rehearse
the [installed scenario](../../../tests/pocketic/nested-owner/rehearse.mjs)
separately.
