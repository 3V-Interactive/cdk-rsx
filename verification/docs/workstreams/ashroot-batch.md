# Ashroot insert admission and ordered commit

A reducer can ask Ashroot to check two proposed inserts together before
accepting an action. This check can reject a shared unique key even when
both rows would pass separately. A child in the same table can refer to
an earlier row in that batch. The order and inputs must remain stable.

## Claim and caller obligations

For nonempty requests the [Kani harness](../../proofs/ashroot-batch/cases.rs)
starts with a coherent three-ID table. Each existing row is valid, its optional unique
score has no competing owner, and its optional parent exists. The indexes
start as projections of the rows. The caller supplies exclusive access,
a healthy gate, successful storage operations and stable parent membership.
The proposed inserts can be invalid. A separate sequential rule tries each
insert against the preceding logical state and checks every prefix for
primary, validation, uniqueness and foreign-key violations.

For zero, one or two ordered inserts the harness checks the following.

- Preflight has no logical write and succeeds exactly when the independent
  rule accepts. This catches rejection of otherwise legal requests.
- After acceptance, each insert in the original order succeeds and restores
  the gate. The primary rows and both indexes agree with the exact logical
  prefix, including any untouched neighbor.
- The empty case accepts any `usize` limit and preserves its input even
  for rows outside the validation policy. Nonempty cases cover limits
  0, 1 and 2, all three primary IDs, symbolic optional `u8` scores and
  parent values, and symbolic validation outcomes. The table has either a
  self-reference or a separate three-ID parent set. The two configurations
  use different commit paths.

The [SDK authoring guide](../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md#check-inserts-before-admission)
requires the same rows, owner and order through commit. Preflight reserves
nothing. Do not retain a borrowed plan across an await. A later write
failure after approval must trap so the host can roll back that message.
This proof establishes no rollback property.

## Source correspondence

The [runner](../../tools/ashroot_batch.py) reuses the
[scalar integrity builder](../../tools/ashroot_integrity.py) for the concrete
schema, mode checks, scalar index logic, gate and `mutate_locked`. It selects
[check_inserts](../../../cdk-rsx/crates/cdk-rsx-ashroot/src/check_inserts.rs),
[insert](../../../cdk-rsx/crates/cdk-rsx-ashroot/src/database.rs)
and the [batch index methods](../../../cdk-rsx/crates/cdk-rsx-ashroot/src/index.rs)
for the Unique, Foreign, Cons and Nil implementations. Foreign uses the
default batch methods. With an external parent, the selected
[native edit_with](../../../cdk-rsx/crates/cdk-rsx-ashroot/src/backend/native.rs)
prepares while holding a write loan. Self-references require preparation
under a read loan before opening the write loan.

The [Ashroot build script](../../../cdk-rsx/crates/cdk-rsx-ashroot/build.rs)
places both methods in the same private module while preserving the original
memory declaration file for upgrades. The runner pins the script, module
wiring and both source files. It extracts the methods directly from those
files. Equivalence of the generated module is outside this proof.

The [finite effects](../../proofs/ashroot-batch/effects.rs) supply the
read and write scopes, primary slots, index entries and parent lookup.
The insert wrapper enters the locked method directly with a supplied gate.
An exclusive slot supplies the native entry contract. Two-key scratch
sets and a two-key scratch map replace the temporary standard-library
B-trees. The production vector of index deltas and its iterator remain.
The check does not establish properties of actual B-tree nodes, storage
engines, allocation, Store admission, arbitrary schemas, custom callbacks,
resource-owning rows, concurrent operations, Rechain history or installed Wasm.
The source reuse imports no independent scalar theorem.

## Checks and controls

Run from a clean checkout with the provisioned Kani toolchain in the
[isolated proof environment](kani-provenance.md).

```sh
python3 -B tools/test.py run --task proof:ashroot-batch
python3 -B verification/tools/ashroot_batch.py audit
python3 -B tests/verification/run.py test_ashroot_batch
```

The [inventory](../../tools/ashroot_batch.toml) binds five positive harnesses.
Separate fixed slice lengths keep vector allocation visible to the solver.
The unwind bounds are three for positives and four for controls, with
unwind assertions enabled. Positive witnesses cover empty, single
and double inserts, a live neighbor, an earlier parent, a same-ID parent,
duplicate keys, missing parents, invalid inputs and the item limit.
Each control requires a reachable witness and one exact failed assertion.

| Control | Expected discrepancy |
| --- | --- |
| `unique-negative` | Reversing the cross-row owner check admits duplicate scores. |
| `limit-negative` | An inclusive size guard rejects a legal request at the exact limit. |
| `index-negative` | Omitting Unique commit installs a primary row with a stale index. |
| `input-negative` | Changing the second score after admission triggers a unique refusal after the first insert. |
| `order-negative` | Inserting the child first encounters a missing parent. |

The last two controls use unchanged SDK methods and deliberately violate
caller obligations. Only the first command runs all solver cases. The
audit and unit tests exercise the verification machinery.
