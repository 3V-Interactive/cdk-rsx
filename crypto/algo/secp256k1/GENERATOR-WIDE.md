# Public generator window experiments

The default artifact offers G8/G10/G12 with a naturally aligned shared table of
2,048 interleaved G/beta points. Its wasm64 release payload is 172,032 bytes.
All raw-key validation, checked inverse hints, low-S policy, independent ECDSA
equations and packed Q5 preparation remain in the same call. Existing ordinary
W8 paths remain available. No signature format or acceptance rule changes.

The G14 full table is isolated behind the explicit `generator-window14` Cargo
feature, forwarded by the algorithm, vendor and benchmark crates. Its 8,192
entries and requested64KiB alignment require720,896release bytes. That feature
is off by default, Window14 is absent from the default enum/case registry, and
Wire backend15 rejects explicitly. The default host backend list omits G14.
Low-level G14 instantiation without the feature fails its inline const check.
An isolated feature build does not qualify this full multi-algorithm artifact.

The first combined canonical attempt was rejected by prepare: active data ended
at2,639,297, exceeding the fixed2,097,152static limit by542,145bytes. This was a
static-budget failure, not an installed benchmark result. See the
[failure receipt](../../research/generator-wide-static-budget-20261025.json).
The raw rejected module and log are preserved in the receipt's evidence directory.
No SDK/runtime/profile limit was changed.

`tools/generate_public_generator_wide.py --check` reproduces both frozen tables,
checking every ordinary/beta point against independent integer multiplication.
The i16 G recoder retains widths8/10/12/14 and carry/sign bounds; Q remains the
existing width-five recoder. The default and optional tables share exact prefix
coordinates. Native table/oracle tests select the compiled maximum width.

The original G14 source had passed native tests, but its combined canonical
artifact failed placement and has no IC performance qualification. Root-owned
targeted tests and a new canonical build qualify the narrowed default.
