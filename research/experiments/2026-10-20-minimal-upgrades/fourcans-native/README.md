# Full Fourcans native source gate

The actual integrated Fourcans library passes all 12 native tests at
`661ef1ec`: four workflow golden/wire/size tests, two admissions tests, four ledger
tests, one retained control-state test and one composed-root rebind test.
`receipt.json` records the exact command, dependencies and qualification limits;
`source-pins.json` identifies the actual compiled source inputs. Content-based
Cargo freshness was enabled. This run does not claim a paired source guard.

All seven original JSON graphs retain their effect counts and block references;
the even scheduled branch retains its remote audit. Exact framed payload sizes,
limits, child wire fields and noncanonical suffix rejection are unchanged.
The test root owns the real retained Runtime and typed Workflow modules, and
ordinary methods use borrowed frame views. The fake child participant runs after
the parent frame closes, then delivers its event in a fresh frame. The earlier
11-pass/one-failure ActiveScope result is retained beside the passing log.

Only native behavior is qualified here. The actual Wasm host/controller bodies,
IC cleanup callbacks, full-root KEEP and Heavy16 remain independently gated.
