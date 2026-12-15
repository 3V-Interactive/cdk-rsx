// Optional host-only leanXMSS test input generator. Keccak-f[1600] round
// constants and rotations, with Keccak-256 padding supplied by the Rust host.
// No device code is linked into the prover, verifier or SDK.
#include <cuda/atomic>
#include <cuda_runtime.h>
#include <cstdint>
#include <cstdio>

using Word = unsigned long long;
static_assert(sizeof(Word) == 8);

__device__ __constant__ Word rc[24] = {
    0x0000000000000001ULL, 0x0000000000008082ULL,
    0x800000000000808aULL, 0x8000000080008000ULL,
    0x000000000000808bULL, 0x0000000080000001ULL,
    0x8000000080008081ULL, 0x8000000000008009ULL,
    0x000000000000008aULL, 0x0000000000000088ULL,
    0x0000000080008009ULL, 0x000000008000000aULL,
    0x000000008000808bULL, 0x800000000000008bULL,
    0x8000000000008089ULL, 0x8000000000008003ULL,
    0x8000000000008002ULL, 0x8000000000000080ULL,
    0x000000000000800aULL, 0x800000008000000aULL,
    0x8000000080008081ULL, 0x8000000000008080ULL,
    0x0000000080000001ULL, 0x8000000080008008ULL,
};

__device__ Word rotate(Word a, int n) {
    return n == 0 ? a : (a << n) | (a >> (64 - n));
}

__device__ Word swap_bytes(Word a) {
    return (Word(__byte_perm(uint32_t(a), 0, 0x0123)) << 32)
         | __byte_perm(uint32_t(a >> 32), 0, 0x0123);
}

__device__ int digit_sum(Word a) {
    return __popcll(a & 0x5555555555555555ULL)
         + 2 * __popcll(a & 0xaaaaaaaaaaaaaaaaULL);
}

__device__ bool trial(const Word *block, Word counter) {
    constexpr int rho[25] = {0, 1, 62, 28, 27, 36, 44, 6, 55, 20, 3, 10, 43,
                             25, 39, 41, 45, 15, 21, 8, 18, 2, 61, 56, 14};
    Word a[25] = {};
    #pragma unroll
    for (int i = 0; i < 17; i++) a[i] = block[i];

    // R occupies the first 18 bytes. Add counter in big endian, carrying
    // across lanes. The rest of the block is identical for every trial.
    Word lo = (swap_bytes(a[2]) >> 48) + counter;
    Word mid = swap_bytes(a[1]) + (lo >> 16);
    a[0] = swap_bytes(swap_bytes(a[0]) + (mid < (lo >> 16)));
    a[1] = swap_bytes(mid);
    a[2] = (a[2] & ~65535ULL) | swap_bytes(lo << 48);

    #pragma unroll 1
    for (int r = 0; r < 24; r++) {
        Word c[5], d[5], b[25];
        #pragma unroll
        for (int x = 0; x < 5; x++)
            c[x] = a[x] ^ a[x+5] ^ a[x+10] ^ a[x+15] ^ a[x+20];
        #pragma unroll
        for (int x = 0; x < 5; x++)
            d[x] = c[(x+4)%5] ^ rotate(c[(x+1)%5], 1);
        #pragma unroll
        for (int j = 0; j < 25; j++) {
            int x = j % 5, y = j / 5;
            b[y + 5*((2*x+3*y)%5)] = rotate(a[j] ^ d[x], rho[j]);
        }
        #pragma unroll
        for (int j = 0; j < 25; j++) {
            int x = j % 5, y = j / 5;
            a[j] = b[j] ^ (~b[(x+1)%5 + 5*y] & b[(x+2)%5 + 5*y]);
        }
        a[0] ^= rc[r];
    }
    return digit_sum(a[0]) + digit_sum(a[1]) + digit_sum(a[2] & 65535ULL) == 147;
}

// Each thread checks one residue class in increasing order. A successful
// counter can only lower the bound. No earlier trial is ever skipped.
__global__ void grind(const Word *inputs, Word *best) {
    unsigned row = blockIdx.y;
    cuda::atomic_ref<Word, cuda::thread_scope_device> bound(best[row]);
    Word first = blockIdx.x * blockDim.x + threadIdx.x;
    for (Word c = first; c < (1ULL << 32) && c < bound.load(cuda::memory_order_relaxed);
         c += gridDim.x * blockDim.x) {
        if (trial(inputs + row * 17, c)) {
            bound.fetch_min(c, cuda::memory_order_relaxed);
            break;
        }
    }
}

#define CHECK(call) do { \
    cudaError_t err = (call); \
    if (err != cudaSuccess) { \
        std::fprintf(stderr, "%s: %s\n", #call, cudaGetErrorString(err)); \
        return int(err); \
    } \
} while (0)

extern "C" int find_trials(unsigned n, const uint8_t *blocks, Word *results) {
    Word *inputs, *best;
    CHECK(cudaMalloc(&inputs, n * 136));
    CHECK(cudaMalloc(&best, n * sizeof(Word)));
    CHECK(cudaMemcpy(inputs, blocks, n * 136, cudaMemcpyHostToDevice));
    CHECK(cudaMemset(best, 255, n * sizeof(Word)));
    grind<<<dim3(32, n), 128>>>(inputs, best);
    CHECK(cudaGetLastError());
    CHECK(cudaMemcpy(results, best, n * sizeof(Word), cudaMemcpyDeviceToHost));
    CHECK(cudaFree(best));
    CHECK(cudaFree(inputs));
    return 0;
}
