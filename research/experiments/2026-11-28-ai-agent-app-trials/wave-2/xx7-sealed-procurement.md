# 7. Sealed procurement inbox

An approved supplier submits a synthetic tender quote to one canister. The
supplier client encrypts the quote before making the generated IC Wire call.
A designated reviewer retrieves the envelope and decrypts it off-canister.
One Nyxus inbox owner keeps uploader and tender metadata and the opaque
envelope in `Map<u64, Quote>` with `SharedBytes`. It accepts at most eight
quotes of up to 512 plaintext bytes each. The root attaches that owner and
configures distinct principals at install.
[Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md) ·
[Nyxus collections](../../../../cdk-rsx/crates/cdk-rsx-collections/docs/guide.md)

The seal invoked the SDK Base HPKE API with the reviewer public key and host
OS randomness. Separate processes derived the fixture public key and opened
the envelope using the independent registry `hpke = "=0.13.0"` X25519
recipient. This compares HPKE setup, transcript and decapsulation across two
implementations. The implementations share the RustCrypto ChaCha20Poly1305
backend. The protocol binds the tender and uploader principal bytes as
associated data. IC authorization checks the actual message caller
independently of Base HPKE. The canister receives the encapsulation, tag and
ciphertext, plus visible tender and uploader metadata. Its Cargo graph
contains no HPKE, X25519 or ChaCha20 dependency.
[SDK HPKE contract](../../../../cdk-rsx/crates/crypto/hpke/README.md) ·
[Upstream recipient test](../../../../cdk-rsx/crates/crypto/hpke/src/tests.rs)

## Installed results

The baseline passed five groups and the day-two candidate passed six.

- Anonymous and unapproved callers could not submit. A wrong tender or a
  561-byte envelope returned a typed refusal. A well-formed 644-byte frame
  trapped at the 608-byte wire cap. All refusals left the inbox empty.
- The 512-byte synthetic quote became a 560-byte envelope. The reviewer
  read the exact retained bytes and the reference recipient recovered the
  original quote. The maximum submit and review frames used 564 and 596
  bytes respectively, each below 608. The supplier could not read ciphertext.
- The reference recipient rejected the wrong key, substituted tender,
  substituted uploader and deliberately changed ciphertext. The canister
  accepted the shape-valid tampered envelope and returned those bytes to the
  reviewer, where authentication failed. The canister has no decryption key.
- The eighth quote filled the inbox. The next authorized submission returned
  `InboxFull`, and the ninth ID remained absent.
- On day two, `my_receipt` returned just the ID, tender and envelope byte
  count. The approved supplier recovered its original metadata, and the
  reviewer, outsider and anonymous caller received `Denied`. The canister
  reinstalled as a local prototype for this change. The storage layout
  remained the first prototype version.

## Authoring and skill feedback

[Quickstart](../../../../tests/canisters/quickstart/README.md) supplied the
root and domain arrangement. The first canonical build failed on the native
descriptor compile with `E0308`, expected `(Principal, Principal)` and found
`()`. The root macro defaults to unit arguments. Adding
`arguments = (Principal, Principal)` from the
[root-authoring probe](../../../../tests/canisters/root-authoring-probe/src/root/mod.rs)
made the descriptor and Wasm agree. Link the probe when onboarding apps with
nonempty typed constructors.

The generated constructor sent 61 valid encoded bytes under a 64-byte cap.
PocketIC trapped with `invalid or excessive Wire arguments`. A native decode
of the same bytes under the declared limits gave `Limit(Allocation)` at
2 KiB, and native encoding matched the generated frame byte for byte. A
32 KiB allocation allowance admitted the original frame without widening the
byte cap. The first populated review also trapped at 64 nodes using a byte
buffer. A native reproduction through the generated reply shape and
`wire::evolve::with_encoded_payload` failed at 64 and wrote the full
596 bytes at 128. On day two, wrapping the small receipt in
`Result<Option<Receipt>, Refusal>` exhausted the 32 nodes that admitted
`Result<Receipt, Refusal>`. Raising the receipt node allowance to 128 kept
the same 48-byte cap. Start with an explicit byte ceiling and the SDK
visitor defaults. When tightening visitor allowances, exercise both native
codec directions and the maximum installed success branch.
[Wire limits](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values)

The [creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md)
arrived after the first scaffold. Its generated client link gave the direct
host call pattern. The crypto catalog and independent receiver example are
the shortest path from app requirements to a checked primitive. The
[maintenance skill](../../../../.agents/skills/cdk-rsx-app-evolution/SKILL.md)
made the day-two scope explicit. The change added one query, reused the receipt
projection and regenerated the client in place before the fresh local install.
This is feedback from one evolving brief with a seeded cache.
[Generated client example](../../../../tests/pocketic/packaged-quickstart.mjs)

## Build identities and replay

Unified revision `3909f1346a7d993ce1e56310e4844d0ae5dfdb84`, SDK Git tree
`693b4c89854bbdd94b365b7a4d92c468763bab36`. The canonical target was
`wasm64-unknown-unknown` with `nightly-2026-10-15`
(`7df81381d027710708209f36b98d11b1c88f8d2e`). Node was 24.22.3 and IC
Wire was 0.34.0. The owned PocketIC 16.1.0 process used binary SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Both manifests contained the same 1,589-file SDK subset digest
`672eabf5232fa7f8796fde7569605ddaaf8e5ee9181117c4a6a5147fee66a7cd`.
Closure digests hash `<sha256> <bytes> <relative path>\n` records in
relative path order. The runner verified 1,618 baseline and 1,623 day-two
input and output paths before install.

| SHA-256 | Baseline | Day two |
| --- | --- | --- |
| App source closure | `ded624f7a46eee3edace44a31f44908354ffa597f74fd8e624cf264931c92dfd` | `d510e5d2c1f994e57f1c670b2dd66bda969b0d6f18671bec5a38f8eaa3811d0c` |
| Prepared Wasm | `6e3b180e7f9bddedb6708cec725423f78e69edaf4daccd5f2e0f031680ff5e18` | `e9578a8f2022baea51a9272fe77d221de37aa107059c3c61c3afcd5e61d63d68` |
| Wire descriptor | `5f898ff5f47a55386930c0b5b848867c51e17c3ac3deb74f70f6e252e47cfc59` | `8ffca630dca5f46f882781479cf3303681db37e199bc23cf18679782ded52f7a` |
| Generated client | `e774506748e1fa8d96b1a583ebd6f278292e28b06f96e91ca58a6db064d82921` | `d3bcda00781b8dd7914c6dda28c7c52186583a3bfc5c57c3a4bbf31eb4eb7dfb` |
| Native recipient tool | `7a7603c0019cbb9aee42db53fc1c47e05c917c42692a6b71933e3dd9c4c52a03` | `8fb00532177a5caee407d1a886f5172a6cf6e78c92afbe73b0882790b22ea148` |

The app folder and private seeded Cargo home were ready at 20:02:14 UTC.
The first canonical build completed by 20:06:16. Diagnosis and successful
baseline replay finished at 20:11:20, about nine minutes after setup.
The day-two slice took 119 seconds of elapsed time with warm inputs. The
passing canonical builds took 23.26 and 22.72 seconds. Installed runs,
including the local server startup, took 5.16 and 5.11 seconds.

The final ignored app is under `playground/xx7/`. From the root, use the
lane's private cache and append a fresh output directory for each replay.
The runner imports the generated client and the maintained PocketIC helpers.
It checks both the host and installed results in one local run.

```sh
app="$PWD/playground/xx7"
lane="$PWD/tmp/ai-app-trials-wave-2/xx7"
snapshot="$PWD/tmp/ai-app-trials-wave-2/source"
run="$(mktemp -d "$lane/replay.XXXXXX")"
export CARGO_HOME="$lane/cargo-home" CARGO_TARGET_DIR="$lane/target" TMPDIR="$lane/temp"
source "$snapshot/tools/env.sh"
cargo build --locked --offline --manifest-path "$app/recipient-check/Cargo.toml"
python3 "$snapshot/cdk-rsx/tools/build-app.py" --manifest-path "$app/Cargo.toml" \
  --package sealed-procurement-inbox --out-dir "$run/artifacts" --name inbox --offline --locked
EXPECT_MY_RECEIPT=1 env -u RRT_PIC_SERVER_URL -u LD_LIBRARY_PATH -u LD_PRELOAD \
  node "$app/verify-inbox.mjs" "$PWD" "$run/artifacts/inbox" \
  "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/debug/sealed-quote-client" \
  "$PWD/tmp/pr-benchmark-server-download/pocket-ic" "$run/pic-state" "$run/result.json"
```
