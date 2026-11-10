# Opus 5.5 bounded review: final host admission delta (batch 6)

**Reviewer:** Claude Opus 5.5 (`claude-opus-5-5`), max effort. This is a bounded follow-up to the initial Fable review. The earlier, larger final review timed out without a result and is not counted here.
**Snapshot:** working tree at `b4c8df2b6d1b4e3cf0267574dd928359f82d945e`. It was clean at session start; I confirmed the 8-character prefix, and the full SHA is as supplied.
**Limits:**
- Source reading only: 12 files, 20 read/grep calls. Nothing was executed; the tests were read, not run.
- **Not diffed against `f1aa554f`.** "No proof Rust/SDK/pin/patch/registry/SMT/runtime change" is therefore unverified here.
- The `f4c23a0a` results (180 reports/657 goals/2615 leaves; 11 core and 7 resource controls) are Astra's, not mine.
- Foundation ownership, VM and verifier trust boundaries are outside this verdict.

## Verdict
**No blocker in wiring, check order, exit-code discipline or hashing.**

The shared screen (`creusot.py:133-154`) misses three real tool output formats. So the claim that it "rejects independent LLVM/crash/JSON fatals" is overstated. Each miss still needs the exact expected error lines and exit 1, so none can admit a control whose designated rejection didn't fire.

Recommendation: fix the screen now rather than narrow the claim. Only `creusot.py` and the test file change, but that changes hashed source IDs, so the host checks need rerunning.

## Confirmed
- **Exact context is checked before the allowlist** in all six guards:
  - `require_logical_rejection` (`creusot.py:157-166`) and `require_erasure_rejection` (`:169-179`)
  - `validate_compile_control` (`provider_resource.py:150-164`)
  - `compilation_rejection` (`resource_admission.py:83-112`)
  - `require_rejection` (`creusot_frontend.py:109-116`)
  - `validate_config_rejection` (`target_configs.py:171-181`), which removes the admitted headers before the Kani screen.
- **Integer exit 1 is enforced.**
  - The shared helpers enforce it directly.
  - `require_rejection` takes no exit code, but both of its erasure-control callers check `returncode == 1` first (`allocator_refinement.py:192`, `buddy_acquire.py:122`).
  - Model and semantic paths first check `!= 0`, then tighten to 1 through the logical gate (`creusot.py:430,536`).
  - Each frontend label uses its own process result (`creusot_frontend.py:236,249`).
- **Callers use the shared gates.**
  - Growth/zero erasure controls call the shared helper (`:131`). Their semantic and positive paths go through `provider_resource.validate_diagnostics` (`:78`, `:80`).
  - The allocator wrapper delegates unchanged (`:143-144`) and is used at `buddy_acquire.py:154`.
  - Logical negatives: `creusot_index.py:212` and wrong-tag at `creusot_frontend.py:266`.
  - Compile negatives: `creusot_index.py:194`, `creusot_frontend.py:271-290`, `creusot_closures.py:118-121`.
  - `require_wrong_tag_rejection`, named in the brief, does not exist at this snapshot.
- **Allowlist:** only exact error lines are exempt. Any other error line, including indented or upper-case ones, hits the anchored regex. Line-splitting mismatches between `findall` and `splitlines` fail closed. Warnings and non-`compiler-message` JSON still pass (`:143,151`).
- **Hashing and cycles:** each consumer hashes the helper modules it imports:
  - `provider_resource.py:182-184`; growth/zero `:110-112`
  - `creusot.py:391-393`, through `resource_admission.py:122`
  - `creusot_index.py:150-151`; `creusot_closures.py:71-75`
  - `allocator_refinement.py:156-157`; `buddy_acquire.py:83-87`; `target_configs.py:113`

  `target_configs` copies the ANSI regex instead of importing `creusot`. No new top-level cycle.

## Should-fix (non-blocking)
1. **Signals and runtime aborts:** `creusot.py:140` only matches `SIG(SEGV|ABRT|BUS)`.
   - Witness: `erasure_log(t)` + ``  process didn't exit successfully: `x` (signal: 9, SIGKILL: kill)`` + `Error: Compilation failed`, with exit 1.
   - Accepted by `require_erasure_rejection` and `validate_compile_control`.
   - `fatal runtime error: …` and `… has overflowed its stack` are also not matched.
2. **rustc's LLVM handler** prints `rustc-LLVM ERROR: …`.
   - The anchored patterns at `:137` don't match it, and the test only covers `LLVM ERROR:` (`test_compile_diagnostics.py:22`).
   - Witness: `erasure_log(t)` + `rustc-LLVM ERROR: x` is accepted.
3. **JSON compiler crash (ICE):** `:153` only rejects levels `error`, `fatal` and `ice`.
   - rustc labels an ICE `"error: internal compiler error"` and never emits `fatal` or `ice` (test `:27`).
   - Witness: `{"reason":"compiler-message","message":{"level":"error: internal compiler error"}}` is accepted.

**Fix:** match `\(signal: \d+`, `fatal runtime error:`, `overflowed its stack` and `(?:rustc-)?llvm error`, and treat any level where `str(level).startswith('error')` as fatal. Add these real formats to `FATAL` in the test file.

**Exposure:** #1 is plausible on the shared host, if the compiler is killed after the designated error. #2 and #3 are unlikely in these human-format logs.

## Minor
- `require_rejection` matches the expected message by substring (`creusot_frontend.py:114`), not exact equality. An item whose name extends the expected one would pass. I didn't inspect fixture names.
- `require_erasure_rejection` and `require_rejection` allow but don't require the summary lines (`Error: Compilation failed` and cargo's "could not compile" line).
- Only CSI escape sequences are stripped. I didn't inspect the colour settings in `creusot.environment()`.

## Not established
- `creusot_index.py:147,191` runs `compiler_controls` callbacks supplied by other tools. The one supplier I can see, `creusot_perm_place.py:31`, calls `require_rejection(log, 'cannot borrow')`, which takes no exit code. That file is past the 12-file cap, so its exit-1 check is unverified.
- `equality_bridge.py:308` imports `creusot` inside a function; when that was added was not assessed.
- Trusted or external, not checked:
  - the `kani.validate_diagnostics` interface (trusted as instructed)
  - why3find's `Goal Coma.` line format
  - cargo-creusot's exit-code and summary behaviour

## Integration owner disposition

The CLI return identified `claude-opus-5-5` with nonzero model output and
maximum effort. Its factory/SDK checkouts were clean and unchanged before and
after the read-only session: factory `b4c8df2b6d1b4e3cf0267574dd928359f82d945e`,
SDK `409a7176096c06c2dd9b7e491e8dc630951e83b4`. This authenticates the review
model and inspected snapshot; it does not make the review a proof execution.
The frozen `f4` solver results were produced by the verification workers and
integration owner. The review's attribution to Astra means previously reported
results; Astra itself performed source inspection and pure tests only.

The owner reproduced all five concrete fatal-format witnesses before repair.
Source `1ddefde26c6118ca3410d5320b6475e936b1a84b` adds the recommended signal,
runtime/stack-abort, rustc-LLVM and error-prefixed JSON-level handling to both
the shared Creusot and Kani screens. Existing context-validated ordinary errors,
warnings, one-level Cargo unwrapping and opaque symbolic JSON remain unchanged.
Both complete-positive/negative Kani fixtures and all shared compiler-control
contexts now exercise the added formats. All **56 focused tests pass** on this
committed source in 15.487 seconds. An earlier draft invocation was refused by
the intended clean-source guard and is not a qualifying run.

Astra independently audited this four-file patch read-only at `1ddefde2` and
found no blocker. It ran no additional tests, compiler or prover. These finite
format checks do not prove complete diagnostic recognition or verifier soundness.
The owner also inspected the permission-place compiler callback: it requires
exit one before the shared frontend rejection guard. `equality_bridge.py` is
unchanged from the batch baseline; the function-local import adds no new cycle.

The substring match, optional summaries and CSI-only normalization noted above
remain scoped fixture/authoring considerations; this review does not establish
a parser for every possible diagnostic or future fixture name. No SDK, proof
Rust, compiler patch, tool pin, assertion registry or solver budget changed in
this final format repair. Earlier mathematical/receipt qualifications retain
their original source identities.

The final complete verification-tool suite passes **436 tests** in 220.638
seconds at `1ddefde26c6118ca3410d5320b6475e936b1a84b`. No further source
change was needed after this run; subsequent changes are authored reports and
cleanup. Textual format omissions were reproduced directly; this does not
establish their emission frequency under any particular compiler.
