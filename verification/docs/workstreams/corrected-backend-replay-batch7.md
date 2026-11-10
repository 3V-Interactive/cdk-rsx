# Corrected-backend replay: physical, stable and resize-copy scopes

All requested normal-runner suites pass at clean frozen factory
`17887d562df16ec8d112e1689b447f2436478bdf`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. These are fresh corrected-backend
receipts, separate from the historical qualifications. No proof, runner, product
code, manifest, budget or installed tool was changed for this replay.

## Admitted tool and execution

All twelve receipts identify the same schema-two Kani 0.68.0 installation,
native `x86_64-unknown-linux-gnu`, Rust
`1.100.0-nightly (8925ea358 2026-08-20)`, and corrected CBMC 6.11.0:

| Identity | Value |
| --- | --- |
| CBMC source label | `820ff0f555b43fb78e0cd9332e498461bd14244b` |
| Reviewed patch SHA256 | `fe28fc4c0addca30ebd2fd2cbe4080bbdf7fd869cde183e8bbbdc4ad4e80546f` |
| Admitted CBMC SHA256 | `19577c12fe9b233a2288519b42b780b2974fd03566e9fd27a1dd98043ca69f85` |
| CBMC size | 18,918,056 bytes |
| Complete corrected release-tree digest | `5ae74a894efc286e99c098139f0fb354851e3e393e4f18874961aa35f2e5ec9f` |
| Authenticated official archive SHA256 | `32e2b484d73ede0bbf64a2cf0879c4259422497d8aec4ee67d448de9ae7843d3` |

The integration owner supplied the existing fixed home; this worker performed
no setup, installation or tool mutation. The [normal admission gate](kani-provenance.md)
authenticates the release and its one reviewed backend replacement, native
compiler/launcher trees and canonical selections. These hashes bind admitted
bytes and source labels; they do not prove compiler/backend soundness or source
build provenance. See the [separate admission review](../../../research/verification/reviews/kani-backend-admission-batch7.md).

Only the normal runners below executed, sequentially. Default CaDiCaL selection
was retained, without a solver option/override or raw Kani invocation. Existing
per-harness caps were unchanged: physical 30s; platform and stable-capacity 180s;
stable-bytes and resize-copy 90s. Existing unwind/safety and mandatory-source
obligations remained enabled; experimental function-contract suites were not run.

```sh
python3 verification/tools/physical.py
python3 verification/tools/platform_providers.py
python3 verification/tools/stable_capacity.py direct
python3 verification/tools/stable_capacity.py direct-negative
python3 verification/tools/stable_capacity.py adapter
python3 verification/tools/stable_capacity.py adapter-negative
python3 verification/tools/stable_bytes.py
python3 verification/tools/resize_copy.py all
```

## Fresh results

Retained worktree: `playground/verification-20261105-07/resize`. Paths below
are relative to **that worktree's** ignored `verification/tmp/`, not new root
builds or portable receipts. The cohort orchestration log is
`physical-replay-20261105T214657Z`; it contains no authored source or theorem.
All listed native-model targets completed with exact report membership.

| Actual suite | Harnesses | Satisfied mandatory covers | Result | Ignored report directory |
| --- | ---: | ---: | --- | --- |
| `physical` | 4 | 11 | Pass | `runs/20261105T214700Z-physical-7087c979` |
| `physical-negative` | 1 | 1 | Exact byte-order counterexample | `runs/20261105T214710Z-physical-negative-52a4849c` |
| `platform` | 8 | 28 | Pass | `runs/20261105T214717Z-platform-318c1459` |
| `platform-negative` | 1 | 0 | Exact non-strict-growth counterexample | `runs/20261105T214727Z-platform-negative-92449ecd` |
| `stable-direct` | 2 | 7 | Pass | `runs/20261105T214735Z-stable-direct-1ad00e72` |
| `stable-direct-negative` | 1 | 0 | Exact failed-growth counterexample | `runs/20261105T214743Z-stable-direct-negative-31f10da5` |
| `stable-adapter` | 2 | 4 | Pass | `runs/20261105T214750Z-stable-adapter-1e7302dd` |
| `stable-adapter-negative` | 1 | 0 | Exact physical-rollback counterexample | `runs/20261105T214759Z-stable-adapter-negative-01a400a0` |
| `stable-bytes-positive` | 6 | 14 | Pass | `runs/20261105T214807Z-stable-bytes-positive-81a328e7` |
| `stable-bytes-negative` | 1 | 1 | Exact neighbor-frame counterexample | `runs/20261105T214829Z-stable-bytes-negative-4d177b81` |
| `resize-copy` | 1 | 3 | Pass | `resize-copy-20261105T214837Z-positive-7fe3c6ea` |
| `resize-copy-negative` | 1 | 1 | Exact prefix counterexample | `resize-copy-20261105T214844Z-negative-d9a4004e` |

Each negative fails only its designated source assertion, with all other required
semantic/safety checks accepted. Required covers and successful assertions must
be reachable; unrelated failure, missing check, unsupported reachable operation,
incomplete result or an unsatisfied cover cannot count as qualification.

Every runner sealed original metadata, clean factory/SDK identity, source and
staged-input hashes before execution and rechecked them with installed tools
before consuming results. All twelve final receipts agree on the frozen source,
SDK and complete admitted tool identity. The scope of staged-inventory checking
remains the listed files, as described in the [receipt note](receipt-coverage-batch7.md).

## Scope remains unchanged

| Replayed component | Accepted boundary |
| --- | --- |
| [Physical bytes](physical.md) | Selected actual raw read/write bodies in a different Window receiver, native64 little-endian, bounded 24-byte images. No whole Pool/provider authority theorem. |
| [Platform wrappers](platform.md) | Actual profile values and selected wrapper bodies under explicit Wasm primitive semantics, plus read-only/empty Vec and geometry checks. Native64 checks of both profiles are not Wasm32/Wasm64 execution or production backing admission. |
| [Stable capacity](stable.md) | Complete capacity arithmetic over full u64 values and the actual StableMemory adapter under an explicit scalar stable64 model. Adapter lease failure may leave physical growth; no rollback, exclusive-world construction or VM theorem is inferred. |
| [Stable bytes](stable-bytes.md) | Full scalar bounds/operands, actual adapter bodies and independent symbolic 16-byte stable images with 0–8-byte requests. No arbitrary-size I/O, physical stable authority or target/VM proof. |
| [Resize copy](resize-success-batch7.md) | One actual raw copy over symbolic initialized source `[u8;8]`, destination `[u8;12]`, count 0–8 and arbitrary queried position. No generic intrinsic, page ownership, uninitialized-tail or complete Heap proof. |

This replay does not rerun or relabel the separately qualified Creusot direct
resize composition, claim-completeness scope or historical full-core result.
Those retain their exact original source/tool identities and limitations.
Other scalar/buddy/slab/core-translation and tooling replays belong to the
integration owner's separate populations. No SDK instruction, latency, memory
or Wasm-size comparison is claimed. Reports remain ignored for review; only
this authored scope note is committed.

## Root scalar, buddy and slab replay

A separate sequential root cohort uses the same clean factory `17887d56` and
SDK16 pair above, the same authenticated corrected tool inventory, ordinary
solver selection and each runner's default budget. Every positive and exact
negative is admitted by the unchanged shared source/property/diagnostic gates.
The cohorts below overlap earlier proofs and are not new disjoint coverage.

| Suite | Positive harnesses | Positive covers | Exact negatives | Negative covers | Output ID |
| --- | ---: | ---: | ---: | ---: | --- |
| geometry | 4 | 7 | 0 | 0 | 20261105T214717Z-geometry-f8aa2bef |
| negative | 0 | 0 | 1 | 0 | 20261105T214744Z-negative-a0675e94 |
| pointer-fit | 1 | 1 | 0 | 0 | 20261105T214751Z-pointer-fit-6eef6fae |
| buddy | 4 | 9 | 0 | 0 | 20261105T214941Z-buddy-13ddb972 |
| buddy-negative | 0 | 0 | 1 | 0 | 20261105T215001Z-buddy-negative-4de49dd3 |
| buddy-split | 2 | 6 | 0 | 0 | 20261105T215008Z-buddy-split-f518846d |
| buddy-split-negative | 0 | 0 | 1 | 1 | 20261105T215148Z-buddy-split-negative-696ed972 |
| buddy-bins | 6 | 20 | 0 | 0 | 20261105T215156Z-buddy-bins-b61fa212 |
| buddy-bins-negative | 0 | 0 | 1 | 0 | 20261105T215248Z-buddy-bins-negative-eeb340a1 |
| buddy-bins-heap-negative | 0 | 0 | 1 | 0 | 20261105T215255Z-buddy-bins-heap-negative-fb304333 |
| slab-links | 6 | 18 | 0 | 0 | 20261105T215302Z-slab-links-574fc77d |
| slab-links-negative | 0 | 0 | 1 | 1 | 20261105T215758Z-slab-links-negative-a627e363 |
| slab-slots | 2 | 10 | 0 | 0 | 20261105T215805Z-slab-slots-3df7dbca |
| slab-slots-negative | 0 | 0 | 1 | 1 | 20261105T215833Z-slab-slots-negative-67183520 |
| slab-chain-geometry | 1 | 5 | 0 | 0 | 20261105T215841Z-slab-chain-geometry-b9ec9974 |
| slab-chain-steps | 4 | 16 | 0 | 0 | 20261105T215855Z-slab-chain-steps-11e980f0 |
| slab-chain-negative | 0 | 0 | 1 | 1 | 20261105T220036Z-slab-chain-negative-ac908433 |
| slab-chain-list-negative | 0 | 0 | 1 | 1 | 20261105T220046Z-slab-chain-list-negative-768dfc2d |

Reproduce the same population from a clean prepared checkout:

```sh
for suite in geometry negative pointer-fit buddy buddy-negative buddy-split \
  buddy-split-negative buddy-bins buddy-bins-negative buddy-bins-heap-negative \
  slab-links slab-links-negative slab-slots slab-slots-negative; do
  python3 verification/tools/kani.py run "$suite"
done
for suite in slab-chain-geometry slab-chain-steps slab-chain-negative slab-chain-list-negative; do
  python3 verification/tools/slab_chain.py "$suite"
done
```

The slab chain source fixtures retain the empty/singleton/bump-capacity bounds
in their [scope note](slab-chain-batch7.md); the separate 34-VC model is not
reproved by this native cohort. No whole allocator, physical provider, Wasm or
arbitrary Rust aliasing guarantee follows from these results.
