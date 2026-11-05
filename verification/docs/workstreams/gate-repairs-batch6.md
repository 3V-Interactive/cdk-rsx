# Sixth-batch result admission repairs

Starting factory `f1aa554f1d755f3e5e83de12e1420d634a7e9476`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. These are host runner repairs for
[Astra findings F1/F2](../reviews/astra-foundation-batch6-20261105.md). Product
implementation, proof Rust, frontend patches, solver configuration and budgets
are unchanged. This work does not add a theorem or enlarge any admitted scope.

## Sealed original receipts

The small standard-library-only [receipt helper](../../tools/run_receipt.py)
retains the original serialized input bytes in memory. Before accepting a run,
it requires that `inputs.json` is a regular nonsymlink file with those exact
bytes, both checkout HEADs match, and the factory and SDK are clean. Stage
inventories retain their original hashes and reject missing, changed or
symlinked files, including symlinked intermediate directories.

The helper is mandatory in native provider growth/resource/zero, Wasm authority,
stable leases, stable I/O and retained-region formal runs, and the shared core
and resource-admission runners. Each captures the helper itself among its
source inputs. Existing source, tool, configuration, obligation, cover,
translation and complete-report rechecks remain in place. Retained-region
native compiler controls keep their existing separate regular-file artifact
checks; their final `native.json` is a summary, not the formal input receipt.

Qualification now requires clean frozen source at entry and recheck, including
the shared Kani producer runner. There is no dirty-checkout qualification
adapter. This tightens the earlier native-provider allowance for an unchanged
dirty factory. Proof-side and runtime algorithms remain unchanged.

## Independent fatal diagnostics

The shared Kani consumer rejects anchored compiler/backend errors, thread panic
headers, crash/signal diagnostics and JSON compiler errors beside otherwise
complete positive or designated-negative reports. ANSI escapes are normalized.
Ordinary warnings, symbolic property descriptions mentioning panic, and Kani's
expected assertion-failure presentation remain allowed. The existing known
missing-argument backend warning remains fatal.

The three native provider report consumers now require the actual exit status
and complete diagnostic log. Semantic negatives require exit one, exactly their
named main-goal diagnostic, and exactly the two expected why3find root errors.
Other compiler/prover fatal diagnostics are refused. Positive reports require
exit zero and no root errors. Complete report and imported-goal checks and the
single designated open leaf are unchanged. Default dispatch tests retain every
required semantic, erasure and loan control.

These checks are host-side admission hardening, not a proof of the compilers,
verifiers, host filesystem or adversarial concurrent filesystem behavior.

## Regression coverage and replay

Pure tests use current actual product paths and each runner's real staging.
They cover missing/changed/symlinked receipts and stage inputs, identical-byte
symlinks, staged-directory symlinks, wrong declared identities, clean HEAD moves
with unchanged source/staging, and dirty factory/SDK capture and consumption.
Owned temporary Git repositories exercise identity/status mutations without
altering the real checkout. Fatal diagnostics are tested beside complete
source-derived positive and designated-negative report populations. Existing
mocked backend tests forward actual Git identity reads instead of inventing a
receipt identity.

Reproduction uses the existing isolated pinned tools; setup/install/update and
raw Kani invocation are unnecessary:

```sh
PYTHONPATH=verification/tools python3 -m unittest discover -s verification/tools -p 'test_*.py'
python3 verification/tools/native_provider_growth.py all
python3 verification/tools/provider_resource.py all
python3 verification/tools/provider_zero.py all
python3 verification/tools/wasm_authority.py all
python3 verification/tools/stable_leases.py
python3 verification/tools/stable_io.py
python3 verification/tools/retained_regions.py
python3 verification/tools/resource_admission.py all
python3 verification/tools/creusot.py controls
```

Fresh fixed-source results and their exact identity will be recorded after the
source commit. Earlier component qualifications retain the identities in their
own workstream notes; this repair does not retrospectively relabel them.

An intermediate `38efb2575559faed14e70ae4588269959f0183b6` replay passed
all four new Kani matrices, three native provider matrices and 399 Python tests.
Its first core bridge was refused before translation: a newly added redundant
`factoryStatus` field did not match the bridge's intentionally exact native
producer schema. The producer keeps that exact schema and enforces clean
factory status at entry, capture and recheck. The common receipt separately
records both statuses. A staging regression now checks the exact emitted
producer metadata keys. This failed bridge attempt is not a core proof pass;
the repaired source requires a new frozen replay.
