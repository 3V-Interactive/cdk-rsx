# Fixed stable record access and publication

Base `56e23fba`. Independent workspace candidate `53d95fb0`; projected access
and slice primitives `44b4c199`. This lane changes the shared stable codec,
derive, Store stable guards and collection Edit publication. It does not change
Queue algorithms, RRts byte carriers or Takt business/state code. Native
retained collections are unchanged.

## Research and selected design

The integrated stable Heavy16 result is 1,132,909,046,630 instructions / 179
rounds, compared with retained 105,261,812,195 / 49. Those are historical
qualified controls, not measurements of these candidates. The existing
`read_with` primitive already avoids a separate output read buffer. Record
guards still allocated a new initialized Vec, encoded every field and published
the complete record at drop. Nested row edits could republish an enclosing
descriptor despite leaving that descriptor's root/count unchanged.

A mutable-dereference dirty bit cannot distinguish a descriptor-only field
access from an actual descriptor change. Comparing encoded records or keeping
decoded authoritative caches would replace the problem with another generic
diff/cache mechanism. These candidates instead reduce the encoding workspace
cost directly and let the caller select a complete statically known field.

`53d95fb0` adds `with_encoded`: fixed codecs up to 4 KiB use initialized bounded
stack workspace; larger codecs use one exact-size transient Vec. The callback
is synchronous and the buffer does not survive it. Store constructors, Store
Write and collection Edit use the helper. The existing `write_value` primitive
also uses it, automatically covering selected Map row replacement and Shared
count writes. Every necessary byte is still encoded and published. There is no
write skipping, identity comparison, cache, journal or changed byte layout.

`44b4c199` makes named-struct Codec derive emit `Record::FIELDS` with typed
`Field<Record, Value>` spans. The field order and complete field codec are the
same code-generation inputs as encode/decode. Field visibility is preserved;
an enum has no unconditional field spans. Nested record spans compose through
`then` or chained `field` calls. The only manual token constructor is unsafe
trusted codec infrastructure; derived offsets and bounds are const evaluated.

The application API is
`memory.field(RuntimeState::FIELDS.metrics).write()?`. A projected Store guard
holds the original native `DataMut<Record<Whole>>`, the selected field value and
its offset. It does not decode a parent snapshot, so no later parent drop can
overwrite the selected publication. Whole-module borrowing remains exclusive.
Reads and writes are ordinary Storage operations with the existing current
generation, extent and context checks. A field token is not a live allocation
view or a cached liveness proof. No ContextLoan is repurposed to justify raw
unchecked storage. Whole-record guards retain their complete publication path.

Selecting an owning field grants the same access as the existing owner-private
whole record. Replacing it still explicitly transfers or retires the displaced
value. Field projection neither automatically shares an owner nor silently
disposes one. No new persistent ownership metadata is introduced.

The supporting slice primitives requested by the byte-carrier lane are also in
`44b4c199`: generic `Codec::decode_slice` checks complete nonzero-size elements
and applies the element codec; `Codec::with_encoded_slice` lends one complete
encoding. The u8 implementations use one bulk decode copy and direct input
lending for encode. They do not change element bytes or generate owning edges.

## Native evidence

All commands export the exclusive target and temp directory before sourcing
the pinned compiler environment:

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/ver1/target
export TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/stable-round3/records/tmp
source ver1/tools/env.sh
cargo test --manifest-path ver1/Cargo.toml --locked --offline \
  -p cdk-rsx-stable -p cdk-rsx-store -p cdk-rsx-collections
cargo test --manifest-path ver1/Cargo.toml --locked --offline \
  -p cdk-rsx-store --doc
cargo test --manifest-path rrts/Cargo.toml --locked --offline \
  --workspace --message-format=short
```

The environment enables checksum freshness and content fingerprints. Shared
outputs remain outside the worktree in `rrt/tmp/stable-round3/records/`.

The final SDK screen passes 93 native tests and 29 distinct doctests.
`workspace-native.log` records the independent
workspace candidate. `projection-native-final.log` records Stable, Store and
Collections at `44b4c199`, and `projection-doc-final.log` adds the query-write
compile rejection after its documentation test was added. Focused evidence:

- Encoding sizes 0, 8 and 4,096 bytes makes zero transient heap allocations;
  size 4,097 makes exactly one. Nested workspaces do not alias, result/errors
  propagate, and real `write_value` preserves neighboring bytes and rejects
  stale/out-of-bounds blocks.
- A projected nested u64 update writes exactly 8 bytes of a 41-byte parent
  record. No unrelated field is decoded or encoded. A later complete read
  observes the new counter and unchanged prefix/owned suffix.
- The selected writer excludes whole-record reads and other field reads and
  writes until it drops. Query projections cannot obtain a writer.
- Replacing the selected owned byte field explicitly retires the original
  allocation once; final module disposal retires the replacement once.
- Derived spans follow positional order despite native padding and compose
  through generic nested records. Private fields, enum fields and tokens from
  a different record are rejected at compile time.
- Bulk scalar/byte slices preserve exact bytes; generic decoders reject
  partial/invalid records, byte encode borrows the original input without an
  allocation and nonempty byte decode allocates exactly once.

The complete RRts native workspace passes 165 tests and five doctests, recorded
in `rrts-native.log`.
Actual IC lifecycle and full-workload qualification belong to the root lane;
this lane has not built Wasm or claimed an IC performance result.

## Expected impact and limits

The workspace candidate removes transient allocation/free and associated
initialization/bookkeeping from ordinary fixed-record publication, including
existing Map replacement. Stable read/write API calls and required payload
bytes are unchanged. Instruction benefit must be established by the root's
separate matched Heavy16 run; native allocation counts are not an IC speedup.

Field projection can reduce codec work and stable payload publication where
callers update a narrow scalar/subrecord. The Takt identity lane is adopting
metrics/counts projections. The SDK API alone does not move an existing call
away from whole-record access. Projecting a Map descriptor still publishes that
descriptor; this implementation makes no claim to detect unchanged descriptors
after nested row edits.

Stack workspace costs transient heap/stack touching, and a 4 KiB bound is an
implementation choice requiring IC measurement. Narrow offset reads still obey
the arena's existing prefix/header read geometry; fewer requested bytes do not
prove fewer source mapping charges. There are no standalone header reads added
by the field API. Collection geometry and first-touch metering can change the
net result. No full Heavy16 improvement, throughput gain or stable/retained
parity is claimed here.

Source policies include the changed codec, derive and Store/collection files,
so rooted admission pins these implementations. Positional field bytes are
unchanged, but this is not an upgrade claim from a different compiled policy.
Selected candidates still require actual same-artifact KEEP, forgotten-guard
rejection and whole-image trap rollback qualification, plus matched complete
Heavy16 results. No compatibility readers or prototype migrations were added.

The IC review of both source commits found no source-level lifecycle blocker:
offsets follow the exact compiled codec, projected writes keep the original
module borrow, every byte access keeps arena validation and byte specialization
uses no transmute. It separately retained stack/page metering and actual
candidate KEEP/late-trap qualification as open measurement gates.

The compact native log SHA-256 receipts are:

| Log | SHA-256 |
| --- | --- |
| `workspace-native.log` | `46d81c5804f5955d033871ca7f0eb75420e6dfa0e818be343236c97415e51554` |
| `projection-native-final.log` | `60214d78408ca6a6ca633b75994f9589789685ab26c6102e8b8a8aa32da851ae` |
| `projection-doc-final.log` | `f0c4c1b8069d6a743b3cd96e5228c856eef2c01f1441e644a9244f81232a554d` |
| `rrts-native.log` | `92343aa3b828c58f332c51f67c88ff4c1cd6d2eea995a40d6d29f7a1b3486bcd` |
