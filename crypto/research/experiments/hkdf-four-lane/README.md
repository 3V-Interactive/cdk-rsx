# Four-lane HKDF prototype

Native-only experiment, stopped when the application selected BLAKE3 derive-key.
The source patch preserves the tested candidate without adding it to the supported
hash API or default benchmark. Native differential tests passed; its SIMD branch
was compiled but not IC-qualified or performance-measured. Source commit:
`f46f3139d768b612c4bf99d218da000877110e3b`.

The independent scalar HKDF improvements remain qualified compatibility paths.
See the [current choices](../../../best.md) for the selected user-key protocol.
