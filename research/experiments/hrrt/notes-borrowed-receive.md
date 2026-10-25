# Borrowed receive fields

Isolated candidate based on direct-Wire `1d7e3a02`, with selected upstream Candid
and `codec-locality`. Compare against its qualified184.975524092B control and
selected185.574923298B; the combined delta is not solely copy elimination.

Previously receive decoded owned byte Vecs and route Strings, then converted
accepted fields into separate Rc owners. A normal Request/Response also allocates
Rc<Origin> and Rc<SharedFrame>. Principal decoding already borrows bytes into its
fixed representation. The input diagnostic measured27,482,270 bytes/2,293 batches
(11,985-byte mean); it has no size histogram or maximum. No allocation count was
measured.

BatchRef borrows str/bytes from the raw argument and owns only transient metadata
vectors. The sole bounded decoder's lifetime is generalized; no second reader or
runtime reparse is added. Original wire IDs, field/variant order and bytes remain.
After the codec scope ends, only accepted frames construct existing immutable
owners: one direct Rc allocation/copy for route/body, one operation Vec copy into
its existing origin, plus current frame/origin owners. Body/route final Rc buffers
and Rc containers retain their prior System origin. Old operation Vecs could
escape codec scope into Rc<Origin>; new operation Vecs are made on System after
that scope. This changes possible codec-pool occupancy/lifetime too, rather than
isolating copy elimination. No raw borrow survives receive,
handler/reentry or await. Authorization, shape/size validation, per-prefix budget,
sequence/duplicate handling and publication points are unchanged.

All byte fields already used serde_bytes, so this does not switch a sequence to
a bulk-byte admission path. String→str and byte_buf→bytes preserve existing
node/depth visitation. Generic size-based allocation charges reflect the smaller
borrowed metadata types; constants are unchanged, effective metadata allowance
is deliberately different and covered by an exact boundary test.

Whole-packet ownership is deliberately absent: a tiny blocked frame or reply/
completion could otherwise retain a near1.9MB batch, including an unaccepted
suffix. Borrowed transient fields preserve current individual-owner lifetimes
without chunk policies or per-field retention bookkeeping. Producer native DTOs
remain useful for encoding; cfg(test) fixtures project them into the same receive
core. No old protocol reader or production owned-receive adapter remains.

Native gates: Reactor31 tests+2compile-fail, sharedWire10, coordination3 PASS;
Fourcans/Chat native checks PASS. Full locked/offline metadata resolves all/native/
wasm64 for SDK,RRT,HRRT and the standalone packer. Canonical build and matched
heavy16 ordinary/observer pass: 158.147941040B complete-entry instructions,
−14.5033% against directWire parent and −14.7795% against old selected; 54 rounds,
all work/certification complete and zero tails. Independent source/artifact/raw
audit passes. Most savings occur in public start, not receive, so allocation
placement/working-set effects and changed packing remain part of the result.
Do not add this percentage to optimized-Candid gains without a composed screen.
See [the heavy16 report](../rrt/hrrt-borrowed-receive-heavy16-2026-10-19.md)
for exact pins.
HRRT stays heap-only; upgrades remain unsupported.
