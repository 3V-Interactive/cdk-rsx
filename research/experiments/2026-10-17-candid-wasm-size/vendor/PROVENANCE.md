# Experimental Candid source copies

Both directories contain published Apache-2.0 crates from
[dfinity/candid](https://github.com/dfinity/candid). Original licenses, README
files, manifests, available package lockfiles and `.cargo_vcs_info.json` are retained.
No registry source is modified.

| Crate | Version | Published archive SHA-256 | Upstream path |
| --- | --- | --- | --- |
| `candid` | 0.10.38 | `88bc8f82a82e71cc997491ce7a019e503d404e6c41c45a364118173facf0fa50` | `rust/candid` |
| `candid_derive` | 0.10.38 | `228fecfdfd310928426a71a25bc359414e827f9106665120c2cccf63bc5ab499` | `rust/candid_derive` |

Both publication records identify upstream commit
`10423fae0c84f6a3f13abf1042f28f2ae40ac3af`. The archives are available from
[crates.io Candid](https://crates.io/crates/candid/0.10.38) and
[crates.io Candid derive](https://crates.io/crates/candid_derive/0.10.38).

The current runtime changes shared decoding boundaries, primitive-vector
handling, immutable field labels and type descriptions, type memoization and
comparison, encoded tuple headers, and bounded reuse of validated wire headers.
Changed runtime files are `src/de.rs`, `src/error.rs`, `src/binary_parser.rs`,
`src/ser.rs`, `src/utils.rs`, `src/types/internal.rs`, `src/types/mod.rs`, and the
new `src/types/static_type.rs`. The derive change is `src/derive.rs`.
Complete patches against the published sources are
[optimized runtime](../candidates/optimized-candid.patch) and
[optimized derive](../candidates/optimized-candid_derive.patch).
Historical measured candidates have separate source receipts and patches.

Two authoring qualifications are intentional in this experiment. `SharedLabel`
is now an opaque immutable wrapper with a cached field id, rather than an
`Rc<Label>` alias; consumers using Rc-specific operations need source changes.
Typed tuple encoding requires schemas independent of mutable runtime state.
Ordinary `IDLBuilder::new` and custom argument encoders remain uncached for
runtime-dependent schemas. See the helper API documentation and
[cache contracts](../candidates/README.md).

The experiment workspace's `[patch.crates-io]` selects these copies for its
Candid consumers, including the SDK dependency. The production workspace under
`ver1/` continues to select upstream Candid. This is an isolated implementation
and measured qualification, not production dependency adoption or complete
protocol conformance. Baseline checkpoint `dc01571` retains the earlier fixture
with registry Candid; the current query harness also supports explicit baseline
source overrides without changing either source tree.
