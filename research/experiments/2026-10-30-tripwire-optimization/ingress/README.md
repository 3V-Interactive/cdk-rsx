# Stack-backed ingress admission — 30 October 2026

Source candidate `1fb8676b` is based on factory `4287cf9c` and SDK
`74b4e6c93212dd927525aeb70a293509b557fb8d`. The proper independent factory
worktree is `/srv/shared/code/newstack/playground/tripwire-opt-20261030/ingress`;
its `cdk-rsx` is a real independent SDK worktree at the baseline revision. Both
Git roots were verified before edits. Only SDK compiler/dependency caches are
symlinked. SDK candidate `fa4477a` remains separate and unchanged.

The former ingress path allocated one owned magnitude for each of four Nats,
converted the owner's native receipt ID into another owned Nat, then allocated
the encoded reply. This experiment removes those transient owners. It introduces
one transient normalized `admissions::Input`, used by both current public Wire
and Tripwire entry paths; the original owner keeps all business rejection,
capacity, FIFO publication, receipt and driver rules.

The external `StartPacket` and `AdmissionPacket` declarations remain byte-for-byte
unchanged. Request parsing keeps workflow, run, job, left, right, child, units
and delay validation in the original order before entering admission. Canonical
Nat validation is exactly the existing predicate: an empty magnitude is zero,
and a nonempty magnitude must end in a nonzero byte. A magnitude of at most
eight bytes is copied into an initialized eight-byte stack array; a wider
magnitude requires only its final byte for this predicate and normalizes to
`None`. Wider canonical values remain valid protocol inputs and still receive
the owner's ordinary `Busy` result after every later field has been validated.
No external Nat domain, source/field bound, principal check or business limit is
narrowed. No request/source handle crosses a scope or await.

The owner already returns a `u64` receipt. The Tripwire path keeps that native
result and encodes it with the existing generated `AdmissionPacketArgs::encode_into`
into an owned ten-byte stack carrier with an exact length. Its existing
`AsRef<[u8]>` endpoint return path sends the selected prefix, including the
ordinary two-byte error reply. Public Wire DTOs remain unchanged. No SDK API,
runtime cache, persistent layout, workflow graph, replay identity or transport
format changes.

Six ingress tests compare full-domain normalization, source errors, admission
bounds, all seven workflows, first-error/source order and all reply widths and
problem tags against the frozen recipes. Two additional owner tests cover
out-of-domain values, ordinary owner rejection, the maximum admitted units
value and preservation of the next receipt after rejection. Existing FIFO,
pending capacity, seven-workflow recovery/history and producer golden tests are
retained. Pinned source formatting, diff checks and exact message-declaration
comparison passed before freezing. Independent source review passed the complete
Nat predicate, validation order, owner rejection and exact reply proof.

The [native gate](native-summary.json) passes 44 Tripwire, 18 Wire and three
shared codec tests (65 total). The 75-recipe frozen producer corpus, all seven
graphs and composed history/replay/root-rebind tests pass. One existing ignored
test prints the corpus for explicit review; the actual frozen comparison runs
and passes. Full locked/offline metadata resolves 41 local packages under the
proper independent root. All 1,026 checked RRT/SDK source and configuration
hashes remain unchanged, and both Git roots remain clean. No test failure or
source correction occurred during these gates; all logs are preserved. The
exclusive shared-target lease was released immediately afterward. Actual
canonical/Heavy16/recovery qualification remains with the parent.

Focused native commands, only while holding the parent's shared-target lease:

```sh
export CARGO_TARGET_DIR=/dev/shm/newstack-rrt-parity-20261027/target
export TMPDIR=/dev/shm/tripwire-opt-20261030-ingress-native
source /srv/shared/code/newstack/tools/env.sh
cargo metadata --manifest-path rrt/Cargo.toml --offline --locked --format-version=1
cargo test --manifest-path rrt/Cargo.toml -p rrt-fourcans-canister --features tripwire-workload --offline --locked
cargo test --manifest-path rrt/Cargo.toml -p rrt-fourcans-canister --offline --locked
cargo test --manifest-path rrt/Cargo.toml -p cdk-rsx-common --features tripwire-workload --offline --locked
```

The parent owns canonical builds and actual Heavy16 selection. A scalar
allocation reduction may leave charged regions shared with other live objects;
no page saving is claimed from this source proof. Inspect the exact installed
`start` path, compare Wasm size with the 3,644,159-byte control, and select only
after matched complete instructions, charged cycles, work, traffic, retries,
latency, memory and recovery checks. The unchanged control's 18,000 ingress
entries contain 12,896,160,000 included page instructions. One removed read-only
charged region per ingress would save 1,440,000,000 instructions under that
captured server's rules; this is conditional arithmetic, not a measurement.
