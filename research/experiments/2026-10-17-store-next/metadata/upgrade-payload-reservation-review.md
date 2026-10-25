# Bulk Map payload reservation: read-only peer review

Reviewed frozen follow-up `e506a8a39c6fa4435accf944437dae85a30bbc02` over
`ae4c0b2`. The builder SHA256 is
`35577d491dcf2b3f1479cb42bd1112c49e887171e7b82d19cbde2533623d11f1`.
The `source-reserved128.sha256` inventory hashes to
`982c4722c4c6764169fabefe0b6105e41910c9018fc544ea63e19012596ee99e`;
all 351 ver1-relative inputs were checked without edits or builds. The
coordinator saved this addendum from the metadata peer's review.

The actual target tuple `(u64, [u8; 2048])` has 2,064 canonical bytes from two
sized fields and `FIXED_SIZE = None`. Its 2,056-byte object layout does not
determine Map payload sizing. A 32-entry full payload uses 66,048 bytes and a
131,008-byte usable slab. A completed 16-entry left leaf uses 33,024 bytes;
tight construction chose 65,472 usable bytes and deferred growth until 31→32.
At 3,070 completed leaves the buddy allocation difference is 201,195,520 bytes.

The final private `save_leaf` helper reserves
`ceil(actual encoded value and reference-ledger bytes × leaf_cap / left count)`,
only for a full planned left leaf when the existing small-fixed full-leaf
reserve is absent. Partial prefixes and the final right leaf retain ordinary
demand sizing. Proportional scaling handles odd fanout: cap 7 / left 4 reserves
seven uniform records, rather than eight under the superseded doubling draft.
Eligibility includes canonical variable and reference-bearing records.

No correctness blocker was found. New slabs use the target Map identity and
payload allocation group. Indexed payload bytes and the leaf header are
initialized through unchanged `save_with_slab` before the prefix is committed.
Replaced slabs remain live while stored entries are gathered, then are freed
once; reused slabs retain existing ownership. Unused reserved bytes are never
indexed. Reservation does not add reference retains/releases. Existing task
order flushes the builder before saving the cursor/frame or validating
completion, and resume reads the saved right-leaf header/capacity. Failure
handling remains IC rollback, without a journal or compatibility branch.

Only `sorted_build.rs` changes. Ordinary get/put/remove/scan paths, Map
geometry/schema, Store allocation/ownership checks and persisted fields are
unchanged. Workspace remains one leaf plus the right branch spine; the added
pass counts existing payload lengths without gathering or decoding them a
second time. Native receipts `reserved128-build-tests.log` and
`reserved128-replay-tests.log` show six builder tests plus 31 replay/abort/alias
tests passing. Targeted tests cover 18 even-cap and 21 odd-cap populations in
both placements, reopen after bounded flushes, and all 16 gap inserts including
31→32.

Capacity matches ordinary construction for uniform encoded record sizes.
Heterogeneous records receive headroom inferred from the completed leaf; this
does not reproduce every historical full-leaf allocation. Future record sizes
can change that comparison. The follow-up gives back the tight policy's
201,195,520-byte allocation reduction for the uniform large fixture. Final live
allocation, backing capacities and performance require the new matched IC
receipts; this source review claims no speed or peak-memory result. The
original tight policy's measured regressions remain rejected evidence.

## Subsequent performance decision

The repeated IC gate rejected this candidate. Restoring the growth capacity did
not restore the complete instruction profile: four of sixty operation rows
increased by 3–8%, including retained 100-entry removal at +8.01%. These are real
costs even when changed page placement explains them. The coordinator selected
the clean streamed-source/ordinary-target-insertion follow-up for qualification.
This review establishes no performance approval for `e506a8a`.
