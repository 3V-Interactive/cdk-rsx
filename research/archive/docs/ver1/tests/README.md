# Test fixtures

`fixtures/wire-app/` is an independent Wire endpoint consumer and remains current.
The promoted Memory, Collections, Store and ABI crates own their native behavior,
physical-carrier and negative authoring tests. Current SDK/RRT lifecycle fixtures
use the promoted typed Store and closed ABI catalog.

The previous codecs, recursive folders/standalone app, recipe modules and old
apps/IC runners were consumers of the removed object engine or removed examples.
Their executable sources and workspaces are retired. Saved reports under `apps/`
and `ic/`, plus their historical guides, remain evidence for the exact artifacts
and source versions they record; they are not current test launchers. The removed
source remains available in repository history at `13a4feb9`.
