# Rejected paired Poly1305 candidate

The [initial native receipt](native-candidate.json) describes commit
`86306b3bf90523bcb6ec1ab923a67b0469646421`, whose source hash starts `17751075`.
The Wasm build then required the target-feature function to be called through
an ordinary closure in `array::map`. Commit
`a9ca1247e1fa42eab2ea958dd08d3338bae5dc37` changes only that callback form;
its focused native check and the root symmetric suite pass.

The [archived source](poly2-candidate.rs) includes this fix, with SHA-256
`ac86382c4d69af1bf14805246c402e68c8a943373ae40fcb9279af54669affe5`.
Its [patch](candidate.patch) applies against `99efe813`. This is the source
actually qualified in the combined candidate artifact, rather than a claim
that the initial native hash already identified the built Wasm.

[Emitted-code inspection](../emitted-code.md) found that the intended widening
products had become full-width multiplies. Complete N100 openings cost slightly
more, so the exact original production implementation was restored. No rejected
backend or compatibility selector remains in the library.
