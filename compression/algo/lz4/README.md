# LZ4 blocks

`cdk-rsx-compression-lz4::block` exposes `compress_into`, `decompress_into` and
`get_maximum_output_size`. Callers supply both buffers and retain their allocator
policy. Decoding remains checked, including malformed lengths and offsets.

[UPSTREAM.json](UPSTREAM.json) records the exact initial 0.14.0 source hashes;
the vendored source retains its MIT [license](vendor/lz4_flex/LICENSE).
Selected integration changes are listed in [PATCHES.md](PATCHES.md).
The registry implementation is used independently in interoperability tests.
Local Wasm SIMD128 work will be documented here when selected and measured.
