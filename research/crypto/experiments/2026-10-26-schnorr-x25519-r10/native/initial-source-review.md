# R10 source and emitted-code review

Base `6d612fcebdbd4587e648cdf290efd9c49673a838`; qualified baseline Wasm
`f998b04946c7ba0a12804ae2f875fddc41f025197cb12b72880c0745553ef4cc`.
SDK `33f54b62b46a6693ff6e193a752e052eaa124884`, compiler, IC runtime and
pricing remain unchanged. This lane runs no builds or servers and changes only
this note. Source/native evidence nominates candidates; successful matched IC
calls decide retention. No formal constant-time or whole-program audit is claimed.

Packed scalar transitions `a71a755d9414512ae77d21c4dd7028df9a1fe1c9`:
source review found no defect. Eight little-endian u32x4 words retain four
independent clamped scalars. Ascending preparation computes
`W[j] XOR ((W[j] >> 1) OR (W[j+1] << 31))` while the next word is still
original. Bit i is therefore exactly k[i] XOR k[i+1], including every word
boundary. Moving that bit to bit31 then arithmetic-shifting by31 produces
exactly zero or all ones. Addresses and shift positions depend only on public
word/bit indices. Transition bit2 equals k[3], since clamping forces k[2]=0,
and supplies the original final swap before three pure doubles.

The additional 128-byte backing is initialized and updated inside its
`ScalarTransitions` guard. Drop writes all eight vectors through volatile stores
and issues a compiler fence. Existing guarded q/t fields and caller-owned
`Zeroizing` scalar groups remain. This establishes source ownership/erasure
intent, not erasure of every compiler/JIT temporary or the final emitted wipe.
Field arithmetic, input decoding, validity checks and operation populations
are unchanged by this transition candidate.

Other frozen-source/proof reviews and actual emitted-code findings will be
appended after their owners provide immutable handoffs. Writes stop during
canonical source capture.
