# Independent Bloom benchmark oracle

The benchmark host uses a dense occupied-bit model, without importing collection
algorithms, Store metadata, page allocation or persistent directory traversal.
`generate.py` independently builds known results from the pinned upstream
[XXH64 C implementation](https://github.com/Cyan4973/xxHash/blob/v0.8.3/xxhash.h)
and a Python set of occupied bit positions. It downloads the exact hashed header,
builds one small temporary helper under `ver1/tmp`, and removes it afterwards.

The block/lane mapping uses the eight salts and 256-bit blocks described in the
[Parquet split-block Bloom specification](https://parquet.apache.org/docs/file-format/bloomfilter/).
RSX additionally applies its explicit seed/avalanche mapping before selecting the
block. This oracle models that declared mapping; it does not claim Parquet file
format compatibility. Its set representation is independent of the production
40-byte epoch blocks, sparse pages and radix directory.

The recorded values qualify the oracle, not production performance. At configured
capacities 100 / 10,000 / 100,000 with integers `0..capacity` inserted and the next
4,096 integers queried, the independent model predicts 12 / 15 / 26 positives.
Actual canister outputs must still be checked against it. These are one fixed
key trace, not an advertised false-positive probability or universal guarantee.
Occupancy is exact occupied bits; no count is interpreted as item cardinality.

`bloom-reference.json` records the header and helper hashes, exact occupancy,
positive query keys, and C-generated integer-hash vectors. The ordinary host
oracle in `bench/runner/src/api_cases/bloom_model.rs` has regression checks for
these independently generated vectors and values.
