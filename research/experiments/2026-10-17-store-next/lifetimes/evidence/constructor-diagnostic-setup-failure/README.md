The first focused verifier invocation exited 1 before compiling SDK source.
`cargo generate-lockfile --offline` rejected the temporary manifest with:

```text
no targets specified in the manifest
either src/lib.rs, src/main.rs, a [lib] section, or [[bin]] section must be present
```

The verifier was fixed to create `src/main.rs` first. The successful run uses the
separate `constructor-diagnostic-final/` directory. This directory retains the
pinned compiler receipt from the initial setup attempt; it is not a passing
contract test or an SDK failure receipt.
