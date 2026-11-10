# Allocator geometry and composition proofs

These harnesses use the production SDK allocation functions. Run them through
[the pinned runner](../../../tools/kani.py) from the repository root:

```sh
python3 verification/tools/kani.py run geometry
python3 verification/tools/kani.py run pointer-fit
python3 verification/tools/kani.py run negative
python3 verification/tools/kani.py run buddy
python3 verification/tools/kani.py run buddy-negative
python3 verification/tools/kani.py run buddy-bins
python3 verification/tools/kani.py run buddy-bins-negative
python3 verification/tools/kani.py tool-help
```

Use the integration owner's separately provisioned, read-only Kani installation
under the shared [tool provisioning boundary](../../../README.md#organization)
and [tool pin](../../../tools/kani.toml). The runner provides no setup command.
The production retention compiler is selected separately.
Each run writes fresh, ignored logs and JSON, records source hashes and source
revisions, and checks the source again after verification.
Use the runner's `tool-help` command for verifier options. Calling the raw Kani
launcher without its isolated environment may install default tools, even for
`--help`; component agents must not run installation commands.

| Suite | Actual assertions | Scope |
| --- | --- | --- |
| [Geometry](geometry.rs) | Valid small layouts map to adequate aligned slots; headers fit, span geometry is consistent; direct runs agree with an independent u128 rounding specification; priority bands round-trip | All admitted values for the stated native 64-bit arithmetic domains, including zero size and extreme valid alignment |
| [Contracts](contracts.rs) | Experimental wrapper postcondition and caller placement arithmetic with `stub_verified` | Reported success, but internal clause-depth warnings leave contract reuse unqualified; see [composition status](../../../docs/composition.md) |
| [Pointer fit](pointer_fit.rs) | Allocate one page-sized arena, write a symbolic class/slot, recover its span/page header through production pointer masking, read the byte back | Feasibility within Kani's native memory model; no flat-Wasm-address or complete provenance proof |
| [Negative control](negative.rs) | Deliberately claim every small class has exactly the requested size | Must produce the single designated assertion counterexample; compilation errors, timeouts and unrelated failures do not count |
| [Buddy primitives](buddy.rs) | Actual `tree_index`, masks, `largest_order`, `set_free` and `clear_free`; exact bitmap effects, summaries and named-field framing; set/clear roundtrip | Every admitted native order/node and all eight symbolic u64 words, with initially consistent summaries; no free-forest/heap-history assumption needed for these primitive effects |
| [Buddy negative control](buddy_negative.rs) | Deliberately claim clearing one order empties a shared summary word while another order still has a free node | Must fail only `NEGATIVE_CONTROL_BUDDY_SHARED_WORD` |
| [Page-bin local contracts](buddy_bins.rs) | Actual `link_page`, `unlink_page` and `rebin_page`; exact head/neighbor updates, payload framing and other-bin preservation | Every valid bin/band, arbitrary metadata and valid distinct local neighbors; no arbitrary-history/global-list claim |
| [Page-bin negative control](buddy_bins_negative.rs) | Deliberately claim an old head keeps a null predecessor when a new head is inserted | Must fail only `NEGATIVE_CONTROL_BIN_PREDECESSOR` |

The [fresh acquire probe](buddy_acquire_probe.rs) and
[bounded span histories](buddy_spans.rs) are **unqualified research harnesses**.
They compile against the same verbatim implementation but did not close within
the stated solver budgets. They establish no allocator correctness result.
Their original experiment commands were:

```sh
python3 verification/tools/kani.py run buddy-acquire-research --timeout 30
python3 verification/tools/kani.py run buddy-spans-research --timeout 30
```

The current [source-obligation gate](../../../docs/report-inventory.md) refuses
those two unregistered research suites and `run contracts` before launching a
verifier. Their historical compile/timeout or warning-bearing success records
are not fresh qualification. Further experiments require a reviewed source and
helper inventory, then resolution of the stated semantic/tool limitations.

See the [engine workstream](../../../docs/workstreams/engine.md) for attempted
decompositions, fixture assumptions and exact unresolved scope.

The runner stages `transient.rs` verbatim in an ignored directory and appends a
child module including the proof source. This gives the harness access to private
helpers without editing SDK code or maintaining a second allocator implementation.
The staged source prefix is exactly the production file. The module's unused
`RECIPE_SOURCE` self-include consequently contains the staged file, not a production
ABI certificate; no persistence-admission claim is made from it.

Normal SDK builds never include these files. The SDK source, algorithms, stored
layout and source policy are unchanged. No additional runtime checks or proof
metadata are introduced.

Kani runs its own pinned compiler on `x86_64-unknown-linux-gnu`. Native geometry
results do not establish wasm32 layout correctness, wasm64 compilation correctness,
IC behavior or the retention compiler's correctness. Kani's allocation model also
does not fully model allocator-requested alignment: the pointer suite checks
alignment/recovery in that model and is a compatibility experiment. Reference
aliasing rules and other unsupported UB categories remain outside these results.

The experimental function-contract and verified-stubbing features were enabled
only for the contracts suite. Its original gate checked both the callee contract
and the caller; a stubbed caller alone would be conditional on an unproved promise.
Even both passing reports are currently insufficient: internal clause-depth
argument warnings leave this experimental suite unqualified for contract reuse.
The other suites use direct assertions without this instrumentation.
See the [allocator assessment](../../../../research/verification/experiments/2026-11-04-allocator/assessment.md) for the larger scope
and remaining trust boundary.
