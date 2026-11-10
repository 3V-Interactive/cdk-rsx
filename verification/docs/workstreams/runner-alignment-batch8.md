# Standalone runner alignment — batch 8

B8-1 implements the two selected host-admission repairs from the
[batch-8 plan](../../../research/verification/experiments/2026-11-05-after-batch7/plan-batch8.md) and
[assurance assessment](../../../research/verification/experiments/2026-11-05-after-batch7/assurance.md).
Base factory `445aeec0315040eacd5f8761cdc6652b962433af`; SDK remains
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3` throughout. No SDK code, proof
algorithm, obligation inventory, solver selection, budget or installed tool is
changed. These are verification-host changes and do not increment the runtime-fix
counter or add product instructions, allocation, metadata or Wasm bytes.

## Input and consumption protocol

Both paths in [target_configs.py](../../tools/target_configs.py) and the
standalone [Verus runner](../../tools/verus.py) now use the existing
[run receipt](../../tools/run_receipt.py). They require clean factory/SDK
checkout identities before tool authentication, retain that original identity,
prestage the source-known cases and seal original input metadata exactly once.
They recheck source, listed staged inputs, checkout/status and admitted tools
around each actual action before accepting its result. Extra dynamically
generated output files are not a claim of an entirely closed run namespace.

The target runner prestages all seven malformed-configuration sources before
compilation. It seals intermediate rlibs before further compiler consumption,
native executables before execution, and Wasm before host execution; those
artifacts stay checked during later phases too. Observed responses and output
artifact digests go to `observations.json`, separate from immutable inputs.
The optional existing Wasm64 route prepares its offline Cargo lock before sealing
it, then binds Cargo/core sources and the lock during compilation. That route
was not executed or newly qualified here.

For actual PocketIC execution, input metadata binds Node path/version/bytes,
the complete Node dependency tree and outer dependency alias, host sources,
the selected PocketIC binary and launcher, and the chosen host loader path.
Node option/path/cache overrides are removed. The existing owner-provided loader
path remains available to host tools; only the target compiler gets an isolated
copy without `LD_LIBRARY_PATH`. The shared `compiler_environment` API preserves
the loader-path behavior required by its existing Minima caller.

Target-config and Minima session directories explicitly use unique owned `/tmp`
directories so private long compiler `TMPDIR` paths cannot exceed the local
socket limit. Compiler, Cargo and other temporary/cache directories remain
private. No shared server, instance, viewer, tool installation or lease is
retargeted or deleted.

The Verus runner prestages all four positive/negative sources and command records
before the first proof. Every phase consumes the same receipt and receives a
fresh existing-installation check. Report parsing, exact theorem populations,
designated diagnostics, `--no-cheating`, four proof threads and the normal
180-second process cap are preserved. It still proves mathematical word/run
models, not implementation correspondence merely because it records SDK source.

## Frozen qualification

All final actual runs below use clean factory
`4cc47c0f66d02c321279902d54b25c891d01a32a` and SDK16 above. Code was committed
before qualification. The final qualification note is a later documentation-only
commit and does not relabel those executions.

| Actual check | Result | Ignored output ID |
| --- | --- | --- |
| Corrected Kani target-width | Three positive harnesses, eight required covers | `20261105T233055Z-targets-target-width-569c8199` |
| Target-width negative | Exactly its designated assertion fails; required cover reached | `20261105T233108Z-targets-target-width-negative-cac16498` |
| Native64/wasm32 configurations and headers | Both feature variants compile on both targets; seven exact malformed-config compiler controls; both headers execute successfully | `20261105T233117Z-targets-compiled-1f602c7e` |
| Verus word model | 32 positive obligations; negative retains 31 closed obligations and one designated failure | `verus-20261105T233114Z-851bb56f/words{,-negative}` |
| Verus authority model | 12 positive obligations; negative retains 11 closed obligations and one designated failure | `verus-20261105T233114Z-851bb56f/authority{,-negative}` |

The native header response is `[64,1,1,1,0,1]`; the actual PocketIC wasm32
response is `[32,1,1,0,1,1]`. These reproduce the existing width distinction,
not a new formal target-refinement result. Kani retains its ordinary corrected
CaDiCaL profile and 90-second harness cap. The authenticated CBMC hash remains
`19577c12fe9b233a2288519b42b780b2974fd03566e9fd27a1dd98043ca69f85`.

The unchanged measured PocketIC binary is
`9930ca48c613a019fb8d9bda9ffb39c204907e9244ca960508a84eee9e9af1f4`.
Its bytes are distinguished from IC source research. The host uses existing
Node 24.22.1 and the already installed locked dependency tree; no package install
or tool setup was performed. External loader libraries, OS behavior, compiler
semantics and verifier/solver correctness remain TCB assumptions. Recording a
loader path is not authentication of a whole host/library closure.

## Shared Minima host regression

The same frozen source also runs the existing paired Minima target witness,
after preserving the shared environment API and fixing its short socket state
directory. Checkout SDK16 is unchanged; `evaluatedSdk` independently identifies
the immutable SDK source blobs actually compiled for each side.

| Evaluated SDK | Output ID | Native / actual Wasm32 / PocketIC |
| --- | --- | --- |
| Baseline `409a7176096c06c2dd9b7e491e8dc630951e83b4` | `20261105T233115Z-minima-target-baseline-0eeacf49` | Pass at each exact expected outcome |
| Fixed `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3` | `20261105T233117Z-minima-target-fixed-d0ab7132` | Pass at each exact expected outcome |

All useful-work populations 0/1/1024/4096 complete. Baseline body instruction
counters remain 211/285/71895/286935; fixed counters remain
211/286/72919/291031, matching the earlier scoped witness. This is the same
Global-allocator metadata fixture and measured body interval described in the
[Minima note](minima-batch7.md), not whole-engine or RRT performance. No new
runtime correction or broader ownership proof follows.

## Boundary controls and refused attempts

The new [pipeline controls](../../../tests/verification/test_runner_alignment.py) use real
receipts, staged sources and file/artifact checks while mocking tool execution.
They accept the complete paths and independently reject original metadata
replacement/symlinks, changed or linked future cases, command changes,
factory/SDK HEAD and status drift, tool/compiler changes, native substitution
before use, artifact changes after execution or during later compilation, and
changed Wasm/Node/PocketIC/dependency inputs. These are host-admission tests,
not synthetic proof qualifications. Existing exact report/diagnostic tests remain
in force.

The final six-module focused suite passes **66 tests in 22.833 seconds** from
the frozen clean tree. It includes actual receipt helper tests, native witness
checks and [Minima interoperability regressions](../../../tests/verification/test_minima.py).
The latter exercise the actual host wrapper with mocked compiler/host work under
a private temporary-root setting, verifying that its socket state stays under
`/tmp` and its owner-supplied loader path remains available.

Earlier target attempts at `a417840d` and `40eba226` were refused rather than
accepted: first the isolated compiler environment hid a needed host loader
library; then inherited private `TMPDIR` exposed the socket path limit. Only
the failed run's identified owned server/client was stopped. The final source
separates host/compiler environments, uses the explicit short state root and
passes all actual checks above. An expanded receipt-test command issued before
source freeze also correctly refused the dirty checkout; the final suite was
rerun from the committed clean tree. None of those attempts is a proof pass.

Reproduce with existing prepared tools, the pinned production environment and
private targets/caches:

```sh
python3 verification/tools/target_configs.py all --rustc "$RUSTC" --pocket-ic /path/to/qualified/pocket-ic
python3 verification/tools/verus.py run
python3 -B tests/verification/run.py \
  test_target_configs test_verus test_runner_alignment test_run_receipt test_native_witness test_minima
```

Historical results retain their original identities. These two selected runners
do not establish complete admission coverage of every future runner, Rust aliasing
soundness, a shared proof kernel, physical provider authority or general Wasm/IC
refinement. Final generated outputs remain ignored for integration review; only
authored code, tests and this scope note are committed.
