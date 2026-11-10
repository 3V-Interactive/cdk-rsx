# Tripwire upload into final storage

Compare two separately built `wire` and `tripwire` images on the same SDK source.
The root owns one private Nyxus child and one private Hylix child, each storing
`Map<u64, payload>`. Nyxus payloads are retained `Vec<u8>`; Hylix payloads are
immutable `Blob`. There is one correctly registered Hylix provider.

`upload_nyxus` and `upload_hylix` accept `{request_id:u64,user_id:u64,body:bytes}`
and return `{accepted:bool,request_id:u64,len:u64}`. Reject user zero before
payload selection or storage mutation. Successful uploads replace one ID and
dispose its former payload. Uploads compute no checksum or verification scan.
Wire uses ordinary typed byte-adapted endpoints. Tripwire uses generated lazy
requests and a generated fixed reply. Its request fixed area is the two scalar
IDs; the body is the exact remaining message bytes, without framing metadata.

Nyxus Wire moves its decoded transient bytes into a newly allocated retained
vector. Tripwire reads directly into its final Nyxus allocation using
`body.read_in(Nyxus)` and `nyxus::Vec::from_std`, without relabeling allocators or
using a copying shared-slice wrapper. Both Hylix paths use the same new
`Blob::from_reader` constructor and 4 KiB scratch. Wire fills chunks from its
owned decoded vector; Tripwire fills them from the original IC request.
Hylix's existing working-set cache remains part of the measured engine cost.

Sizes are 32, 4096, 32768, 262144 and 1048576 bytes. Perform one excluded startup
upload per codec at ID 999, then delete it before capture. For each engine/size,
remove the prior ID outside measurement, record one first-insert update per codec,
then eight replacement updates. Rotate codec order. Body byte i is
`(i*17 + (i>>8)*29 + 3 + seed) modulo 256`, with seed
`engine_index*37 + size_index*11 + repetition` modulo 256; first-insert repetition
is zero and replacement repetitions are 1 through 8. IDs are 7 and users are 42.
There are 180 measured uploads and two excluded startup uploads. First-insert
means the ID is absent; provider, allocator and codec history may already be warm.

Record complete replicated instructions, access/dirty page fees, cycle debit,
request/reply bytes and exact source/artifact/trace receipts. Verify every stored
byte outside each measured update through bounded `read_nyxus`/`read_hylix`
queries. Observer queries and deletions never enter update measurements. Preserve
all discarded attempt work; do not substitute a body counter for complete fees.

After the measured cohorts, upgrade each canister with the same exact candidate
and KEEP, then verify both stored payloads. Dedicated `upload_*_trap` methods
perform a real replacement, finish its Store frame, then trap; verify the prior
bytes survive. This is same-candidate lifecycle and rollback evidence, without
a historical migration or cross-codec compatibility claim. All request caps are
2 MiB. No Candid image, alternate allocator or SDK storage-engine policy change.
