# Bytes/text origins on final623 — source checkpoint

This isolated candidate applies the bytes/text origin mechanism from2672a433
and its clarified unsafe mutation contract34e2fa05 to623f8d6b. It does not adopt
a performance result from that earlier selected8b native screen.

Store and Codec patches apply cleanly. The only manual source adaptation places
`lower_owned` and origin capture in a separate `impl ByteSlot<N,TEXT>` for the
default32 policy. Final623's generic `ByteSlot<N,TEXT,INLINE>` implementation,
including the direct body256 API, its validation, writer, ABI, graph and visitors,
is unchanged. Builtin BoundedBytes/String still select the default40-byte slot.
NativeSlice, vector/natural lowering and Reactor/Takt code remain final623.

Three production files change: Store `storage.rs`, `codec.rs` and
`retained/dynamic.rs`. The constructor/migration adapter check is test-only in
`module/migration.rs`; `tests/native_origins.rs` is the unchanged eleven-test
fixture. The optional opaque stamp is forwarded only by actual Read/Write.
Raw NativeBytes mutation must publish its resource revision even when observers
are detached/deep-cloned owned snapshots carrying private hints. No global
invalidation, payload revision, persistent field or codec/ABI change is added.

Focused tests and independent review are pending at this source checkpoint.
No SDK/IC or heavy build is performed by this source composition.
