# Source provenance

This is a Rust port of the Takt format-1 generator and semantic checks from
`Neutrinomic/takt`, source commit `b7d4291088472309775676a0e7ffaa1da9ce421d`.
The original JSON schema is copied unchanged in `schema/workflow-v1.schema.json`.
Graph validation follows `generator/index.mjs`. Test cases are ported from
`generator/test/validation.test.mjs`, `carrier-tags.test.mjs`, `ports.test.mjs`,
`progress.test.mjs`, `handlers.test.mjs` and `coordination.test.mjs`.

The source checkout does not contain a LICENSE file or a package license
statement; this note preserves that fact rather than inventing an upstream
license. The enclosing RSX workspace license applies to newly authored Rust code;
clarify upstream licensing before publishing copied source schema/fixtures.
