# Deductive page-authority specifications

These Verus proofs establish mathematical properties of packed ownership words
and an abstract sequence of disjoint owned runs. They do not establish that the
production page-pool implementation implements the abstract authority. Recording
the production source revision and hash audits provenance; it is not a checked
correspondence proof. The separate [Creusot harness](../creusot/README.md)
checks contracts and erasure for explicitly listed production metadata methods.
Refinement of this abstract run authority to the complete production page pool
remains a separate obligation.

Qualification on 4 November 2026 uses Verus `0.2026.11.02.8bf68ee`, commit
`8bf68ee741df833ea5d0fe6a2255126fdea87e47`, with Rust `1.99.1` on native
`x86_64-unknown-linux-gnu`. The production source inspected was SDK
`757bf506bb84c6487d6b367d56bb7f7bed96aea3`; each runner invocation records both
current Newstack and SDK identities and exact input hashes. No SDK source,
production compiler override, stored layout, runtime check or allocation is
changed by this harness.

From the repository root:

```sh
python3 verification/tools/verus.py setup
python3 verification/tools/verus.py run
python3 -m unittest discover -s verification/tools -p 'test_verus.py'
```

The [runner](../../../tools/verus.py) authenticates the release archive against
the SHA256 in [verus.toml](../../../tools/verus.toml), compares every installed
Verus/vstd/Z3 file against that archive, and checks the exact Verus and Rust
identities. Setup uses Rustup's authenticated official distribution for Rust
`1.99.1`, without changing the production toolchain override. Generated source
copies, reports, logs, commands and input receipts remain under ignored
`verification/tmp/verus-*` directories. A lock gives one runner ownership of its
installation and run. The timeout defaults to 180 seconds per verifier process.

The runner uses a real, private `verification/tmp/rustup` home. A component
worktree must have its own home, with read-only references to already installed
required toolchains. A shared-home symlink or missing pin is rejected before
Verus can attempt implicit provisioning. Only the explicit install-owner `setup`
path may prepare and install into that private home; component workers must not
run setup. This guard also applies to version/help probes through the runner's
environment.

Every run verifies both complete crates using `--crate-type lib --output-json
--no-cheating`. Passing requires process success, an entire-crate report, the
pinned nonzero counts (32 word obligations and 12 authority obligations), zero
errors, and the required proof identities. The runner rejects missing,
malformed, duplicate-key, partial or inconsistent reports. It also checks two
negative mutations: tightening the valid two-bit owner bound from 3 to 2, and
inserting a false assertion in the covering-run lemma. Each must produce exactly
one proof failure at its designated changed assertion, with all other obligations
verified. Compiler failures, timeouts and solver crashes do not count as expected
counterexamples. Focused Python tests exercise these rejection paths.

[`word_lemmas.rs`](word_lemmas.rs) proves the following for arbitrary `u64`
words, owner codes 0–3, slot offsets 0–31, and nonempty ranges within one word:

- Two-bit owner extraction is bounded and multiplying `EVEN_BITS` by a valid
  owner cannot overflow and repeats that code in all 32 slots.
- The mask's full-width case avoids shifting by 64. Masked updates replace
  precisely the selected slots and preserve every other owner pair.
- The source-shaped chunk-size expression makes progress, stays in one owner
  word, and reaches its boundary before continuing to the next word.
- The free mask has a selected even bit exactly when the corresponding owner
  pair is zero; the whole mask is nonzero exactly when some pair is zero.
- Summary writes encode the selected predicate and preserve all other bits.
- The matching mask has one selected bit for each matching owner pair. Its
  mathematical population count equals the number of matching slots and is at
  most 32. This does not verify Rust's `count_ones` intrinsic.

[`authority.rs`](authority.rs) specifies a committed page bound of 1–98,304
and arbitrary finite sequences of positive, in-bounds, pairwise disjoint runs
with owner codes 1–3. It proves unique ownership; disjoint append and exact
removal preserve the partition and the ownership of unrelated pages. A fresh
Control prefix and a disjoint nonempty protected run establish the represented
Control coverage. Claims into a free interval, release of an exact non-Control
run, and recursive removal of Runtime runs preserve that coverage. Recovery
removes every Runtime run and preserves every Store and Control run, including
its exact start, count and owner.

These are unbounded inductive specification proofs within the stated page and
word domains. The abstract recovery removes a chosen Runtime run recursively;
it does not prove the production scan, bitmap search, containing-run lookup,
validation, pointer access or provider growth/zeroing. The trust boundary includes
Verus, its Rust frontend, vstd's primitive specifications, Z3, the authenticated
tool distributions and the host execution environment. Connecting intrinsic
population counts and leading/trailing-bit searches requires their contracts.
Physical backing ownership, alignment, raw-pointer safety, Wasm lowering,
`memory.grow`, reentry, concurrency, startup quiescence and IC KEEP/rollback remain
outside these mathematical proofs.
