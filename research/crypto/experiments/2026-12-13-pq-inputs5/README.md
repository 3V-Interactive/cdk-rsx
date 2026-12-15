# Repeating-key inputs for native leanVM workers

Each file has **13 distinct public test keys**. Row `i` uses key `i % 13`.
The last eight message bytes hold the file domain and row number as two
little-endian u32 values. Separate scheme tags, domains and signer numbers
determine the seeds. All keys and messages are synthetic and reproducible.
Signing is outside the prover timings.

The [leanXMSS generator](../../../../benches/crypto/cases/src/lean_xmss/repeating.rs)
authorizes exactly `0..=(count - 1 - k) / 13` for signer `k`. Row `i`
uses leaf `i / 13`. The two indices recover `i` uniquely, including in a
partial final round. The public parameter depends on the authorized range.
**Generate the entire file before taking a prefix.** For example, take
the first 1,500 rows from the 16,000-row screen to obtain three disjoint
500-row windows. Use domains 1–3 once each for sustained trials and domain
4 for overload. Replaying a saved signed row creates no new signature.

The [leanSPHINCS control](../../../../benches/crypto/cases/src/lean_sphincs/repeating.rs)
prepares each SDK key once. Upstream checked all public keys and signatures
and reproduced the first signature of every signer byte for byte.
Every record contains a 36-byte public key, a 36-byte message and a
signature. The fields repeat without framing every 1,966 bytes for
leanXMSS or 5,718 bytes for leanSPHINCS.

| File | Rows | Domain | SHA-256 |
| --- | ---: | ---: | --- |
| xmss-screen.bin | 16,000 | 0 | `1d762f7d37a1d5b5dc470a3568d48a9aecb1e70dcbf7c216e772eafb6134a1bc` |
| xmss-trial-1.bin | 540,000 | 1 | `9326fee21cec1404f955b3986b31f6400507c5a75b4aa21666d9a0062da34108` |
| xmss-trial-2.bin | 540,000 | 2 | `e075b303f6fb187dfe0d5e33b587df1317e59f2eb037a4c61b644eda74da5d14` |
| xmss-trial-3.bin | 540,000 | 3 | `4d885a519b0c09c430bcea76a898b841d0eb0acdee05d5b4d829434cf9b5dbf8` |
| xmss-overload.bin | 200,000 | 4 | `df199f60d79094c8a51177d172b788aa887308998bcb2edbaafd0299571fd939` |
| sphincs-screen.bin | 1,500 | 0 | `aaebd7d7b2134bca6b7cf1fa6bec8c7158690345b9fd2b5d369a55fc86637f05` |

## Reproduce

Run from the repository root with `LEANVM` pointing to a clean checkout at
`05d8a464e96ee79132fdfc3ca9323ea6b427f76f`. The default path uses CPU
signing. Set `search=(--cuda)` in Bash to use the optional NVIDIA search
with nvcc on PATH. If needed, set `CUDA_HOME` to the toolkit prefix and
make the driver library available to the loader.

```bash
set -euo pipefail
source tools/env.sh
out=$(mktemp -d "$TMPDIR/pq-inputs5.XXXXXXXX")
x=benches/crypto/cases/src/lean_xmss/generate.sh
s=benches/crypto/cases/src/lean_sphincs/generate.sh
search=()
for d in 0 1 2 3 4; do
    case "$d" in
        0) rows=16000; file=xmss-screen ;;
        4) rows=200000; file=xmss-overload ;;
        *) rows=540000; file=xmss-trial-$d ;;
    esac
    "$x" "$LEANVM" repeating "$rows" "$d" "${search[@]}" > "$out/$file.bin"
    "$x" "$LEANVM" check "$rows" "$d" < "$out/$file.bin"
done
"$s" "$LEANVM" repeating 1500 0 > "$out/sphincs-screen.bin"
sha256sum "$out"/*.bin
```

Only the repeating-key generator caches all Merkle levels, by setting
`CACHED_LEVEL` from 10 to 0 in a disposable upstream build. The default
CPU generator and the unmodified `--reference` path produced identical
bytes on a 53-row partial-round control in domain 5. The
[CUDA search](../../../../benches/crypto/cases/src/lean_xmss/search.cu)
partitions the counter space across threads, retaining the smallest
successful counter. The [host](../../../../benches/crypto/cases/src/lean_xmss/cuda_sign.rs)
checks the candidate with CPU Keccak, opens the chains, computes the path
and verifies the serialized signature. The screen used CPU signing.
CUDA-assisted generation of all 16,000 screen rows and the first 50,000
trial 1 rows matched CPU generation byte for byte. The trials and overload
used CUDA. The three trial files used the initial CUDA search. The
retained implementation uses atomic reads of the running minimum and
reproduced the entire CPU screen. It also generated the overload file.

The independent `check` pass rebuilt all 65 XMSS public keys from their
seeds with unmodified upstream code. It verified all 1,836,000 saved
signatures and checked every message, key, leaf index and file length.
It reproduced each signer's first signature on CPU. It rejected a wrong
domain, an altered key, message, leaf or path, a duplicated row, a truncated
file and a trailing byte. Across both schemes all 78 keys were distinct.
These checks cover generator inputs only. They establish no proving rate
or production key custody guarantees.

## Source scope

Harness and SDK base `8609de51f62194a95dd942ca7ee6b914d57503b6`,
pinned rustc `7df81381d027710708209f36b98d11b1c88f8d2e`, Linux x86-64,
Threadripper PRO 3975WX, RTX A4000 and nvcc 12.9.86. The SPHINCS host
build uses a temporary manifest and lockfile seeded from the SDK lock.

| Source | Git object |
| --- | --- |
| SDK Cargo.lock | `70ca4a7ae556db9d068df3e5aa2a8c64a955203f` |
| SDK lean-sphincs | `023e69afdb5b7e9fb41222bcf9b87a3695c179bc` |
| SDK hash | `c9762438bd9ec6df7e7dd350b43fe74798649861` |
| SDK vendor/blake3 | `8462d7b7347a587388064c40401053b13295ecb7` |
| Upstream keccak256 | `5cb777769aae4512045971c5e33461488c42a281` |
| Upstream lean_xmss | `144fb969bb2091111aec3d1315375df2d4029034` |
| Upstream lean_sphincs | `b6e9c58f28f1b04026ceed34e65c698b43535418` |
