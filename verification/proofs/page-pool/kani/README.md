# Page-pool Kani proofs

## Checked equality contracts

Use the separately provisioned tools under the shared
[tool provisioning boundary](../../../README.md#organization). From the
repository root:

```sh
python3 verification/tools/kani.py run equality
```

The [equality harness](equality.rs) calls the actual production `Owner` and
`Run` implementations of both `PartialEq::eq` and `PartialEq::ne`, without
contracts or stubs. Both native-64 harnesses pass. The Owner oracle independently
matches variants; all nine variant pairs and aliased/distinct references are
reachable. The Run oracle compares its start and count fields, with arbitrary
native word values and no allocation-geometry assumptions. Covers include both
alias modes, equal/different keys and maximum word values.

The command also runs a [deliberately false identity contract](equality_negative.rs)
that discards the count. Only its designated assertion must fail; equal and
different counts are covered before that assertion. These are expected bad
contracts, not allocator defects.

The runner stages the unchanged production file with an appended proof module,
checks the complete production prefix and source hashes before/after, and
requires the exact harness set, successful safety checks and reachable covers.
Qualification uses the [pinned Kani toolchain](../../../tools/kani.toml).

This establishes equality for valid Rust values and read-only references in
Kani's native model, including aliased references. It does not prove allocation,
memory-provider behavior or arbitrary unsafe reference histories. No Creusot
equality assumption is imported by these harnesses. A future cross-verifier
consumer must also qualify the model mapping, compiler-generated derive bodies
under its compiler pins, matching targets and producer recheck gate.

## Unqualified allocation-history harness

This standalone crate includes the production
[`page_pool.rs`](https://github.com/Neutrinomic/cdk-rsx/blob/60fd1bbc0b184bc3117e963bb07cdc90d2f0c424/ver1/crates/cdk-rsx-platform/src/memory/page_pool.rs)
module directly. It does not copy the search, bitmap, boundary, release or
recovery algorithms. Run the library without `--tests`, so the SDK module's
ordinary native test modules stay excluded.

Qualification on 4 November 2026 used Kani 0.68.0 and CBMC 6.11.0 on native
`x86_64-unknown-linux-gnu`. The production module compiled, but no property in
this allocation-history crate has been verified. An initial boxed aggregate caused a CBMC
instrumentation crash; the owned raw control allocation below avoids that
representation failure. The focused growth-failure profile timed out at 120 and
300 seconds; a fresh run with array-UF encoding also timed out at 180 seconds.
These are verifier resource limits, with no source assertion counterexample
reported. Claim/release partition preservation and successful recovery remain
open proof obligations.

The shared verification runner owns the Kani pin, source identities and fresh
ignored output directories. From the repository root, the exploratory commands
for the six default harnesses are:

```sh
python3 verification/tools/kani.py run page-pool --timeout 120
```

Use the runner's isolated verifier environment, separately from the production
retention compiler. A completed result requires all safety and unwinding checks
to pass and the stated covers to be reachable. Record the exact tool, target,
Newstack and SDK revisions with any result. These commands alone are not
evidence that a proof succeeded. The optional successful-recovery harness is
enabled by Cargo feature `full-validation`; it is not part of the runner's six
default harnesses and has not been qualified.

The default configuration has 70 logical pages, a reserved Control page at 0,
and a protected Control run at pages 32–33. Symbolic claims request 1–35 pages
with alignments 1, 2, 4 or 8 pages. One history admits two claims, releases at most
one exact live run, then admits a third claim. An independent three-entry live
run list checks disjointness, ownership counts, exact containing runs, bounds,
protected ownership and single-page membership for an arbitrary page in 0–69.
Assertions run after each operation. Claims can fail without assuming success;
covers require both two live runs and allocation above the protected range.

Additional harnesses force owner-word crossings at 32 pages and boundary-word
crossings at 64 pages, preserve a distinguished live run after growth failure,
check invalid claim and release rejection, and check the exact Store zero-range
request when a released Runtime span is reused. The zero-range harness admits
independent old/new counts from 1–68 pages, including reuse with growth and reuse
of a strict prefix. A symbolic independent byte in the entire real control page
checks equality across each operation expected to leave that page unchanged.

The focused growth-failure harness fixes the Runtime run to pages 1–31, alongside
the reserved page and protected pages 32–33. A subsequent Store claim requests
page 34 and encounters provider growth failure. It checks every possible control
byte for preservation, the distinguished run's endpoints and owner, and the
reserved/protected Control runs. Its smaller qualification profile discovers
loop identifiers from a fresh `cargo kani --only-codegen` build with
`goto-instrument --show-loops`: initialization gets 49, adjacent-boundary search
gets 1, and every other discovered loop gets 2 via CBMC `--unwindset`. Fresh
codegen can expose extra helper loops that verification later removes as
unreachable. All surviving loops receive the stated bounds. These bounds retain
unwinding assertions; no assumption shortens production execution. This focused
profile is also unverified after the timeouts above.

Default harnesses use an unwind bound of 96, including initialization's 48 free
summary words. The actual production tables retain their full 98,304-page
capacity. No production table dimension is changed and no loop is stubbed.
Successful recovery calls `validate()`, which scans every slot even with a
70-page configuration. Its separate `full-validation` harness therefore sets
98,305 as its unwind bound; it is excluded from the default command because that
scan can be expensive. The default recovery check corrupts the saved header and
checks that recovery rejects before any write. A successful default run alone
does not establish successful recovery or validation of the full saved table.
The optional successful-recovery harness supplies arbitrary symbolic Store-root
bytes and checks their preservation at an independent arbitrary root offset.

`KaniBacking` owns one real zeroed 64KiB control allocation requested with explicit
64KiB alignment. It owns raw storage without references into the control bytes,
so no shared byte reference aliases production writes. Production reads and
writes use pointers into that object, without creating pointers from integer
addresses.
Kani 0.68.0 models `alloc_zeroed` using `calloc` after checking that the requested
alignment is a power of two; it does not establish the requested pointer
congruence. These metadata checks use the production unaligned reads/writes and
do not assume or prove physical page alignment. Logical page counts model
successful or failed growth. The provider records and
bounds-checks zero requests; it does not allocate or model payload pages. Thus
the assertions target metadata authority and requested zero ranges. They do not
prove payload zeroing/preservation, physical page commitment, native relocation,
flat Wasm addresses, `memory.grow`, wasm32/wasm64 lowering, aliasing rules absent
from Kani, concurrency, reentry, startup quiescence or IC upgrade/rollback.

Preconditions are exclusively owned initialized control storage, exclusive
provider access, and no reentry. Ordinary release histories supply an exact live
run. Separate negative checks intentionally call the documented partial and
wrong-owner rejection branches; they do not prove caller compliance with the
unsafe release contract or authorize stale releases after reuse. Successful
recovery additionally assumes an admitted quiescent handoff. Initialization and
growth preservation of the real control object follow the simple owned provider;
the logical payload-provider contract remains an explicit assumption.
