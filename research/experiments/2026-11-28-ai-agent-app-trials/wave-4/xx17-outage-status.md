# Riverlight Utilities outage status

A synthetic utility operator publishes and resolves outages from a local
console. Residents can open the verified status page and replay its public
history. A separate controller-only query returns the operator note. The
app lives in ignored `playground/xx17-wave4/`, with its demo data, launcher,
wire client runner and working notes.

## Authoring route

The lane started with the canonical app creation and evolution skills. It
used Quickstart for the typed root, Basic Rechain for attaching the history
and scheduler, and the maintained archive Reader fixture for a local-only
Reactor host. The composed HTTP guide supplied the one-root witness design.
The lane used these references before writing the app and did not need the
earlier outage app source.
[App creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md) ·
[App evolution skill](../../../../.agents/skills/cdk-rsx-app-evolution/SKILL.md) ·
[Typed Quickstart root](../../../../tests/canisters/quickstart/src/root/mod.rs) ·
[Basic Rechain](../../../../tests/canisters/rrt-rechain-basic/README.md) ·
[HTTP certification recipe](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/composed-http-certification.md)

The versioned Nyxus owner retains bounded incident rows with an internal
note. A Rechain record hook serializes a separate public event DTO. The
dispatch listener commits the board projection in the same update. The
certification branch is refreshed synchronously after a successful publish
or resolution and rebuilt from retained public state after startup. The
operator API and history use generated IC Wire. Only the fixed HTTP gateway
adapter uses Candid. Reactor drives local Rechain maintenance without
exposing peer routes.

The app started as a disposable prototype. The local KEEP test populates
one canister and upgrades it with its exact prepared image. The test proves
retained state and transient re-registration across that boundary.

## Installed behavior

The generated client installed and exercised a single canister on a
qualified local PocketIC 16.1.0. It verified the empty page, authorized
publish and resolve, denial of unauthorized writes and private note
reads, and business refusal of empty input and repeated resolution.
The controller could read the original note. The public Wire board, HTTP
page and Rechain event payload all omitted it. The page escaped the test
area `Harbour <East>`.

A native HTTP v2 verifier took the exact Candid exchange, expected canister,
PocketIC root key and simulated time. Independently the host verified
the Rechain certificate and reconstructed the signed witness. It hashed
each original body and header with BLAKE3, decoded the public event from
the generated descriptor, and matched the last hash and index to the signed
tip. Both verified paths resolved to the same certified root. A changed
body failed HTTP verification, and flipping a leaf in the structurally
valid Rechain witness failed root verification.

A populated KEEP preserved the exact page bytes, signed root, public
events and private note. A fresh publication after restore produced a new
root accepted by both verifiers. The day-two host change kept the verified
browser bridge alive beside the operator console. A separate shell session
served an empty board, accepted publish and resolve through generated Wire,
and showed both changes in the verified page on refresh. A supplied private
note did not appear in the browser response.

The final artifact passed all five installed check groups and a separate
verified HTML demo. Its full board returned 12 incidents in 1,447 bytes.
Six four-record pages covered all 24 recorded events, and the largest page
was 1,563 bytes. A request for five records returned the declared range
refusal. The host checked 1,626 build input and output entries before the
install.

## What the lane learned

- The standalone manifest needs the SDK patch for `ic-certification`
  3.2.0 so Rechain and the HTTP tree exchange the same Rust type. The recipe
  explains this. Only the independent verifier package used the stock
  registry type, with `ic-response-verification` 3.1.0 from the frozen
  offline seed and `ic-http-certification` 3.2.0.
- The first native check found two authoring errors. The typed root macro
  provides `read` and `with`. An example's `current()` is app-specific.
  The generated root already checks Store quiescence and destroys its
  transient root. The custom scheduler shutdown uses
  `RootKey::with(&APP, ...)`. The HTTP helper that returns a tree entry
  uses `Cow::Owned` for the path and certification, so those values survive
  the helper scope.
- An 8,192-node reply allowance served the small history. The full
  24-record page failed with `Wire reply rejected: wire nodes limit`, including
  a 32,768-node control. The app narrowed a history page to four records and
  retains the 24-record business history. The verifier now follows pages in
  index order and verifies their links against a single signed tip.

The most helpful small recipe additions would be a link to the local-only
Reactor wiring, a short note about owned tree entries returned by a helper,
and a bounded page example for full-history verification. The observed
refusals came from application authoring choices.

## Reproduction

Run `playground/xx17-wave4/run.sh test` for the installed checks in a fresh
owned local session. The `demo` command saves verified HTML. The `shell`
command opens the live verified loopback page for manual operation.

The first native check compiled from a private cache and exposed the
ownership and hook errors above. The warm corrected native check completed
in 1.62 seconds. The first canonical build took 251.8 seconds, including
a cold Wasm crypto dependency build. The final bounded-image canonical
build took 51.2 seconds on the same private target. The independent
verifier took 11.3 seconds to build on its own private target. These times
describe this run and omit cache setup and app authoring.

## Artifact identity

Unified source commit `8b85e4805fd95f3c2dc3541056ad33a5cd27ae6b`, SDK tree
`d405961cde695504e25d8d1e0618ddd37f13d886`. Rust was
`nightly-2026-10-15` at `7df81381d027710708209f36b98d11b1c88f8d2e`.
Node was `v24.22.3`. The target was `wasm64-unknown-unknown`, with no
canister Cargo features selected. The closure hashes count sorted
`sha256 bytes relative_path` records with a newline per record.

| Input or output | SHA-256 |
| --- | --- |
| SDK source closure, 1,596 files | `beefa05b080687c447e496d47fd42b7319c3a97f44d7fa646b0f3b67e45da472` |
| App source closure, 10 files | `38cde529fcc3845a1bd868e71194ab07ce690dc334c2fe03ea333b5ad6c28372` |
| Prepared Wasm | `14ac2ff66000ba3f2d4cdc7d4136047c360e8307a14e0abf4155e2e6c4bb688d` |
| Build receipt | `cf6e04f8cb2992c15fdd49f29684b3531c5d1cd1d535f48e4a9b696fd7dfebaf` |
| Wire descriptor | `e107b58048531b9d9d9aae169ff96ca0f97d24ea13fe0b3af331ff74eaa604c4` |
| Generated TypeScript client | `65d2061ce40febc369076e1b8ca13962771222e50dd5f583a7551135c0fcec17` |
| Generated Wire runtime | `c012f285a3daee89150ac2eeed797698c55419b79aef653cbd2eb9ba24a4a4b0` |
| Generated Wire codec | `a2b46dfb80c97347f131c25634f449ed215224c11b033622ce15baf379bb490a` |
| Independent HTTP verifier | `53cf96f9928b73ae74ec6937c89f3753614b085273c09fe478f817ccd8dcdef1` |
| Independent verifier lock | `7cb189c285475288964c57789bf9ed977918d85c77203ba0908ff434739bb5f9` |
| Host runner | `586fc7c93db38bfac5280b26522ae86850379f7f9960113f2c1db6d544bc31b2` |
| PocketIC 16.1.0 executable | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
