# Store natural completion — batch 12

Work starts at factory `42653b2b4e98e3f829b4f657b4fdf6cf7b487635`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The SDK is unchanged; runtime-fix
counter **2** is unchanged. Original artifacts remain ignored for independent
integration review. This is a bounded component advance with an open complete
Store update/provider boundary.

## Exact components

The [runner](../../tools/store_completion.py) reuses the checked
[conversion embedding](store-conversion-batch10.md) and
[record selections](store-records-batch11.md). It retains complete actual
Context, Active, execute_read/write, FrameRecords and BufferedValue bodies.
Its actual Store uses the retained directory branch, with native TLS. Native
Core and its destructor BTreeMap do not exist in this selected receiver; they
are native-only production code, never the Wasm retirement mechanism.

| Caller | Contract |
| --- | --- |
| `destructor` | One nonempty actual Context naturally drops its boxed snapshot, entry Vec and pending Vec; Store and its separately owning directory naturally drop. No finish, Active or provider entry is claimed. |
| `dual` | An actual attached `Box<dyn Storage>` and an actual nonempty Context's `Box<dyn BufferedValue>` naturally end; the concrete provider destructor runs once. Neither TLS protocol nor finish is entered. |
| `read-context` | Complete actual execute_read constructs a read-only Context, enters Active, runs a callback that publishes one clean decoded snapshot, enforces its loan fence, drops Active and naturally destroys Context. Both ordinary success and ordinary Err preserve their result; Store TLS is clear afterwards. No provider is entered. |

The decoded-value publication suffix is the exact production get tail following
successful decoding. Only an opaque cache key and a supplied decoded clean Row are constructed.
No public live Record, module guard, get miss or constructor history reaching
that cache state is proved. The dual caller attaches its real Image provider
without exercising provider allocation liveness through the cache key. Row has two bytes and inert ordinary Drop. Image is a lawful finite
four-slot initialized Storage contract instance, with transient hook/drop
observations; it is not the production Arena. Its owning byte allocation and
observation Rc naturally drop. The real directory is a native Box whose actual
empty initializer reserves one slot; Store holds its nonowning retained pointer.
Global replaces Nyxus allocation. Compiler/std/Any, native TLS and verifier
models remain leaves. There is no general leak-freedom, allocator, Wasm or IC
refinement theorem.

No Context, active guard, directory or snapshot owner is forgotten, retained in
ManuallyDrop or closed by a replacement finalizer in these callers. Source
staging inherited from earlier components includes their unused projections;
the executed callers above use the exact original methods specified here.
Independent source-authored assertion/cover inventories, exact semantic
negatives sharing positive transition helpers, and separate resealed actual
Active-body and retained-provider-erasure controls bind admission. The two
negative claims are that Store TLS remains active after read completion and
that the provider survives its final Store owner. Every other check must pass.

## Diagnosed open boundary

The first diagnostic at `0fc2bb10` used complete actual execute_write and finish
with exactly one clean boxed snapshot, empty pending retirement and natural
retained-directory cleanup. It reached the unchanged90-second cap without a
checkset. This is already the smallest nonempty-cache case; no larger full-World
pipeline or longer bound was attempted.

Natural nonempty Context destruction alone passed at `427341c4` in2.09 seconds.
Two erased owners passed at `dc0db66b` in3.30 seconds. Exact read Context/Active
completion passed at `bb64528b` in2.66 seconds. These localize tractable cuts;
they do not establish the missing composition.

The actual public Store.read/provider query at `ebba9f66`, then a one-query
reduction at `d04060be`, failed after translation. A direct caller-owned Image
provider using exact using_read and execute_read also failed at `f6672eb4`.
The primary report diagnostic is a reachable `missing_definition` for
`drop_glue::<Box<dyn BufferedValue>>`. Dynamic size/alignment and downstream
pointer/deallocation failures follow it. Those failures do not establish an SDK
runtime defect. A separate actual erased Buffered<Row> owner seeded before the
same query did not close this diagnostic (`df88bf1c`). No destructor, undefined
function, pointer, overflow or unwind check was removed.

A conservative vtable-target diagnostic is kept separately as
`vtable-research`, with explicit `-Z restrict-vtable --no-restrict-vtable`.
The initial option-only probe at `bb64528b` exited2 at argument admission: the
launcher required that extra unstable-feature selector. This research profile
is excluded from `all` and remains EXPERIMENTAL_UNQUALIFIED even if it passes.
All other research callers retain the ordinary default profile and remain
excluded from formal exports. Original diagnostics retain their source identity,
actual exits, logs and input/staging receipts.

The [native source projection](../../tools/store_completion.py) reversibly
removes only the single-query proof attributes, replaces its symbolic inputs
with process inputs and evaluates cover expressions. With the supplied pinned
native environment, the production compiler `7df81381d` passed all12 cases at
`df88bf1c`: the exact minimal query and two successive queries, scalar0/1/255,
ordinary success/Err. This is finite native comparison of the actual selected
bodies, including provider TLS, Reset/WorkingFrame and natural destruction.
It is not a formal query theorem, Nyxus/Wasm refinement or IC test. The runner
captures native sysroot inputs, shell/environment imports, exact command/cwd,
binary, case inventory and actual exits for the final cohort.

Dirty survivor publication, retired record removal before reuse, neighbor
preservation, pending retirement and complete actual Store update/provider
composition remain open here. Existing batch10/11 exports retain their stated
assumptions. Ordinary returned Store errors may retain writes and still finish;
consumed-conversion/invariant/publication failure must reach the fatal boundary.
IC rollback remains an execution assumption. No journal, migration continuation,
product bookkeeping or runtime change was introduced.

## Reproduction and review

All ordinary Kani callers keep the pinned0.68.0 tool, default safety checks,
unwind4 and90-second harness cap. Fresh final outputs and their exact source,
seal/exit/obligation map are supplied to integration before independent audit
and notes-only closure. They remain in this worktree's ignored verification/tmp.
Run outputs, binaries, copied sources and receipts are never committed.

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/store_completion.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_store_completion
python3 verification/tools/store_completion.py audit --output /original/run --seal-sha256 ORIGINAL_SEAL
# Separately labelled, unqualified diagnostic:
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/store_completion.py vtable-research
```

The audit reconstructs canonical stages, exact body/erasure mutations, complete
source/import/tool profiles and source-authored obligations, then reconsumes the
original reports and actual process records. Native comparison and research
results remain separate kinds. A later merge or relocated checkout does not
requalify historical evidence.

## Independently reviewed cohort

Root independently reconsumed all eight accepted original outputs at factory
`bbe8651bad5222e53cd2c313847ab5a26d63db49`, unchanged SDK, before this
notes-only closure. Three positives pass nine authored assertions and four
mandatory covers. Both semantic negatives exit1 only at their designated
false claim; their other seven helper assertions and two covers pass. Both
resealed source controls reject, and all12 pinned native cases pass. The all
driver's actual exit is0. All13 admission tests pass.

Original `verification/tmp/store-completion-final-map.json`, SHA256
`d796bfa95a61ee4f74687cbf05009d4ddd4c3d174e74a35b1e3455bba7f6743e`,
binds the exact directories, seals, scopes, sources/imports/tool profiles,
commands/cwd/environment, actual exits and independent inventories. It also
keeps the historical diagnostics. The separate conservative vtable probe
still exits1 with the missing drop-glue definition; its wrapper exits0 only
for correctly recording EXPERIMENTAL_UNQUALIFIED. Root audited that distinction
and rechecked source, checkout and seals afterwards without a new proof run.

The rejected `510dc6c1` cohort retains its original misplaced negative cover
after a deliberate false assertion; it is not qualified. The fresh cohort
above moves the covers before those false claims without changing transitions
or safety checks. Current results prove conditional representation/Store-Active
cleanup only. Provider/write composition and the other open boundaries above
remain open. No runtime defect was confirmed; counter2 remains unchanged.

Original evidence stays ignored and intact for integration cleanup. The final
producer audit found no owned jobs and a free component lease. Historical
identities remain authoritative after this Markdown-only closure.
