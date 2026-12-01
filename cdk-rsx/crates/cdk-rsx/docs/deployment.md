# Deploy a CDK RSX canister

Use ICP CLI (`icp`) to install the prepared Wasm from the canonical SDK
builder. First install that exact artifact locally and exercise the app with
its generated IC Wire client. The release guide covers building and testing
without an SDK checkout.
[Install ICP CLI](https://cli.internetcomputer.org/1.8/guides/installation/) ·
[Canonical build and local test](consumer.md)

## Confirm the target

Before a live mutation, confirm the approved network, canister principal,
controller identity, operation, and prepared artifact. Use the principal
and explicit network and identity in the deployment command. On an existing
deployment, confirm the application phase with the developer if unclear and
preserve its state while waiting. The developer declares production.
[Application phases](../../../../docs/evolution.md#decide-the-application-phase)

Verify the build's `<app>.SHA256SUMS` from its artifact directory and identify
the prepared `<app>.wasm` and its `wasmSha256` in `<app>.manifest.json`.
Set `prepared_wasm` to that file's path and `canister_id`, `network`, and
`controller_identity` to the approved values. Check the target's status,
controllers, and current module hash. If the network is a URL, supply its
root-key configuration with `--root-key`.

```sh
icp canister status "$canister_id" \
  --network "$network" --identity "$controller_identity"
```

## First install

If provisioning is part of the approved operation, use `icp canister create`
with the intended controller set and funding. Take the new canister principal
from the create result and confirm that it is empty.
[ICP canister creation](https://docs.internetcomputer.org/guides/canister-management/lifecycle/#create-a-canister)

Write the bytes returned by the generated constructor codec to the file in
`constructor_args`. Encode even a unit constructor with its codec. Pass the
file as raw binary and use explicit install mode.
[Constructor examples](consumer.md#try-the-generated-client-locally)

```sh
icp canister install "$canister_id" \
  --network "$network" --identity "$controller_identity" \
  --mode install --wasm "$prepared_wasm" \
  --args-file "$constructor_args" --args-format bin
```

[ICP CLI install options](https://github.com/dfinity/icp-cli/blob/v1.9.0/docs/reference/cli.md#icp-canister-install)

## Upgrade with KEEP

Match the installed module hash to the locally rehearsed baseline and
recheck the exact candidate. Apply the installed app's dispatch pause and
pending-work policy before upgrading. The old pre-upgrade hook must run.
[Build and qualify the KEEP candidate](consumer.md#build-a-supported-keep-candidate) ·
[Dispatch control](dispatch.md)

For Running KEEP, use the app's controller tool to send `install_code` or
`install_chunked_code` directly, with `wasm_memory_persistence = keep` and
the target principal as the effective canister ID. ICP CLI v1.9.0 stops and
restarts a Running canister during `icp canister install` in upgrade mode.
Its generic `icp canister call` routes by the destination principal and
lacks management-call effective canister routing.
[Management install specification](https://docs.internetcomputer.org/references/ic-interface-spec/management-canister/#ic-method-install_code) ·
[ICP CLI stop/start behavior](https://github.com/dfinity/icp-cli/blob/v1.9.0/crates/icp-project/src/operations/install.rs#L283-L321) ·
[ICP CLI call routing](https://github.com/dfinity/icp-cli/blob/v1.9.0/crates/icp-cli/src/commands/canister/call.rs#L415-L421)

Use this command when the approved maintenance window includes stopping and
restarting the canister. A generated typed root restores retained state in
its upgrade hook, independently of the fresh-install constructor.

```sh
icp canister install "$canister_id" \
  --network "$network" --identity "$controller_identity" \
  --mode upgrade --wasm-memory-persistence keep --wasm "$prepared_wasm"
```

## Verify the deployed release

Check that the canister is Running and its module hash matches `wasmSha256`.
Exercise the approved smoke checks through the generated client. After KEEP,
read representative retained data and check that fresh work can proceed.
If an upgrade rejects, check that the previous hash and state are intact.
Follow the installed image's dispatch recovery procedure if abandoning the
upgrade. If submission or restart has an uncertain outcome, establish the
current state and resolve the outstanding operation before retrying.
[Dispatch recovery](dispatch.md)

Record the network, principal, module hash, and smoke-test results. For a
production baseline, retain the exact installed Wasm, build and source
receipts, and the supported generated clients and their runtime files.
[Freeze the supported baseline](../../../../docs/evolution.md#decide-the-application-phase)
