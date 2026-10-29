# Reader and source dispatch lane

The isolated SDK worktree is `../sdk-dispatch`, created and verified at SDK
`58fe22f45e3189ea374ddfc012c5b5a9fd701965`. Main SDK was not edited. This lane
ran no Cargo invocation or compiler build; root owns the shared warm target.
Pinned rustfmt and `git diff --check` passed for the source candidates. Native,
Wasm code generation and complete Heavy16 outcomes remain pending with root.

The parent-provided matched baseline is Wire 93,843,009,985 instructions,
47,376,480,000 heap fees; best Tripwire 95,985,080,127 instructions,
49,928,560,000 heap fees. Exact work, latency and memory are unchanged. These
numbers are parent qualification context, not a measurement produced by this
lane. The exact inspected ordinary baseline guest is
`6807abf0d6ba2693eee07513e985e86b1c3927e66dbb39bc0346f21ab06d4f83`.

## Rejected admission-only hypotheses

`cb0a5a44f6ee56c038bec1cc8820dc4a434d1452` added generated scalar-word schema
comparisons. `fccc47bb70d2275e194a49c962493f128fd91cc3` additionally kept concrete
Source types through header admission with a borrowed reference forwarding
adapter. Both remain preserved in `rejected-header-candidates.patch`; neither
is a dependency of the explicit-slice candidate.

The current baseline disassembly defeats the proposed ACK benefit:

- Function 3226 `decode_ack` already directly calls
  `SliceSource::copy_range` for the prefix at `0x1a0db7` and suffix at
  `0x1a0e14`. No trait-object read is needed for either header copy.
- Its schema is already two `i64.const` words at `0x1a0de4` and `0x1a0df5`,
  compared through XOR/OR. The admission helper would add calls without
  removing a schema-constant page read on this path.
- The observed Source-vtable site at `0x1a0eca` loads slot 40 and then performs
  an indirect call. It is the subsequent selected `prefixes.read_into` copy.
  Keeping only the header concrete does not reach that site.
- The `start`, `reactor_receive` and `reactor_turn` entry headers also use
  direct `CurrentSource::copy_range` calls and inline `v128.const` schema
  comparisons, not pooled schema loads. Their old array comparison does not
  itself establish another read-only-page fee.

`evidence/baseline-codegen.json` and
`evidence/baseline-admission-codegen.json` bind freshly extracted official WABT
disassembly to the exact installed Wasm hash, official tool/version/hash and
symbol-map hash. They are ordinary code-generation evidence, not a profile.
The scripts preserve complete selected function bodies without interpreting
raw Wasm bytes.

## Explicit slice candidate

SDK `241e5a214847fe1dca5639ec35c9b7d7e9f1abdc`, directly based on SDK 58fe22f,
provides:

- An internal `SourceRef::Slice(&[u8]) | Custom(&dyn Source)` carrier.
- Generated `Message::with_slice(bytes, limit, consume)`, using the same
  prefix/schema/header admission and higher-ranked callback boundary.
- `BytesView::as_slice()`, returning the checked original range only for that
  explicit Slice backing. Custom and IC sources return `None` without a
  payload copy or additional Source call. Existing payload-copy methods remain
  explicit and keep their bounds and exact initialized-destination checks.
- Four focused tests for original backing pointers, checked child spans,
  custom/default owned reads, malformed admission/descriptors, and nested
  explicit borrowed messages; a compile-fail example rejects escaping borrowed
  payload bytes.

`ack-with-slice.patch` is a concrete companion application change against the
best RRT source: open its existing ACK bytes with `with_slice`, then parse
`prefixes.as_slice()` instead of copying them into 27 bytes of scratch. It
changes no saved bytes, route, schema, accepted ordering or acknowledgement
semantics. Apply it only with the SDK explicit-slice candidate. The SDK change
alone does not select this route for applications.

This design has no automatic cache, dynamic registry, global epoch, old format
reader, fallback decoder or new unsafe block. The schema constant is unchanged.
Custom Source default initialization and hostile returned-span checks keep
their current behavior. Public generated message, Request and field-view type
parameters are unchanged. The internal tagged source carrier can enlarge
transient request/view storage; exact compiled layout and full workload costs
must decide whether the choice is useful.

Removing the selected payload vtable load does not prove that its read-only
region disappears from the charged set. The baseline ACK profile also executes
the scheduler wake-vtable path in the same region, and Store has another
read-only dynamic-vtable site. Preserve complete fee accounting and compare
actual compiled page sets and full matched work.

## Handoff checks

Root or the leased build owner should run the pinned, locked offline tests for
`cdk-rsx-tripwire` and `cdk-rsx-tripwire-derive`, including doctests. Then test
RRT Reactor's Tripwire acknowledgement roundtrip/trailing-byte cases with the
companion patch, inspect exact ordinary Wasm `decode_ack`, and perform matched
bounded/full qualification if code generation establishes the intended path.
No runtime saving is asserted by this lane.
