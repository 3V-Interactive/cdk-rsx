# Ashroot index delta — batch 9

B9-8 qualifies the complete actual `Change::changed` and `apply` executable
bodies from [index.rs](https://github.com/Neutrinomic/cdk-rsx-harness/blob/12e033d5fc4dc3d972c3b60a8773326428905b2b/ashroot/src/index.rs), under explicit lawful
key and `OrderedStorage` contracts. Insert, deletion, replacement and equal-key
updates have the exact set delta; equal keys invoke neither maintenance method.
No product implementation changed and no runtime fix is counted.

Qualified factory: `7a8041651b4f3e218e1a2aec687b0dbca5571a3a`; SDK:
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This note changes no consumed
proof, runner, SDK or tool input. The integration owner independently reconsumed
the frozen artifacts and approved their exact sources, staging, tools, complete
inventories, reports and controls. That historical reconsumption ran no fresh SMT.

## Checked contract and concrete caller

The [runner](../../tools/index_delta.py) extracts the complete actual `Change`
declaration, `changed` implementation and decorated `apply` item. Original
methods are isolated erasure targets; checked shadows strictly erase to them.
Only shadow names and the checked `changed` call are substituted. Their bodies
are checked rather than supplied as unchecked callees.

The [storage contract](../../proofs/index-delta/creusot/storage.rs) describes a
finite set of `(index key, primary key)` pairs. Insert adds exactly one pair;
remove deletes exactly one pair. Logical counters increment once per completed
method call and otherwise remain unchanged. The complete checked `apply` body
establishes those exact set and counter effects, preserving every unrelated
entry. This proves equal-key branch exclusion through zero call counts,
separately from the strict-erasure body controls.

The [owning clients](../../proofs/index-delta/creusot/client.rs) retain a neighbor
while inserting, repeating an equal key, replacing and deleting another row.
An arbitrary equal-key client also preserves contents and both counters.
The [concrete fixture](../../proofs/index-delta/creusot/fixture.rs) constructs an
ordinary owning `BTreeSet<(u64, u64)>`, supplies its neighbor and runs those
clients. Its erased `Ghost<Int>` counters are incremented in checked insert and
remove implementations. Both implementation contracts and both trait-refinement
obligations are proved. No runtime trace or product field was added.

## Explicit assumptions and limits

The projected key context requires resource-free pure lawful Eq/Ord, a matching
logical ordering and injective key/id models. Product encoding and Nyxus APIs
unused by these bodies are projected away; their implementations are not proved.
The generic maintenance result is conditional on the stated storage laws.

The exact pinned [stdlib declarations](../../proofs/index-delta/creusot/stdlib.rs)
give `BTreeSet::new`, insert and remove their set effects and expose an opaque
contents view. These are trusted library, ordering and allocation leaves, not
a proof of BTreeSet internals. Compiler, verifier, stdlib and native64 semantics
remain trust boundaries. The concrete owning client is a deductively checked
construction under those leaves; it is not a native execution or an SDK-backend
witness. All proof annotations and counters remain outside production code.

A uniform primary/index invariant additionally needs coherent old entries,
lawful row projections and the real table/backend bridge. Maintenance does not
repair an already inconsistent index. Btree internals, SDK backend/engine
ownership, arbitrary codecs/projections, uniqueness, batches and foreign-key
integrity remain outside this result. No Wasm/IC or performance result is inferred.

The shared [report checker](../../tools/creusot_report.py) admits literal
`refines` only for an exact runner-declared path whose expected main goal is
`refines`. Defaults, other paths/main names, missing/replaced imported goals and
unknown goal names still reject it. Original-derived helper exclusions remain
unchanged. This narrowly admits the two proved concrete refinements; it does
not exempt them from goal enumeration or report validation. The local source
guard also rejects trusted, ignore, assume, conjure and external-body additions
through fixture, client and annotation inputs.

## Final qualification

`python3 -B verification/tools/index_delta.py all` completed with outer exit 0.
Each non-erasure run independently inventories all **11 raw theories** before
SMT: nine checked report files and two explicitly unproved original Clone files
with four goals. Unchecked Clone/changed program helpers cannot enter the checked
clients. All imported and main goals in each checked report are validated.

The following ignored output IDs live under this worktree's `verification/tmp/`.
Counts have distinct scopes and are not coverage percentages.

| Actual check | Result | Output ID |
| --- | --- | --- |
| Positive, including concrete construction and both refinements | 9 reports / 35 goals / 35 closed; child exit 0 | `index-delta-20261106T145734Z-positive-0af864b1` |
| False unchanged set after insertion | Complete 9/35 context, 50 closed + one designated open leaf; child exit 1 | `index-delta-20261106T145747Z-semantic-cfc65f31` |
| False unchanged set after deletion | Complete 9/35 context, 50 closed + one designated open leaf; child exit 1 | `index-delta-20261106T145845Z-remove-semantic-203ca23f` |
| False unchanged set after replacement | Complete 9/35 context, 50 closed + one designated open leaf; child exit 1 | `index-delta-20261106T145948Z-replace-semantic-eeaffbf6` |
| False maintenance call for equal keys | Complete 9/35 context, 40 closed + one designated open leaf; child exit 1 | `index-delta-20261106T150051Z-zero-call-4a85b0c3` |
| Duplicated remove in checked `apply` | Exact `proof::apply_checked` strict-erasure rejection; child exit 1 | `index-delta-20261106T150141Z-erasure-23759cf1` |
| Reversed checked key comparison | Exact `proof::<impl Change<K>>::changed_checked` strict-erasure rejection; child exit 1 | `index-delta-20261106T150143Z-changed-erasure-85b00d86` |

The semantic controls add only a false postcondition;
the actual bodies and true premises remain unchanged. The body controls change
only their selected checked executable body. Failed frontend/staging pilots and
earlier cohorts retain their historical identities and are not this qualification.

All **60 focused tool tests pass**. They cover source restoration, exact laws,
erased counters, concrete refinements, helper denial, ignore additions, semantic
and body control staging, and the shared checker's default/path/import guards.
Normal prover caps and existing pinned tools were retained. No compiler, SMT or
native job was run for this Markdown-only closure.

Reproduce with preprovisioned tools and an isolated owner for the runner's cache:

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/index_delta.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_index_delta test_creusot_report
```

Jobs ended and the lane lease is free. Evidence remains ignored and retained for
integration; no push, cleanup, runtime change or performance claim accompanies
this note.
