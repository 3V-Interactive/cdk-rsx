# Raw page instrumentation

Production builds use the sole checked native-root `prepare` path and PocketIC
server tracing. For independent fresh-install calibration modules only:

```sh
cdk-rsx-wasm profile-pages input.wasm output.wasm
```

This rewrites explicit marker sites and writes `output.pages.json`. It does not
prepare a retained root, certify an upgrade or replace its startup guard. There
is no prepare --page-profile alternate mode. See [the guide](../../../../docs/profiling.md).
