use super::*;

impl<S: MemoryContract, T: MemoryContract> UpgradePlan<S, T> {
    /// Convert and publish a root in one write scope. The same typed
    /// declaration used by [`Self::begin`] supplies every changed collection; their
    /// complete traversal must fit the supplied work allowance and the store's
    /// execution limits. The converter is called once, not replayed.
    ///
    /// A conversion error, including [`Error::BudgetExceeded`], traps execution;
    /// the IC restores the original writable module and no upgrade job is
    /// left behind. Use `begin` and bounded `step` calls when the conversion
    /// cannot fit one write scope.
    ///
    /// On success the returned module is already active. The returned upgrade
    /// starts in [`MigrationPhase::Cleanup`]; subsequent `step` calls reclaim
    /// replaced resources in bounded batches while the new module is usable.
    /// Cleanup may also be reopened with [`Self::open`] or [`Self::open_named`].
    pub fn apply<M: Memory>(
        &self,
        source: &Module<S>,
        store: &mut Store<M>,
        budget: WorkBudget,
    ) -> Result<(Module<T>, Upgrade<S, T>)> {
        let (inner, module) = Migration::apply_atomic(
            source,
            store,
            self.identity,
            budget,
            |write, source, budget| {
                let engine = Engine::create(write)?;
                let mut context = UpgradeContext::declaration(write, engine);
                let target = (self.converter)(&mut context, source)?;
                let declarations = context.finish()?;
                check_target(&declarations, &target)?;
                for mut task in declarations.tasks {
                    loop {
                        let remaining = budget.remaining_items();
                        if task.copy(write, engine, budget)? {
                            break;
                        }
                        if budget.remaining_items() == remaining {
                            return Err(Error::BudgetExceeded);
                        }
                    }
                }
                Ok(target)
            },
        )?;
        Ok((module, Upgrade { inner, plan: *self }))
    }
}
