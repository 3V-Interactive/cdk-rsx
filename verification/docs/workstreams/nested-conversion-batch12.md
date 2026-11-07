# ChildMap and conversion handoffs — batch 12

Work starts at factory `42653b2b4e98e3f829b4f657b4fdf6cf7b487635`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The SDK is unchanged; runtime-fix
counter **2** is unchanged. These source components advance distinct ChildMap
and pending-owner paths. They do not close complete populated conversion or
recursive frame completion. Original artifacts remain ignored for independent
integration review before notes-only closure.

## Separate declared contracts

| Caller | Exact checked source and supplied boundary |
| --- | --- |
| `index` | ChildMap.adopt_from's complete tail after owner/source validation: actual RefCell borrowing, target-empty refusal and native BTreeMap swap. One real owning key Box moves with its original tree key address and payload address. The same-owner/distinct-source validation prefix is supplied; the child Identity is opaque and grants no child-memory permission. |
| `phase` | Context.convert's exact suffix from old-children Drop through target state publication, Pending.destroy replacement, guard completion and returned binding. A real typed initialized target, original owning payload Box, empty nonunit old/new ChildMaps and one source pending entry are supplied after data construction. |
| `retire` | A separate one-owner pending-step consumer starts with an independently supplied initialized NewParent cell, original Box payload and empty nonunit ChildMap. It checks the popped callback against the selected typed release, invokes the complete actual release body directly, and observes target-specific and payload destruction, stale binding and a preserved native neighbor. |

The phase and retirement callers are different concrete prestates, not a checked
shared trace or arbitrary allocation-renaming theorem. The index contract keeps
one populated target index; phase/retire use empty maps. These results cannot be
combined into a populated child-retirement theorem without another handoff.

All cells and payloads in the phase/retire fixtures are actual initialized typed
Global-backed allocations. Original typed pointers supply their observation
permissions independently of directory integers. Old/new parent Data have
different layouts. The target payload has its own owning Box and an independent
value; NewData has a distinct destructor. The index caller similarly derives
its key payload pointer from the actual owning Box, then checks that pointer
while the target still owns the allocation. No cloneable ownership token or
logical counter creates memory permission.

The retained-directory receiver, Context/Active, PhysicalCell, release, full
ChildMap bodies and complete original converter remain selected actual source.
The directory is a separately owning native Box; Store holds its nonowning
retained pointer. Global substitutes Nyxus allocation. Native TLS, std
Box/BTreeMap/RefCell/Ord and compiler/verifier semantics remain lower leaves.
Native Core and its destructor BTreeMap are absent in this retained receiver;
retained retirement uses typed Pending.destroy. The component is native64,
without a Nyxus allocator, ABI, Wasm/IC or installed-catalog refinement.

The Context and retained target index stay in ManuallyDrop only through their
boundary assertions. Their fixture stack later ends and backing allocations
can leak. The proof grants neither a still-addressable Context after helper
return nor complete frame completion or leak freedom. Directory/Store remain
retained in the component callers. No loan, guard or view crosses await.

## Dispatch specialization and controls

The original pending loop remains staged. Its one-step decomposition replaces
only loop/break with a boolean step result. The guarded static-call projection
then replaces the original callback statement with a source-authored helper:
first assert fn_addr_eq against release<M>, then execute that exact actual typed
release body and original fatal error mapping. No successful result, allocator
or replacement user destructor is supplied. The initialized physical target
and unique Box ownership are separate premises; the function check grants no
memory ownership. This is a conditional projection, without a general theorem
that function-address equality refines arbitrary Rust indirect calls. Original
indirect-call refinement and the combined trace remain open.

Three semantic negatives have exact designated failures: the moved key is
falsely said to retire with the old empty source, the target-specific destructor
is falsely said to be omitted, and a deliberately incorrect/precommit source
callback must fail the actual dispatch-equality guard. The last fixture proves
guard refusal only, not a reachable complete conversion history or retirement.
Mandatory covers precede deliberate false assertions.

Three separately resealed controls reject the exact source drift: omit the
owning swap, install the old pending destructor, or remove the dispatch guard.
The CLI name `erasure` means canonical source/specialization admission for that
guard removal. It is not compiler-erasure verification. Every assertion and
cover has an independent authored source selector; unreachability, missing
obligations, extra failures, target/scope/argv/cwd/budget drift and complete
execution-environment drift reject admission.

Ordinary harnesses keep the90-second cap and all default safety/unwinding
checks. Index uses global4; phase global4 with checked memcmp bound5 for its
four-byte observations; retirement and its negatives global2 with checked
memcmp bound36 for the32-byte installed contract. Their actual empty-map,
one-pending-owner populations are unchanged. Longer admitted paths must fail
the retained unwinding assertions.

Proof/compiler children receive local fixed dictionaries: fixed base PATH,
C locale, UTC, install0, exact pinned tool/private Rustup/Cargo paths and fresh
output temp/target paths. Native children use a separately fixed dictionary and
omit unused RUSTUP_TOOLCHAIN. No ambient allowlist is inherited. The exact full
dictionary actually passed is recorded and independently reconstructed, along
with target, budgets, canonical stage, command, cwd and actual process exits.
The supplied SDK native helper remains a compiler/import readiness gate; its
ambient returned environment is not executed by these children.

## Native comparison and open paths

The separate pinned production-compiler comparison runs the complete original
Context.convert over a real populated ChildMap, moving the original data Box
and adopting the exact index, then checks old binding refusal, target data,
key address and child ownership metadata. Other cases run the exact index tail
and original dynamic pending target dispatch. The native fixture's non-kani
branch calls the original pending statement rather than the checked projection.
Its12 process cases use values0/1/255 and keys0/1/255 as declared by the runner.
The comparison stops at its stated retained ownership boundaries; it is finite
native evidence, without a formal full converter/frame theorem.

The original combined owner/constructor/adoption callers reached normal90-second
caps at `7c54665f`, `ce991048` and `5a96d75e`. The first preparation at
`2dfc1511` lacked the pinned compiler's btreemap_alloc feature and never reached
proof search. A post-owner index preparation at `6bc979bf` passed, but its
inherited metadata scope was overbroad; it is not a qualified export. The final
suite-specific scope is freshly qualified instead. The actual in-conversion
old binding refuses with Borrowed while its slot is CONVERTING; Stale belongs
to the post-commit epoch or retired identity.

The intact dynamic phase-to-retirement join (`80eee840`) and guarded join
(`4acff41a`) also capped. The guarded pilot is preserved in Git history; only
the useful original dynamic join and whole-adoption research callers remain
selectable, excluded from `all` and always EXPERIMENTAL_UNQUALIFIED. Initial
memcmp4 failures retained their original identities before byte-specific
checked bounds. No check was disabled and no cap was raised.

Complete owner-prefix/physical binding refinement, ChildMap attach/take/
take_first/clear and populated Drop, converted/adopted/omitted nonunit child
partition, populated recursive retirement, constructor history, original
indirect-call composition, natural Context/provider completion and IC rollback
remain open. Existing [ChildSlot](store-children-batch11.md) and
[pending-step](store-retirement-batch11.md) results retain their assumptions.
No journals, migration continuations, runtime overhead or SDK changes were
introduced.

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/nested_conversion.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_nested_conversion
python3 verification/tools/nested_conversion.py audit --output /original/run --seal-sha256 ORIGINAL_SEAL
```

The final original map and completion seals are supplied to integration before
independent audit. Source identities, reports, actual exits and seals remain
authoritative after merge; a relocated receipt is never a fresh build.

## Independently reviewed cohort

Root independently reconsumed all ten accepted original artifacts at factory
`6682ab9fc1b4c650c75432a4cfc399548599889e`, unchanged SDK, and rechecked source,
checkout and input hashes after every admission before this notes-only closure.
The original all driver exits0. Three separate positive contracts pass18
source-authored assertions and three covers: index7/1, phase5/1, retirement6/1.
Each of the three negatives exits1 only at its designated claim; the other13
assertions and three covers pass. Three canonical source/specialization controls
reject their exact mutations. All12 native process cases and14 admission tests
pass. No proof of compiler erasure or general indirect-call refinement is added.

Original `verification/tmp/nested-conversion-final-map.json`, SHA256
`f81e3d79d47be9cf4814252ed190a8759e5a2b4ac51e5496892c7d2534c078e3`,
binds every exact path, completion seal, scope, source/import/tool identity,
full fixed environment, target/budget/stage/argv/cwd, independent inventory and
actual child exit. Its historical entries preserve the unqualified preparations
and capped joins without promoting them to this cohort. The guarded combined
pilot remains only in Git history; selectable research is limited to original
whole adoption and original dynamic phase/retirement composition.

The reviewed scope is exactly the separate index-tail, commit-phase and typed
retirement contracts above. Phase/retirement ChildMaps are **empty**; the index
child Identity supplies no physical permission. Owner/directory/construction
prefixes, a shared phase-to-retirement trace, original indirect-call refinement,
natural Context/provider/full-frame completion and populated recursion remain
open. The deliberate bad-callback negative establishes guard refusal only.
The native12 comparison retains the original full converter and original
dynamic pending statement at its stated partial ownership boundaries.

The final producer audit found no owned jobs and a free component lease. Source
and SDK were clean at qualification; original evidence remains ignored and
intact for integration cleanup. SDK/runtime behavior and counter2 are unchanged.
Historical producer identities remain authoritative after this Markdown-only
closure.
