# Native callback root/extent fallback — batch 9

B9-1 qualifies a named **root/extent-only normal-return fallback**, plus actual
dense callback/scalar checks. The complete sparse Store-page metadata-to-payload
handoff remains open. This is neither a complete VecMemory ownership theorem
nor a new Wasm/IC or generic Rust aliasing result.

Final frozen factory: `ba0a0094bc1b725dbdafe15c81332d622dec2b27`; SDK:
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The final `all` command exited zero.
The later note commit changes no consumed proof, runner, SDK or tool input.
No SDK/runtime implementation changed and no runtime fix is counted here.

## Actual checked export

The [shadow](../../proofs/sparse-callbacks/creusot/root.rs) strictly erases seven
methods to their production targets in
[memory.rs](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-platform/src/memory.rs#L228):
`from_bytes`, `into_bytes`, `bounds`, `check_range`, `VecBounds::contains` and
both direct byte callbacks. Four callers check range cases, read values,
ordinary Ok/Err mutation, and constructed current/ultimate owner rejoin.

The conditional receiver has an initialized Vec length between one page and
`MAX_PAGES` pages; requests end within `ROOT_BYTES=512` or exceed the physical
extent/arithmetic bound. Those paths perform no provider metadata read. A whole
page multiple or a valid saved header is not inferred from these weaker root
premises. Store windows, provider-control interiors, Runtime/free holes and
their sparse empty-boundary policy remain outside this formal export.

The complete unchanged `check_range` body establishes converted offsets, exact
checked endpoints and extent rejection. The callback needs its precondition
only for the admitted slice length, rather than for every possible slice.
Read postconditions expose the exact source subsequence. Mutable postconditions
preserve length, mode and all bytes outside the selected interval, transporting
the callback's actual postcondition and ordinary Err writes.

`constructed_root_owner` uses actual public `from_bytes` over one initialized
64-KiB plain Vec, lends through a current mutable owner, ends the borrow, then
consumes actual `into_bytes` into the ultimate owner. It checks the changed
byte and the entire complement for both result cases. It does not set a private
sparse flag or claim that plain bytes construct a retained page authority.

The root source context retains exact original direct methods and required
types/helpers, avoiding the unrelated unsupported dynamic-region route. The
original `Pool::committed_pages` declaration is unconditionally unavailable
under a staged-only `requires(false)`, with its complete decorated item/body
audited against the original source. Reaching it emits a false-precondition
obligation. A forced `[65536,65537)` request at two pages fails that exact
root contains obligation. No metadata specification or global helper exception
was added; [creusot_report.py](../../tools/creusot_report.py) is byte-identical
to the batch's starting source. MemoryError derived program helpers receive an
additional local denial.

## Library and target assumptions

The exact pinned [standard declarations](../../proofs/sparse-callbacks/creusot/stdlib.rs)
remain explicit specification leaves:

- `Vec::as_ptr` is permitted as an observational call, with **no** origin,
  address, nonnull, dereference, alias or permission postcondition. The returned
  pointer is never used for a metadata read under this root contract.
- Native64 `usize::try_from(u64)` returns the same integer successfully.
- `Result::map_err` uses the same explicit generic law as the existing Ashroot
  declaration. Its arbitrary generic body is not proved by the scalar witness.

Native64 little-endian is a compile-time gate. The existing pinned Creusot and
corrected Kani installations, normal prover/harness caps and ordinary safety/
unwind checks are preserved. Kani checks actual native conversion/map-error
operations and full direct dense callback bodies; those results are companion
checks, not a shared proof kernel or an automatic cross-compiler theorem.
Compiler/verifier/stdlib semantics and ordinary allocation models remain TCB.

## Final qualification

All output IDs below are ignored under this worktree's `verification/tmp/`.
Counts are separately scoped and must not be added into coverage percentages.

| Actual check | Result | Output ID |
| --- | --- | --- |
| Root/extent positive, including constructed owner | 11 reports / 64 main-and-imported goals / 64 closed / 0 open; child exit 0 | `sparse-root-positive-de5fd84a` |
| False Err effect after ultimate-owner rejoin | Complete 11/64 context, 82 closed + exactly one designated open leaf; child exit 1 | `sparse-root-semantic-ef5d4bd4` |
| False Ok effect after ultimate-owner rejoin | Complete 11/64 context, 77 closed + exactly one designated open leaf; child exit 1 | `sparse-root-success-semantic-0198a97d` |
| Changed checked-add executable body | Exact strict-erasure rejection of `memory::sparse_root::<impl memory::VecMemory>::check_range_root`; child exit 1 | `sparse-root-erasure-923db2fa` |
| Forced non-root request | Declared one-report/two-goal negative scope, eight closed + one open false-precondition leaf; child exit 1 | `sparse-root-nonroot-cf6f8214` |
| Actual dense/scalar Kani callers | Three positive harnesses, 18 authored assertions, seven required reachable covers; child exit 0 | `sparse-callbacks-20261106T143645Z-leaves-3046761d` |
| Wrong direct window origin | Exactly its authored assertion fails; child exit 1 | `sparse-callbacks-20261106T143705Z-origin-negative-33b659ea` |
| False rollback of ordinary Err writes | Exactly its authored assertion fails; child exit 1 | `sparse-callbacks-20261106T143720Z-error-negative-16e4019f` |
| False invocation of rejected callback | Exactly its authored assertion fails; child exit 1 | `sparse-callbacks-20261106T143733Z-invocation-negative-c17d77cc` |
| Complete actual native construction/claim/direct-callback/reopen | Compiled and executed successfully; sealed executable verified before/after execution | `sparse-callbacks-native-04a7eec3` |

Each non-erasure root run independently inventories all **39 raw theories**:
11 checked files and 28 explicitly unproved original/derive/refinement files
with 40 goals. No excluded derive supplies a checked program helper. The forced
non-root action still inventories that complete context before proving only its
declared single negative report; it is not another positive qualification.

The native record retains original staged/input/compiler/executable/log hashes,
both zero exits and the exact execution sentinel. Its SHA256 is
`2ac769529db840c0d01333c73664a0ea1e7058a9f7165b6838057cd2dd0416b1`.
Native execution uses full production construction and actual claims, validates
the sparse image, tests root/Store/Runtime/free/empty/overflow windows and
ordinary Err effects, then reopens the final image. It is finite evidence,
not a formal sparse initialization/history or payload-ownership bridge.

Local post-run reconsumption rechecked every receipt/source/stage/tool identity,
complete raw goal classifications, report/control populations, Kani authored
identities and native artifact binding. Its ignored review snapshot SHA256 is
`1cd541b8f2ebf95d0d308052189be44964fecbc36d4983bb59ec64735bf4800f`.
This author-local snapshot is material for independent owner review, not owner
approval, host attestation, fresh SMT or a new proof kernel.

All **59 focused verification-tool tests pass** in 4.984 seconds. They include
removing/replacing/conditionally wrapping the unavailable metadata precondition,
changing its body, staged file/directory symlinks, unchecked derives, std-law
drift, native artifact/log/permission changes, exact erasure identity and the
default `all` dispatch. Unqualified whole-image probes are not in that dispatch.

## Refused frontiers and next connection

The first complete constructor/direct-read Kani probe at `0f6908d6` exited
through a CBMC status-139 failure (`0ca6618a`), without qualification. The
source-linked supplied five-page direct-read probe at `c96f53fb` reached
symbolic analysis but exceeded the normal 90-second cap (`6d53317e`); it remains
unqualified. Neither route was repeatedly retried or given reduced production
page geometry, weaker pointer checks, stubs or larger budgets.

The first full-memory root frontend retained the existing `dyn RetainedBounds`
rejection (`c53190b3`). Exact direct-method staging avoids that unrelated type.
Later admission attempts correctly refused an unregistered original metadata
helper, an unguarded two-open-leaf false control and an incorrectly named
erasure diagnostic. They were repaired before final qualification; no failed
attempt or earlier source result is relabelled as this final cohort.

The next B9-1 connection remains actual Vec bounds/metadata origin, checked
sparse query consumption, ending that metadata loan before mutable payload
access, and a constructed same-image Store callback with full owner rejoin.
That consumer must obtain fresh approved query/core/claim producers if it imports
their contracts. The current root fallback creates no physical permission from
a Copy descriptor or `as_ptr`, admits no successful growth/release/reentry and
does not close the general dynamic-region or Wasm-world resource frontier.

Reproduce using preprovisioned tools and this worker's private caches/targets:

```sh
python3 -B verification/tools/sparse_callbacks.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_sparse_callbacks test_creusot_report
```

Product algorithms, representations, API behavior and tool pins are unchanged.
No performance measurement is claimed. One synchronous DTS upgrade, IC rollback,
owner-private memory and no loan across await remain policy. Generated outputs
are retained only for integration review; no evidence archive is committed.
