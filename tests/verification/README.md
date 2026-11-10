# Verification tooling tests

These Python unit tests exercise source admission, report validation and proof
runner behavior. Formal specifications, proof harnesses, frontend fixtures and
the runners themselves remain under [verification](../../verification/README.md).
Running this suite does not execute the product proofs.

From the repository root:

```sh
python3 tools/test.py run --suite verification --jobs 4
python3 -B tests/verification/run.py
python3 -B tests/verification/run.py test_native_sdk test_stable_authority -v
python3 -B tests/verification/run.py discover -p 'test_ashroot*.py'
```

The wrapper supplies the production tools' import path. Nine admission tests
require a clean committed checkout; the unified runner reports those missing
prerequisites as `blocked` while allowing other unit tests to run during editing.
Use the [testing guide](../../docs/testing.md) for selectors and JSON reports.
