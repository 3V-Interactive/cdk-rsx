# Source provenance

This is a Rust port of the Takt format-1 generator and semantic checks from
`Neutrinomic/takt`, source commit `b7d4291088472309775676a0e7ffaa1da9ce421d`.
The JSON schema in `schema/workflow-v1.schema.json` derives from that snapshot.
Graph validation follows `generator/index.mjs`. Test cases are ported from
`generator/test/validation.test.mjs`, `carrier-tags.test.mjs`, `ports.test.mjs`,
`progress.test.mjs`, `handlers.test.mjs` and `coordination.test.mjs`.
