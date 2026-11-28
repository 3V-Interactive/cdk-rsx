# Twenty-case protocol comparison contract

The build owner records the exact SDK revision and generated compact layouts.
This is a benchmark-only exception permitting Candid domain DTOs. Compare
Tripwire, the SDK's pinned IC Wire release, and SDK Candid 0.10.38 (optimized cache),
through the same SDK guards/executor/root and wasm64 compiler/preparation.

Build one package with exactly one of `tripwire`, `wire`, `candid` features,
plus an empty-feature control. Each codec image exposes the same 20 method names,
case01 through case20. All are updates. All request caps are 2 MiB. Roots are
empty and identical. No protocol extensions, fake universal operation enum,
callback/upgrade/RRT claims or extra public schema/metrics methods.

Candid uses a raw endpoint, bounded ordinary SDK copy, an owned decode helper
that drops the raw Vec before returning to business code, then cached normal
encode_one output. Wire uses ordinary typed endpoints and byte adapters.
Tripwire uses generated request handles and actual generated reply builders:
fixed replies encode_into a fixed stack array, variable replies use encode.
Use generated builders for fixed and variable replies. A compact scalar reply
contains only its little-endian scalar bytes.
Replies have equal logical data, although encoding and payload sizes differ.

## Shared logical types

Use shared model DTOs with cfg WireType/CandidType derives and Serde. Bodies and
blobs use efficient byte vectors (serde bytes), not element-by-element u8 codecs.
Ack={accepted:bool,id:u64,total:u64}; Stats={len:u64,checksum:u64,extra:u64};
ProfileOut={user_id:u64,flags:u8,name:String,bio_len:u64,checksum:u64};
Blob={data:Vec<u8>}. Request shapes are Scalar(u64), Transfer(from,to,amount,
nonce:u64), Hash(nonce:u64,digest:[u8;32]), Text(String), BlobReq(user_id,nonce:
u64,data:bytes), Triple(nonce:u64,first/middle/last:bytes), Profile(user_id:u64,
flags:u8,name:text,bio:text,avatar:bytes), Rows(nonce:u64,count:u32,rows:bytes).
Tripwire text/blob schema bounds below are fixed; request shapes may be shared
between endpoints. Host-native generated descriptors are the schema authority.
Tripwire represents Rows as `{nonce:u64,rows:List<Row,4096>}`. Its list count
replaces the old separate count scalar at the identical byte position. The
independent host recipe supplies typed row arguments for Tripwire and the same
packed bytes/count for Wire and Candid.

FNV-1a64 starts at 0xcbf29ce484222325 XOR nonce, wraps u64; text stats use nonce=0.
All response content is validated on the host, not only its length.
Body pattern at index i: (i*17 + (i>>8)*29 + 3 + seed) modulo 256.
Return blobs/text use seed=scalar input modulo256. Text is valid ASCII for generated
large replies. Input short/long text include UTF-8; long text exactly8192 bytes.
Inputs may vary numeric boundary values across repetitions; record seeds exactly.

| Method | Argument and selected work | Return |
| --- | --- | --- |
| case01 | u64 increment (wrapping) | u64 |
| case02 | Transfer; accepted iff amount>0 and from!=to; total=from+to+amount wrapping | Ack(accepted,nonce,total) |
| case03 | Hash; XOR each digest byte with corresponding cyclic nonce LE byte | [u8;32] |
| case04 | short UTF-8 <=64 bytes, read all | text echo |
| case05 | UTF-8 text8192 bytes, read/validate all | Stats(len,FNV,0) |
| case06 | BlobReq data32768 bytes, read all in4096 chunks | Stats(len,FNV^nonce,0) |
| case07 | BlobReq data1048576 bytes, read all in4096 chunks | Stats(len,FNV^nonce,0) |
| case08 | BlobReq data1048576; user_id=0 reject before payload | Ack(false,nonce,0) |
| case09 | BlobReq data1048576; read first256 bytes only | Stats(256,FNV^nonce,0) |
| case10 | Triple3x262144 bytes; read middle[131071..135167] only | Stats(4096,FNV^nonce,0) |
| case11 | Profile user42 flags1 name<=64 bio8192 avatar262144; read name/bio, skip avatar | ProfileOut, checksum FNV(name then bio), nonce=0 |
| case12 | same Profile flags128 rejected before any payload | Ack(false,user_id,0) |
| case13 | Rows512x32 bytes; iterate typed rows, sum amount field, FNV all bytes | Stats(byte_len,FNV^nonce,sum) |
| case14 | Rows4096x32 bytes; reject count>1024 before payload | Ack(false,nonce,0) |
| case15 | scalar seed | Blob32 bytes |
| case16 | scalar seed | text4096 ASCII bytes |
| case17 | scalar seed | Blob65536 bytes |
| case18 | scalar seed | Blob1048576 bytes |
| case19 | BlobReq data32768, read whole and return owned data | Blob32768 echo |
| case20 | BlobReq data262144, read whole and return owned data | Blob262144 echo |

Row = id:u64,amount:u64,sequence:u64,flags:u64, little endian. For row j,
id=j,amount=j*7+11,sequence=j+100,flags=j%4. Tripwire uses generated typed views
and a forward list iterator, without an owned decoded row array. Parent Args
encode typed children directly into the final destination. Valid request bytes
remain nonce8 + count4 +32N, exactly matching the original packed Tripwire shape.
Wire and Candid keep their packed-byte DTOs and complete logical work. Case13
now reads each Tripwire row header and feeds its four exact little-endian words
to FNV; it does not use the former 4096-byte chunks. Case14 admits the list's
count/stride metadata before rejecting count>1024, without reading row headers.
Malformed list caps/strides are rejected structurally. All Stats checksums use
FNV over the same selected bytes; '^nonce' above denotes initialization, not an extra final XOR.
Tripwire does not validate unused payload contents; use legitimate early business
rejection, without weakening the successful-path logical result.

## Measurement and size

One physical startup update per codec before tracing. Then one recorded initial
suite pass and eight recorded physical calls per case per codec. Label initial
pass honestly (not a globally cold codec/type: shared shapes/cache may be warm).
Steady case-major blocks contain eight consecutive calls to that API per codec, rotating codec order within repetitions; average/min/max complete replicated instructions,
page access/dirty fees, request/reply encoded lengths and semantic correctness.
No body counter comparison substituting for whole-call cost. Use native PocketIC
trace helpers, pinned server6a9a75ad..., short RAM state path, exact source/artifact
and raw trace receipts. Record first-pass and steady separately. Avoid caching
whole replies or identical-input verification. Exclude observer queries.

The optional `--row-matrix` schedule uses the same guest methods and three
codec images. One excluded scalar startup per codec precedes all recorded work:
twenty smoke methods once, then cases13/14 for counts 0, 1, 512, 1024 and 4096
and all nine nonce boundaries. For row j and nonce v,
salt = v XOR 0xd6e8feb86659fd93; id = salt+j; amount = (7j+11) XOR salt;
sequence = (j+100) XOR salt; flags = salt+(j modulo 4), all modulo 2^64.
Every word is supplied unchanged to the typed Tripwire list and the packed
Wire/Candid controls. Total wraps modulo 2^64. Case14 accepts counts through
1024 and rejects 4096 after structural admission. The matrix records 330 complete
physical updates, including page fees and actual cycle debit. It never
substitutes a body counter and makes no claim that typed per-row access is
cheaper than the packed 4096-byte control loop.

Report prepared and raw uncompressed Wasm sizes for each 20-endpoint image and
an otherwise identical empty control; code-section bytes if official parser/tool
is available. No mixed-codec image as the size comparison. No handwritten Wasm
parser. One Cargo/build/server owner (root), no nested agents, max5 active inclroot.

Size inspection requires the optional `--empty` artifact; instruction matrix
runs omit it. The default initial-suite/eight-steady schedule is unchanged.
