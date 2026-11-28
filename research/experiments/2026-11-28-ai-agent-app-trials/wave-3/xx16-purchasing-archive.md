# Public purchasing archive

The app lets a municipal purchasing officer publish awards and move old
records off the office canister. A separate indexer translates validated
history into paged public search results. The CLI exposes publishing,
archiving, scanning, checkpoint inspection, restart, and search. Its fixture
uses seven synthetic awards separated by a partial replay and restart.

## Data and call boundaries

One canonical wasm64 image selects three roles at installation. Each role
has a separate local canister principal and typed Store root. The office
attaches a Rechain runtime and its archive coordinator. The archive attaches
a source-bound archive Store and allows appends only from that office. The
indexer attaches the SDK Reader and an owner-private Nyxus search projection.
All three pin the same genesis and award contract. The office assigns
one-based public IDs from Rechain block positions.

The coordinator prepares a prefix in a synchronous frame and saves the
outgoing bytes. One physical call runs under a shared Reactor permit. A
fresh frame validates the acknowledgement before releasing source records.
The Reader starts a bounded poll, follows the two configured source and
archive principals, and validates each archived response. A separate write
frame projects the acknowledged prefix and advances the Reader checkpoint.
All physical calls release their permits before applying their result. The
operator can resume either scan or archive in batches of at most four.
Public search exposes a 20-row limit and has independent transport and
business bounds.

The ordinary image supports `demo` and user-driven `shell`. A separate
acceptance build exposes an operator-controlled archive fault that changes one
returned payload. The same-artifact local restart is a drained KEEP exercise.
It rebinds transient services with the original Reader, index, and client.

## Installed acceptance

The generated IC Wire 0.34.0 client installed three canisters on the pinned
PocketIC server. The office and indexer rejected unauthorized mutations,
the office rejected a zero-cent award, and the archive rejected a direct
append by an anonymous caller. The empty index returned no rows.

After five awards, the office moved blocks 0–2. Its next public response
returned live block 3 and an actual `get_blocks` redirect with the archive
principal and range `[0,3)`. The peer independently returned all three
blocks. The indexer fetched four records across those two canisters and
committed only the first. The accepted row, next block 1, prefix hash, and
absence of active permits matched before and after the drained KEEP
operation. Changing one archived payload produced `InvalidRecord`. The
saved checkpoint and the row were unchanged after that rejected poll.

With two further awards published, the next poll called only the retained
archive route and accepted positions 1 and 2. The following poll called
only the office and accepted positions 3–6. A final poll accepted zero.
An independent JavaScript fixture compared all award field values and IDs
across paginated results. The mixed-case `Roads`/`BRIDGE` search matched
awards 1 and 6, an unknown department matched none, and a 21-row page was
rejected. The final checkpoint showed seven projected rows and zero active
permits. The client separately verified the PocketIC subnet certificate
signature, reconstructed the Merkle witness against its `certified_data`,
and matched the witnessed index and hash to the Reader's terminal record.

The first installed attempt expected four records immediately after the
restart. The actual two-record resume follows the deliberately retained
archive route and exhausts its known range before returning to the source.
Adding actual per-principal call counts to the operator scan response made
the behavior visible and allowed the acceptance test to check each route.

The shell separately published a new award, archived and indexed it, reopened
the indexer, and returned the `$1,120.00` award through anonymous search.
Piping those commands exposed a readline prompt after EOF while an async call
was completing. The shell now prompts only while an interactive terminal
remains open, so the same commands can be replayed from a pipe.

## Reproduction and source identity

The ignored app directory is `playground/xx16`. After preparing its private
registry, frozen SDK and pinned local server as described in the app README,
run `./playground/xx16/run.sh check` for the installed acceptance exercise,
`./playground/xx16/run.sh demo` for the ordinary image, or
`./playground/xx16/run.sh shell` to publish and search your own awards. The
runner builds into a fresh result directory and checks generated artifacts
and source hashes before starting its owned PocketIC session. The office,
archive, and indexer all run on its local single subnet.

- Unified repository commit `e8ded839b67ce285dc837eb28a861ed06224258a`.
- Frozen SDK Git tree `4e57e20a9d4fb39c1e093f8a89cae4acbc97a184`.
- Rust `nightly-2026-10-15`, compiler commit `7df81381d027710708209f36b98d11b1c88f8d2e`, canonical `wasm64-unknown-unknown` typed-root profile, Node `v24.22.3`.
- PocketIC `16.1.0`, executable SHA-256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
- The canonical manifests capture 1,589 SDK files and 15 app files. SHA-256 over records sorted by root-relative path, each formatted as `sha256 bytes path` followed by a newline, is `181e23cdc9bd4be0abb1aff532e57f29864485cf81ec5ab8491bf8a1fe97d303` for the SDK and `e18d105fb86fb607a4c279ea611203830cddbe9c286e6f74d0391d80d4229912` for the app.

| Artifact | Acceptance SHA-256 | Ordinary image SHA-256 |
|---|---|---|
| Prepared Wasm | `0dbd78e77878d3c782379a8ef93c6caa001f618fd8848be9e391bcf1aa426445` | `cc39546f4359a2d60b745394f40ea6137ba4aa63d68d7885a8cff9b14760d685` |
| Typed-root manifest | `7be04dcc32839dcd7d1b3793ccd12cb18008df1c6d1ba872c66758edbf170ef1` | `df50790b85c17a5501198d4ec34f6cf0a1f352045684c1b645f67a344b3c3ed3` |
| Wire descriptor | `d5e30b2baeb967767e161688c476554b3323d493776a144e5c34316ab8b3aa9c` | `5384c0c1ef5f314bde018f8e0ef56be4a78f606adf939057a88672cd8b93ec18` |
| Generated TypeScript client | `5c78aa4293b806349385a25b59c21d92440ff1fc8ae4db463aecd79a80561da9` | `0b97fbb26105f7b80f6964ebede715ccef39d898afa07e9fecd6df5534ff8264` |

## Skill feedback

The creation skill's Quickstart link gave the typed deployment and standalone
package shell. The older Basic Rechain example opens a bare lifecycle and
supplies a separate native admission export. A partial copy can compile both
targets and still reach preparation with a missing
`__cdk_rsx_memory_abi_admit`. Using the typed root generates that hook and the
retained catalog. The source shows that a root service certificate also
applies to `Rc<T>`, which lets the async host take an owned service reference
and keep borrowed Store scopes entirely synchronous. Pointing Rechain authors
to both the typed Quickstart root and the focused Rechain scheduler wiring
would make that distinction easier to discover.
[Creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md) ·
[Basic Rechain startup](../../../../tests/canisters/rrt-rechain-basic/README.md) ·
[Quickstart shape](../../../../tests/canisters/quickstart/README.md)

The Rechain archive and Reader native tests are the shortest references for
the prefix, destination, capacity, and parent-hash contracts. The similarly
named Reactor reader-upgrade fixture exercises another component. The
separation matters when deciding where application rows and a checkpoint
belong, and when restarting a local app. The evolution skill's drained
restore checklist fit this same-image exercise. The native archive Store
binding requires the pinned limits as well as the source, genesis, and chain
read hook. A skill example covering callback allowlists, Reactor permit
ownership and a resume through the persisted archive route would give agents
one path from the native tests to a real installed caller.
[Reader tests](../../../../cdk-rsx/crates/cdk-rsx-rechain/src/reader/tests.rs) ·
[Archive tests](../../../../cdk-rsx/crates/cdk-rsx-rechain/src/archive/tests.rs) ·
[Evolution skill](../../../../.agents/skills/cdk-rsx-app-evolution/SKILL.md)
