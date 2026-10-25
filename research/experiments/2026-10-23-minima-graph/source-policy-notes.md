# Minima source-policy freshness — 2026-10-23

Policy source commit: `bd94a80f` on
`experiment/minima-graph-policy-20261023`, based on `bb46b174`.
All changes were authored in `policy/`; Main, neighboring repositories, the
protected document and the user's viewer/process were untouched.

The graph benchmark exposed a real Cargo freshness problem: the pinned Cargo
content-fingerprint mode still uses mtime freshness for local build-script
`rerun-if-changed` inputs. A manifest-only change in an older-mtime checkout can
therefore reuse the previous checkout's generated source policy. The original
minimal reproduction remains in `freshness-probe/`. The existing native
`graph_policy` test reads `COLLECTIONS_POLICY` from the compiled library rather
than trusting a generated file.

The fix replaces only the Minima Collections build script with a host proc
macro. The macro tracks the manifest, every recursive Rust source and one `src`
directory; it emits a 32-byte literal. It hashes its own manifest and complete
single-file implementation too. There is no runtime enumeration or hashing.
No old generator, compatibility decoder or environment fast path remains.

The exact digest is SHA256 initialized with
`b"cdk-rsx-package-source-policy-v1\0"`. Inputs sort lexicographically by the
UTF-8 relative name. Each input contributes `u64le(name length)`, name bytes,
`u64le(content length)`, content bytes. Names are
`implementation/Cargo.toml`, `implementation/src/lib.rs`,
`package/Cargo.toml` and every `package/src/**/*.rs`, including unreferenced
files. Absolute checkout paths and mtimes do not enter the digest. Symlinks
inside `src` are rejected.

`policy/ver1/tools/test-source-policy.py` copies the real macro into two small
workspaces sharing one target. It independently hashes the source inputs in
Python and executes the actual compiled binary to compare its embedded policy.
Only the designated measure agent runs Cargo under the native target lease.

Evidence is retained in `source-policy-freshness-1/` through
`source-policy-freshness-3/`. The first run correctly matched the policy but
failed an initially stronger unchanged-build freshness assertion. Rustc logs
show why: tracked directory dependencies cannot be checksummed and report
`Is a directory`, so Cargo conservatively recompiles the consumer. Removing the
directory would miss newly added unreferenced sources. The final design keeps
one directory dependency, reports this build-time cost and verifies that the
host proc-macro crate itself remains fresh on unchanged repeats.

V2 and V3 each passed 53 compiled-policy comparisons, or 55 Cargo invocations
including lock creation and locked offline metadata. They cover equal-size
manifest, selected-source and nested unreferenced-source edits; nested source
and directory additions; source deletion; source and directory renames; and
the macro implementation's own source and manifest changes. Each B checkout
has every file and directory timestamp set to `1600000000`. Six additional
same-path cases mutate B without a checkout switch, preventing path-based
rebuilds from concealing a dependency gap. Repeated unchanged builds and return
to the original A sources also compare the compiled value.

V3 uses the final single-directory tracking design and records per-command
elapsed seconds and recompiled units in `source-policy-freshness-3/results.json`.
Its 18 unchanged fixture repeats took 0.172–0.179 seconds; the slowest fixture
build was 0.381 seconds. These tiny-fixture figures do not establish the actual
Minima/canister iteration cost. The measure owner will time a no-change native
Minima repeat on the root's integrated source freeze. A rustfmt-only line wrap
after V3 changes the macro's exact source bytes; the final native compiled
policy audit must use commit `bd94a80f` rather than borrowing the V3 literal.

Pinned rustfmt for the macro, Python syntax and staged whitespace checks pass.
The documentation checks were run in the sparse policy worktree: the link
checker reports missing preexisting research paths and the research-index check
cannot find `research/experiments`. Root integration must run these checks in
the complete tree if it needs a complete-tree documentation result.

This fixes only `cdk-rsx-collections-minima` policy generation. Nine other SDK
source-policy build scripts have the same potential freshness boundary and are
not qualified by this work. Compiled literal equality also does not by itself
establish semantic KEEP rejection or qualify any graph's IC behavior. Actual
native/wasm64 graph measurements and lifecycle evidence remain the measure
owner's responsibility.

Primary API and limitation references:

- [Rust nightly tracked dependency API](https://doc.rust-lang.org/nightly/proc_macro/tracked/index.html)
- [Cargo checksum-freshness tracking issue](https://github.com/rust-lang/cargo/issues/14136), whose current caveats explicitly exclude local build-script freshness.
