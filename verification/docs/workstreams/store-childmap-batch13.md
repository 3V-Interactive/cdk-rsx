# ChildMap prefix removal — batch 13

Work starts from factory `a2f73e0b`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This lane checks a new conditional
metadata contract and separate finite public SDK executions. It does not close
actual BTreeMap/RefCell/Context representation or physical owning-module proof
composition. SDK implementation and runtime-fix counter **2** are unchanged.

## Source and proved relation

The runner selects the actual complete `ChildMap::take_first` and `clear` bodies
from SDK `children.rs`. Their original control flow, borrow/error-conversion
chain, pop-before-detach ordering, break and count increment remain unchanged.
It explicitly specializes signatures/key/Identity to scalar u64, removes the
single `detach::<M>` type argument, and projects the immutable interior-mutable
receivers onto exclusive mutable carriers. Reversing the declared type-argument
normalization must recover each exact original body. The raw normalized bodies
are erasure targets only; checked methods have strict compiler erasure equality.
The scoped result applies to that projection, not the original representation.

The projection supplies executable, separately checked Vec adapters for ordered
pop, exclusive borrow success, owner-copy success and scalar directory/pending
detachment. These adapters define the assumed lower interpretation. They do not
prove actual BTreeMap ordering, RefCell permission, owner validation, native
identity generation or Context::detach's full guards. The qualified finite B11
ChildSlot/detach components are earlier evidence, not an imported arbitrary
state refinement theorem. One private standard-library TCB leaf restricts
Result::map_err to the already-proved successful borrow carrier and Error type;
the stateless error-conversion closure is therefore not invoked.

For an arbitrary finite valid ordered map and any usize limit, checked clear:

- Removes exactly `min(limit, original_len)` entries, preserving the exact
  remaining ordered suffix and owner scalar.
- Zeros exactly removed children in the directory; every other entry is framed.
- Appends their identities in order to pending, preserving its existing prefix.
- Preserves range, unique child identity, ordering and attached/pending agreement
  for the remaining entries. A separate checked corollary proves every newly
  enrolled identity occurs once, allowing unrelated old pending duplicates.
- Has a decreasing limit-minus-count loop variant and no unchecked overflow.

Checked take_first returns the exact first key/identity or None for empty input,
with the same single-entry partition/frame. The two-row constructive client
executes partial clear then take, preserving a separately populated directory
entry. No finite map-length bound, false no-effects-on-Err claim, physical memory
capability, owning key or module destruction theorem is supplied by these scalar
results. The projection excludes borrow/owner refusal and physical failure;
those complete runtime paths remain open. Partial correctness of successful
allocation does not prove memory/instruction budgets or OOM freedom.

## Independent controls and finite public execution

A reachable nonempty clear caller makes one false zero-count assertion. Only
that designated caller root may have one open leaf; every actual clear/adaptor
goal and the rest of the complete declaration inventory must be admitted. The
strict-erasure control changes only checked `count += 1` to `+= 2`. A separate
resealed source control changes both raw and checked increments; canonical
reconstruction must reject it even though its local receipt matches.
Original-artifact audit independently checks complete declaration, source/tool/
stage, commands/environments, actual exits, all goals/reports and summary.

The native witness uses complete public Store/Actor/Scope APIs, actual Nyxus
allocator, noncloneable keys with owning Nyxus Boxes, two real ChildMaps and a
ChildSlot sibling. Three fresh processes cover payloads 0, 1 and 255. Each
checks zero/partial/full clear, take_first plus reattachment preserving child
identity, exact key Drop, stale retired-child bindings and surviving sibling
bytes. Symbolic native test module tags are not ABI certificates. This is finite
native execution, separate from the conditional metadata proof; it proves
neither general owning histories, retained Wasm startup nor IC rollback.

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/store_childmap.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_store_childmap
python3 verification/tools/store_childmap.py audit --output /original/output --seal-sha256 ORIGINAL_SEAL
```

## Diagnosed boundaries

Initial actual populated BTreeMap/Context callers at `8d3c8dbf0` (two keys,
original global unwind36), `406c90a0f` (default4 with explicit observer7 bounds)
and `961067d62` (one-key grouped forest) each reached the normal90-second Kani
cap. Standard generic node search/balancing continued expanding despite these
small concrete prestates. No assertion, unwind check or timeout was relaxed;
no partial output was admitted. Superseded callers are in Git history rather
than retained as dead proof code. Actual owning composition remains open.

The first projection at `ed6b0bc1b` stopped at two fixture typing mistakes;
`357b8c27a` then rejected the absent Result.map_err contract. The initial private
specialization at `061bab5f4` was rejected because extern-spec generic identity
must match std. At `c8d495bed`, adapters/witness proved but high-level goals
exposed overly strong Vec object/sequence identity demands. Later contracts use
exact extensional sequence frames, with explicit checked transition cuts.
Producer `d76cbc2b0` proved seven files/59 goals; `d7f6bb4f2` added the checked
pending-uniqueness corollary, eight files/60 goals. These are development runs,
not fresh qualifications of later runner/admission changes.

## Reviewed original cohort

Qualified producer `395a1be4468498492729ed39e4764e32571f00fb`, SDK unchanged
at the pin above. Root independently reconsumed all five original artifacts at
that clean producer: complete declarations, source/stage/tool identities,
commands/environments, process exits, fresh translated-goal inventories, proof
trees and native artifacts. This audit did not rerun the proofs or native cases.

| Original suite | Outcome | Checkpoint SHA-256 |
| --- | --- | --- |
| `positive-d0d3d0b5` | Eight files, 60 goals, 60 discharged leaves | `8ed63954e470d09feb1d9a106b4cc6f175801c36a96d48f8f4ab7f93abc08e31` |
| `negative-c7ac3ad4` | All real goals close; exactly the false concrete caller remains open | `fd4729111de9d7ad7b12c03873c4c1b4501e4ce953b450926f375289f3ea6f79` |
| `erasure-0750ce11` | Designated `ChildMap::clear` erasure rejection | `8f1637ce83cbfde9467b8d3a67716822d827c7a3831decd46875138e271aefcf` |
| `source-bf12842a` | Resealed noncanonical raw/checked increment rejected | `093a8deb13c434b12105b22b708fac1d6cd069430ac1ae4db6f0f76646ed1b9d` |
| `native-c97f7679` | Metadata/build and three fresh public SDK cases exit 0 | `4b4eb2c927f4b17eb67b3f432abef9a1f5f61333474e50d2a61acc2e311c1b00` |

Original directories have prefix `verification/tmp/store-childmap-` under
`playground/verification-20261107-13/a-children/`. Original map
`verification/tmp/store-childmap-final-map.json` has SHA-256
`164d12ea0cbc1a6cb750a90df46dd813416ab617c267d5bfa872a023c4a82b8e`.
Eight focused admission tests passed. An earlier semantic control split into
several rejected leaves; the final concrete caller isolates one failure. A
helper-name collision in the audit path was repaired before this completely
requalified producer. Neither was a runtime finding.

Generated reports, translations, binaries, receipts and caches remain ignored;
only authored proof/fixture/runner source, Cargo.lock and concise notes are kept.
The actual representation, physical ownership, populated conversion/recursive
retirement and provider-completion frontiers remain open as described above.
