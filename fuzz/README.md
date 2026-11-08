# Native fuzz tests

Fast, stateful tests of the actual SDK implementations, without PocketIC.
Each input starts with fresh storage and runs up to 128 operations against an
independent ownership or byte model. The same target code runs in deterministic
smoke tests and coverage-guided libFuzzer campaigns.

From the repository root:

```sh
# Once: fetch locked dependencies into fuzz/tmp/.
python3 fuzz/run.py prepare

# Quick check: authored seeds plus 64 mutation/random cases per target.
python3 fuzz/run.py smoke

# More deterministic cases, with a reproducible seed.
python3 fuzz/run.py smoke all --cases 1024 --seed 42

# Once: also install the pinned cargo-fuzz tool privately.
python3 fuzz/run.py prepare --coverage

# AddressSanitizer, coverage feedback, debug assertions and overflow checks.
# The time budget applies separately to each target, after compilation.
# A failing target does not stop the rest; a summary follows and the exit is nonzero.
python3 fuzz/run.py fuzz all --seconds 30
python3 fuzz/run.py fuzz heap --seconds 300 --seed 42
# Parallel workers per target, continuing past crashes and saving each input.
python3 fuzz/run.py fuzz wire_types --seconds 300 --jobs 8

# Replay an authored hex seed or a raw generated input.
python3 fuzz/run.py replay heap fuzz/seeds/heap/mixed_classes_resize.hex
python3 fuzz/run.py replay heap fuzz/tmp/artifacts/heap/crash-HASH --coverage
```

The existing SDK compiler must already be installed as described in the
[repository setup](../README.md#layout-and-compiler). These runners currently
target Linux x86-64. They source the SDK environment and use its pinned compiler;
they do not install or modify it. Python 3.11+, a C++ toolchain and the usual
native Rust linker dependencies are required. `prepare` permits dependency
downloads; subsequent builds and runs are offline. The lockfile pins Rust
dependencies, including libfuzzer-sys 0.4.12; the private cargo-fuzz version is
0.13.2. One runner owns the build caches at a time.

## Targets

| Target | Real implementation exercised | Independent checks |
| --- | --- | --- |
| `page_pool` | Shared page Pool over bounded backing that moves on growth | Linear first-fit run ledger; exact owner/run queries, alignment, protected ranges, live bytes, Store zeroing, growth refusal, quiescent Runtime recovery |
| `heap` | Ordinary Heap and HintedHeap over a pinned PageSource | Exact provider run/base/count ledger; live allocation alignment and disjointness, initialized bytes, resize prefix and refusal preservation, complete final release |
| `vec_memory` | Plain and sparse retained VecMemory | Byte/extent model; growth, direct and region loans, pair isolation, bounds, ordinary callback errors, reopen and genuine Runtime holes |
| `hylix` | Arena over VecMemory with small cache configurations | Live block/byte model; cache pressure, resize, overlapping copies, stale generations, nested reads, root identity and commit/reopen |
| `hylix_api` | Hylix Queue, Vec, Map and Blob APIs the ownership targets do not call directly | std models and exact-block ledger; ring wrap, prefix visits and retirement, comparison lookups, all range bound kinds, field reads, transient round trips |
| `hylix_tokens` | Arena Block admission, read-only frames and Plain records | Mutated live and stale tokens refused by every validating call; survivors unchanged; read-only frames never reach the provider; reopen with different cache settings |
| `hylix_codec` | Stable codecs over arbitrary bytes | No panic; wrong lengths refused; accepted values reach an encoding fixed point |
| `wire` | Bounded Wire frames | Independent positional encoder; malformed frames, method and direction identity |
| `wire_types` | Wire decoding of endpoint-shaped types, including Nyxus containers and `DEFAULT_LIMITS` argument tuples | Value round trip; byte limits; refused integer forms; hostile length prefixes; Nat and Int against native integers |
| `tripwire` | Lazy requests, nested lists and source windows | Independent eager parser; boundary sweep of every directory word; ranged and chunked reads; byte limits; failing or lying Sources |

Heap inputs use 8–16 provider pages, PagePool uses 16–32 pages, and VecMemory
uses at most 16 pages. Hylix has at most 16 live blocks with payloads up to 8,193
bytes. Full survivor checks run between operations and during cleanup, except in
`page_pool`, `vec_memory`, `hylix_map` and `hylix_transform`: those run them every
`FULL_CHECK_INTERVAL` operations and throughout cleanup, keeping each operation's
own assertions. A fault fails the same input, only some operations later. PagePool
recovery and reattachment are bounded separately because full format validation
scans the platform's entire metadata capacity.
The PagePool model deliberately checks the current first-fit placement policy;
a future valid placement-policy change must update that expectation.

Unsafe calls receive only exact live allocations with their current layouts or
exact live page runs. Invalid inputs go to safe validating APIs. Newly allocated
payload and resize growth are initialized by the harness before reading them;
zero fills in the Heap target do not test a zeroed-allocation facade. No loan or
payload pointer survives backing relocation. Callback `Err` preserves writes;
the harness does not simulate IC rollback by catching a panic and continuing.

## Layout and failures

```text
fuzz/
  src/targets/     # state machines, models and bytecode documentation
  src/bin/        # deterministic seed replay and mutation runner
  fuzz_targets/   # thin libFuzzer entry points into the same targets
  seeds/<target>/ # authored, commented .hex programs; reduced regressions go here
  scripts/        # private build environment
  run.py          # prepare, smoke, fuzz and replay
  tmp/            # ignored tools, dependencies, builds, corpus and crash artifacts
```

Generated corpus lives in `tmp/corpus/<target>/`; failures go to
`tmp/artifacts/<target>/`. Successful campaigns reuse the corpus on later runs.
Smoke assertion failures save the input as `tmp/artifacts/<target>/smoke-failure`
before propagating the panic; the failed state is discarded. Process aborts and
external kills cannot use that panic handler.
Keep generated inputs and build output out of Git. Preserve a confirmed failure
as a small commented hex regression seed once its driver assumptions have been
checked. The operation encodings are documented at the top of each target.

These tests complement the [formal verification](../verification/README.md).
They check concrete native histories; they do not prove arbitrary histories,
Wasm's shared linear-memory implementation, installed upgrades or IC rollback.
AddressSanitizer observes the provider's backing allocation rather than every
internal slab lifetime, so the independent ownership and byte checks remain
essential. Minima collections, graph structures, executor and timers have no
target yet.

Only API callers are untrusted. Their bytes reach Wire and Tripwire, and the SDK's
compile-fail tests keep stable identities out of both. Developer code decoding a
`Codec` from stored bytes is trusted, so `hylix_tokens` does not model tokens aimed
at payload crafted as a descriptor and header.
