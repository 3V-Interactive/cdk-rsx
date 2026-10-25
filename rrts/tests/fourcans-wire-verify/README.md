# Typed Fourcans block verification

Build this native host tool from the same source and native target used to
generate the canister's Candid interface:

```sh
cargo build --locked --offline --release -p rrt-fourcans-wire-verify
```

Pass its absolute executable path to the artifact packager with
`--block-verifier=...`. The packager copies and hashes it; the benchmark validates
that hash before creating PocketIC and selects it automatically. Observer
manifests must preserve the same `blockVerifier` record.

After the measured load, the benchmark sends sampled block payloads to the tool
as a JSON array of byte arrays on stdin. It decodes every payload using the real
Fourcans action contract, then explicitly compares its deterministic encoded output
with the sampled bytes. Production decoders do not perform this host-only check. It prints the number
checked or exits unsuccessfully. Independent JavaScript parent hashes and
certificate checks remain unchanged. No canister calls or extra rounds occur
inside this tool.
