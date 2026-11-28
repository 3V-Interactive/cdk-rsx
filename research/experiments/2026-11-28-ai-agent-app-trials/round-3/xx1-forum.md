# Round three forum counter contracts and Wire request limits

Reused the [round-two forum](../round-2/xx1-forum.md), its flat Nyxus maps and
its generated-client PocketIC driver in ignored `playground/xx1-round3/`.
The board owner stores topics and replies under one named attachment.
The root now declares that attachment using `module_memory!`, as in Quickstart.
The board's `memory/v1.rs` owns the private next-thread and next-reply fields,
their initial IDs, checked advancement, and the append-only reply-count rule.
Business code calls those operations. An exhausted ID returns a refusal before
mutation and never wraps. The V1/V2 pair shares this frozen board definition.
This trial freshly installs the new V1, populates it, and upgrades to the new
V2 in the same physical roots. Its admission evidence applies to that pair.
[Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md) ·
[Quickstart named child](../../../../tests/canisters/quickstart/src/root/memory/v1.rs)

The new app declares `ic-wire = "=0.34.0"` directly and uses
`#[derive(ic_wire::Wire)]` for handwritten evolving values. The fixed SDK DTO
for refusals stays inside `Fixed<Option<Refusal>>`. V2 adds only the optional
query request flag and optional reply count. Both releases apply the same new
endpoint request limits to posts and replies.
[Wire evolution](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md)

## Deriving and measuring the request budgets

The post byte cap is 2,124. It covers a 120-byte UTF-8 title with its one-byte
length, 2,000 bytes of body text with a two-byte length, and the sparse method
tuple's one-byte empty extension marker. The reply cap is 2,013. It reserves
up to ten Postcard varint bytes for a `u64` thread ID, the body with its length,
and the outer marker. Business validation applies the two per-field UTF-8
limits and refuses blank text. A request can violate a business length limit
while fitting the outer Wire cap.

The first native test used a guessed 16 KiB allocation allowance and 16 nodes.
It failed at `encode_payload(...).unwrap()` with `Limit(Allocation)` while
encoding all three maximum or over-cap fixtures. An initial attempt to probe
allocation in isolation held that low node setting and still failed even at
the SDK's default allocation budget. The corrected native probe fixed the byte
cap, held the other allowances at their SDK defaults, and measured each floor
independently using `encode_payload` and `decode_payload`. Each probe mirrors
the macro's sparse tuple of ordinary `Fixed` parameter slots.

| Maximum fixture | Encoded bytes | Encode allocation floor | Decode allocation floor | Encode and decode node floors |
| --- | ---: | ---: | ---: | --- |
| 120-byte title and 2,000-byte post body | 2,124 | 38,092 | 20,620 | 33 and 8 |
| Largest encoded `u64` and 2,000-byte reply body | 2,013 | 36,061 | 19,165 | 33 and 8 |

The published endpoint budgets use the exact byte caps, 48 KiB allocation,
64 visited nodes and depth eight. The three Rust tests passed with those
limits. The tests assert exact encoded lengths, decode the full payloads, and
verify that one extra encoded byte gives `Limit(Bytes)`. These figures are
native codec accounting thresholds for the tested shapes. The full end-to-end
call separately checks admission under wasm64.
[Wire limits](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values)

## Installed results

The final pair passed all six groups under the pinned PocketIC 16.1.0. The
driver verified 1,619 files per artifact and imported both generated clients
from their canonical build directories.

| Boundary | Verified behavior |
| --- | --- |
| Largest legal request | The 120-byte title and 2,000-byte multibyte body posted under the 2,124-byte cap. The 2,013-byte reply request with `u64::MAX` reached the business handler and returned `MissingThread`. An existing thread accepted a full-size body. |
| Business refusals | A 121-byte title with a short body, 2,001-byte body with a short title, and 2,001-byte reply with a small thread ID all fit their transport caps and returned `BadText`. |
| Outer byte cap | Actual structurally valid requests of 2,125 and 2,014 bytes reached the real canister and trapped with `raw request exceeds endpoint byte allowance`. The SDK reports this limit before argument copy. The next legal reply and thread received exactly the next IDs. |
| Populated KEEP and V1 client on V2 | The V1 client retained the exact known pagination fields and could still moderate and write. The V2 decoder found the present count on the same raw V2 reply whose V1 decoder skipped the field. |
| V2 client on V1 and V2 | A present option was accepted by a separate live V1. V2 decoded the missing reply field as absence. The V2 service respected explicit inclusion and omission. A truncated request failed admission. |
| Maximum reply page | The V2 service returned twenty 2,000-byte replies with the full-sized topic title and body. The continuation reached reply 21. |

The V1 canonical build took 79.5 seconds and emitted the first prepared binary
at 19:05:35 UTC. The V2 build took 26.3 seconds. The first generated-client call
completed in 6.075 seconds from host driver start. The final driver measured
11.088 seconds of host time. These timings describe this lane's execution.

The V1 build used Python hash seed 0 and V2 used seed 4 to exercise round two's
equal-length remapping case on the corrected builder. Both emitted the same
ordered flags and compiler class. The same physical SDK, app, Cargo home and
target roots were used for both builds. The installed upgrade therefore
confirms the aligned class for this new pair.
[Round-two remapping failure](../round-2/xx1-forum.md#first-pass-authoring-and-first-failure) ·
[Request byte admission](../../../../cdk-rsx/crates/cdk-rsx/src/wasm.rs)

### Source and artifact identities

- SDK snapshot commit `4c57b5943ff45130649d3e46429c7601939cbaa8`, tree
  `087b314d4f2d7a8b0a4a1b9f403a340497304803`. Wasm target
  `wasm64-unknown-unknown` with pinned nightly 2026-10-15,
  `rustc 1.101.0-nightly (7df81381d 2026-10-14)` and Node 24.22.3.
- V1 uses the default features and V2 uses `wire-v2`. The canonical
  1,599-file `board.source-before.json` SHA-256 for both is
  `e6493daf171d8bf8cc5016448b9f30dbaed439d519afcc854365a32ce9b093b4`.
  The matching raw compiler class is
  `d1cd69072c5fafa340f3b86d199c7477f734dc463ca35f8f8eb0e269ffe6bfc7`.
- The independent app lock selected one Wire runtime 0.34.0 and one derive
  0.34.0. Their published archive checksums match the SDK lock.
- PocketIC SHA-256
  `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`
  and host driver SHA-256
  `f44387cfb82d489599b24059895dbdbe160d1e37274d813e313f142dd16203da`.

| Artifact | V1 SHA-256 | V2 SHA-256 |
| --- | --- | --- |
| Installed Wasm | `2b39a25730d05ba96a9c6087fc9b4f7c81ec6336decebcd050b77eecb094bb01` | `54752e84b5843b6b2f40072f3009383cc881286dea1e9683f10f6690bf3000f2` |
| Wire descriptor | `f091c6125345d68105a50b1b67847ac27171d11eacfd2bbb7b3e6eeecc5bf8ed` | `eaeb6234af2ccac0a1e74d6210ab189f03368bf8a98340dd13c361918f8fc3b4` |
| Generated TypeScript | `aeaca9cec5cecbf2321fd8177f34f1c08dbea10980760acf702494a8e702c32b` | `9aa4f489231cf40854815b52be386bddb32c091e44a436fffba5fa10e5341f24` |

Full manifests and runtime companion identities are in the ignored lane
under `tmp/ai-app-trials-round3/xx1/`.

## Inputs for future skills

- For an endpoint with bounded fields, calculate the complete encoded size
  with the framing bytes, use lengths in UTF-8 bytes, and include the widest
  representable IDs. The tight transport bound and the domain bounds enforce
  different rules. Check an overlong field that still fits the transport.
- Test the maximum legal shape with actual Rust encode and decode. An
  allocation probe can fail because another dimension is too small. Change
  one budget at a time to find useful floors, then exercise the chosen
  combination in the installed canister.
- The real generated client itself rejects over-cap bytes. To verify canister
  ingress, use the release schema and official runtime to prepare one test
  request with a wider fixture allowance, then submit those bytes directly.
  Check the actual early cap diagnostic and the next write's identity.
- A saved counter's initial value, checked reuse policy, and derived count
  belong in its owning memory version. Export those operations to business
  code instead of exposing the raw next-ID field.
- Keep each V1 schema and generated module with its adapter and runtime.
  Decode a single V2 reply with both released readers to prove that an
  extension was present and the old reader kept the exact known fields.

## Replay

Run from the repository root with the pinned source snapshot, a populated
private Cargo home and the qualified `POCKET_IC_BIN`. Keep the two canonical
outputs under a fresh directory.

```sh
forum_lane="$PWD/tmp/ai-app-trials-round3/xx1"
forum_snapshot="$PWD/tmp/ai-app-trials-round3/source"
export CARGO_HOME="$forum_lane/cargo-home" CARGO_TARGET_DIR="$forum_lane/target"
export TMPDIR="$forum_lane/temp" CARGO_BUILD_JOBS=3
source "$forum_snapshot/tools/env.sh"
forum_app=playground/xx1-round3/canister/Cargo.toml
forum_run=$(mktemp -d "$forum_lane/replay.XXXXXX")
cargo fetch --manifest-path "$forum_app" --locked
cargo fetch --manifest-path "$forum_snapshot/cdk-rsx/Cargo.toml" --locked
cargo test --manifest-path "$forum_app" --all-features --offline --locked
cargo test --manifest-path "$forum_app" --all-features --offline --locked \
  tune_allocation_allowance -- --ignored --nocapture
env PYTHONHASHSEED=0 python3 "$forum_snapshot/cdk-rsx/tools/build-app.py" \
  --manifest-path "$forum_app" --name board --out-dir "$forum_run/v1" --offline --locked
env PYTHONHASHSEED=4 python3 "$forum_snapshot/cdk-rsx/tools/build-app.py" \
  --manifest-path "$forum_app" --features wire-v2 \
  --name board --out-dir "$forum_run/v2" --offline --locked
env -u RRT_PIC_SERVER_URL node playground/xx1-round3/check.mjs \
  "$forum_run/v1/board" "$forum_run/v2/board" "$POCKET_IC_BIN" "$forum_run/results"
```
