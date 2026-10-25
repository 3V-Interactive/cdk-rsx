# Optional combined candidate

This overlay combines the independently frozen adaptive layout and lean point
read candidates against `1f0076f4e40a2863da31446490a54646f12af445`. It is a
pipeline artifact, not an accepted implementation or measured improvement.
Standalone screens must establish whether each change is promising first.

`candidate.patch` is the complete baseline delta. For review,
`composition-from-layout.patch` contains only the change from the frozen
adaptive layout source. The manifest pins both input sources and all output
hashes; neither input candidate was modified.

The merged `with_node` masks private address tags and requests the tag's exact
initialized extent. Borrowed routing checks that a leaf's declared group count
fits those bytes, and that a branch fits its child array before indexing it.
The checked root remains 392 bytes. Both standalone source test sets are
included; their growth/reopen/reference tests now also exercise borrowed
routing, while the collision and fixed-prefix tests verify selected decoding.

All mutation, reference and cursor behavior is inherited from the separately
reviewed candidates. The merge introduces no additional Store API or format
version beyond the adaptive layout's format change. Native and IC qualification
are still required; source review alone does not establish performance.
