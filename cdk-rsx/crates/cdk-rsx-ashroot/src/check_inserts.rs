impl<D: DatabaseSpec> Database<D> {
    /// Check a bounded slice of proposed inserts into one table, without writes.
    ///
    /// Check all candidates sharing constraints together. Self-references may
    /// target existing rows, this row or earlier rows in the slice. Other
    /// tables must already contain the referenced parents. A custom index's
    /// batch checks must cover its constraints across the proposed inserts.
    ///
    /// This borrows each input and reserves nothing. Keep the owner and inputs
    /// stable through admission, then use [`Self::insert`] in the same order.
    /// After admission, trap on unexpected write errors for IC rollback.
    pub fn check_inserts<S: TableIn<D>>(
        &self,
        access: &impl Access,
        rows: &[(S::Key, RowInput<'_, S>)],
        max_items: usize,
    ) -> Result<()> {
        if rows.len() > max_items {
            return Err(Error::Limit);
        }
        self.read::<S, _>(access, |table| {
            if rows.is_empty() {
                return Ok(());
            }
            let mut ids = std::collections::BTreeSet::new();
            let mut changes = Vec::with_capacity(if rows.len() > 1 { rows.len() } else { 0 });
            // No existing row will be removed. In particular, never exempt
            // competing owners from the unique-index check against storage.
            let removed = std::collections::BTreeSet::new();
            for (id, input) in rows {
                WriteMode::Insert.check(table.contains_key(*id)?)?;
                if rows.len() > 1 && !ids.insert(*id) {
                    return Err(Error::DuplicatePrimary);
                }
                let row = S::Row::candidate(input);
                S::validate(row)?;
                let indexes = &table.state.indexes;
                let mut parent = |target, key| {
                    if target == S::Position::INDEX && (key == *id || ids.contains(&key)) {
                        return Ok(true);
                    }
                    Child::<D>::exists(
                        &self.handles,
                        access,
                        RowId { table: target, key },
                        &mut table.context,
                    )
                };
                // The common one-row case needs no batch scratch allocations.
                if rows.len() == 1 {
                    return S::Indexes::prepare(indexes, *id, None, Some(row), &mut parent)
                        .map(|_| ());
                }
                let delta = S::Indexes::prepare_batch(
                    indexes,
                    *id,
                    None,
                    Some(row),
                    &mut parent,
                    &removed,
                )?;
                changes.push((*id, delta));
            }
            S::Indexes::validate_batch(&table.state.indexes, changes.iter().copied())
        })
    }
}
