# Async runtime qualification

This fixture tests `cdk-rsx` calls, timer restoration and the Store's upgrade
boundary in [PocketIC](../../tests/apps/src/async_probe.rs). Its root uses the
same marker and scoped access as the ordinary applications.

`bad_lease` deliberately holds a Store lease across a call and narrowly allows
the suspension lint so the harness can verify runtime rejection. Callback tests
also deliberately trap. These are negative tests, not application patterns.
Use [quickstart](../quickstart/README.md) or [shop](../shop/README.md) as an app
starting point.

Run `bash tools/run-examples.sh` from `ver1/` to build both revisions, generate
their interfaces and exercise this fixture with the four application canisters.
