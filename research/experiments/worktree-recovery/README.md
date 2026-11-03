# Historical experiment recovery

This archive preserves write-ups, source changes and recovery inputs from obsolete experiment worktrees. Recovered historical source describes attempted designs; consult the current [kernel design](https://github.com/Neutrinomic/cdk-rsx/blob/7500a65998c1e8798822a7af94905444d2ae5213/docs/kernel.md) for the supported architecture.

Start with [index.json](index.json). Each `worktrees` entry identifies the original path, branch, HEAD, merge base with main and retained recovery refs. Search those fields or the original source path to find an experiment. SHA-256 values identify copied files and patches.

- `<tree-id>/notes/` contains unique committed Markdown. `committed_markdown_notes` records its original path and HEAD. Identical content is stored once, so an entry can point into another tree's notes or existing copied files.
- `patches/*.head.patch` preserves tracked working-tree changes against the saved HEAD. When staged changes existed, separate staged and unstaged patches preserve that distinction. `committed_source_patch` links compact branch changes to their recorded base and HEAD.
- `files/<tree-id>/` preserves nonignored untracked files and selected ignored source, notes, logs and result metadata. Entries record original paths, permissions and symlink targets.
- `source-snapshots/` preserves fetched upstream source and subnet snapshots from a removed orphan cache. `orphan_source_caches` records original locations, source pins and recovery hashes.

To restore a worktree, check out its saved HEAD using the retained branch or archive ref, apply its combined HEAD patch, then restore the indexed files at their original paths. To reproduce staging, apply the staged patch to the index and then the unstaged patch instead of applying the combined patch. Retained custom archive refs require an explicit fetch when transferring this history to another clone.

Compiled Wasm from removed worktrees is fingerprinted, not copied. The discarded official PocketIC download cache is also recorded by release URL and hash. Fingerprints preserve identity; they do not make deleted binaries available. The evidence_relocations section of index.json is the read-only provenance map from old output prefixes to archive destinations, with original per-file hashes. It records raw evidence locations without rewriting that evidence.

Original absolute worktree and cache paths are historical. Other qualified evidence remains in its recorded archive location.
