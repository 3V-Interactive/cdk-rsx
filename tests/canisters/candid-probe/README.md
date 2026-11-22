# Candid lifecycle probe

Wire endpoints exercise the private Candid codec internally and use its required
encoding for management calls. A mocked HTTPS response goes through a named
raw query that bounds Candid input and encoded output and uses the supplied
transform context. The fixture keeps retained sentinels in an ordinary Store
owner and uses the generated root lifecycle with quiescent owner, provider and
callback checks.

The runner checks every codec root is populated, update and teardown trap
rollback, admitted restoration failure after app save, repeated same-code KEEP,
cold and warm codec reuse, first use from a timer future's destructor, and KEEP
rejection while an original physical callback is unresolved. A peer holds the
original request through self-calls, then releases it so that request completes
exactly once.

Install the locked [PocketIC host dependencies](../../pocketic/README.md) first.
Build and run with the pinned environment and an exclusively owned target.

```sh
source tools/env.sh
export ARTIFACTS="$PWD/tests/tmp/candid-artifacts"
export RESULTS="$PWD/tests/tmp/candid-results"
python3 cdk-rsx/tools/build-app.py --manifest-path tests/canisters/candid-probe/Cargo.toml \
  --out-dir "$ARTIFACTS/normal" --name candid-probe --offline --locked
python3 cdk-rsx/tools/build-app.py --manifest-path tests/canisters/candid-probe/Cargo.toml \
  --out-dir "$ARTIFACTS/trap-after-save" --name candid-probe --features trap-after-save --offline --locked
python3 cdk-rsx/tools/wire_runtime.py --wasm-tool "$ARTIFACTS/normal/candid-probe.wasm-tool" \
  --out-dir "$ARTIFACTS/wire-runtime"
export CDK_RSX_WIRE_RUNTIME="$ARTIFACTS/wire-runtime/wire-runtime.mjs"
node tests/pocketic/candid-lifecycle.mjs --source-root="$PWD" --pocket-ic="$POCKET_IC_BIN" \
  --normal="$ARTIFACTS/normal/candid-probe" \
  --trap-after-save="$ARTIFACTS/trap-after-save/candid-probe" --output="$RESULTS"
```

`ARTIFACTS` is an explicit build destination and `RESULTS` must be a fresh path
under `tests/tmp`. Select the qualified `POCKET_IC_BIN` explicitly.
The runner records exact artifact, source-receipt, server and runner identities.
