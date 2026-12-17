---
name: cdk-rsx-ashroot-evolution
description: Evolve Ashroot tables, indexes, and relationships through a populated KEEP rehearsal.
---

# Evolve an Ashroot database

Open **Versions and migrations** in the resolved Ashroot authoring guide with
`cdk-rsx docs cdk-rsx-ashroot docs/authoring.md`. Use the app evolution skill
to establish the phase. For a disposable prototype, replace the schema in its
owning memory version and reinstall locally. For production or a requested
upgrade rehearsal, freeze the exact supported schema and populate V1 before
changing V2.

- Identify who can bind each database. If only a child may write its
  tables, keep the slot behind its private Store key. Moving a database
  into a new owner changes the retained tree and needs an upgrade plan.
- For a table participating in a joint action, read **Compose a table
  reducer** in the authoring guide. Preflight related inserts together
  under the same owner. Keep its database, scope and inputs in the
  plan. At commit use the checked writers and propagate errors or trap.
  For updates see **Replace an indexed row**. Check freshness in the
  owner and read back the row and both old and new index positions.
  Run an action where the last child refuses, verify all earlier owners,
  indexes and any Rechain history remain unchanged, then retry with a
  corrected action. Replay old records against the new indexes.
- Retain the old row, projection, comparator, relationship, backend, and
  policy inputs. Keep the target action list, bounds, and mapping in the new
  owner memory version. The parent converter delegates to that owner. For
  table visibility and ordering see the declarations in
  `cdk-rsx docs cdk-rsx-ashroot examples/treasury/wallet/memory/v1.rs`.
- Reopen the database when its contract is unchanged. For a schema change,
  specify an action for each target table. Use `Reindex` for retained tables
  whose primary key, row, and backend types stay the same, including when a
  foreign index must target a changed parent table. Use `Recode` for changed
  rows or primary storage. Preserve primary IDs and validate the complete
  target relationships before publication.
- Run a populated local KEEP rehearsal through `cdk-rsx upgrade rehearse`.
  Check rows, unique and ordered indexes, foreign relationships, and fresh
  writes with the generated clients. Exercise a rejected migration and confirm
  that the old installation still reads and writes its original state. The
  app from `cdk-rsx new PATH --example ashroot` shows both a successful
  conversion and a rollback rehearsal.

Complete conversions in one upgrade. Keep projections and row mappers pure
and owner-local. For a realistic dataset, cover distinct sort groups and the
largest supported population. Open the resolved crate's `docs/engines.md`
when moving between storage backends.
