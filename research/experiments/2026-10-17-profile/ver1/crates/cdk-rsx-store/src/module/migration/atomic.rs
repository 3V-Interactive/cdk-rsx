//! Complete conversion and publication under one write scope. Only
//! bounded reclamation remains after commit; an error never leaves a copy job.
use super::*;

impl<S: MemoryContract, T: MemoryContract> Migration<S, T> {
    /// Run the entire conversion in one write scope, publishing the target only
    /// after conversion succeeds. Unlike `begin`, this never exposes a frozen
    /// source or a partially populated target between calls.
    ///
    /// The converter must charge the supplied budget before each bounded work
    /// unit. Exhaustion is an error and rolls back all work, rather than saving
    /// a continuation. Successfully replaced source resources are reclaimed
    /// through the returned migration's ordinary bounded cleanup methods.
    pub(in crate::module) fn apply_atomic<M: Memory>(
        source: &Module<S>,
        store: &mut Store<M>,
        plan: PlanId,
        mut budget: WorkBudget,
        convert: impl FnOnce(&mut MigrationWrite<'_, Write<'_, M>>, &S, &mut WorkBudget) -> Result<T>,
    ) -> Result<(Self, Module<T>)> {
        source.check_store(store)?;
        check_versions::<S, T>()?;
        let (job, generation) = store.write(source.owner, |write| {
            let mut catalog = Catalog::load(write, source.catalog)?;
            catalog.check::<S>(Some(source.generation))?;
            if catalog.job.is_some() || catalog.frozen {
                return Err(Error::Busy);
            }
            let generation = catalog.generation.checked_add(1).ok_or(Error::Overflow)?;
            write.with_storage(write.storage(catalog.active)?, |write| {
                let old_root = Object::<S>::from_resource(catalog.active).get(write)?;
                let job_id = write.create(JOB_KIND, JOB_SCHEMA)?;
                let mut tracked = MigrationWrite {
                    inner: write,
                    created: Vec::new(),
                    superseded: Vec::new(),
                };
                let target = convert(&mut tracked, &old_root, &mut budget)?;
                let target = Object::new(&mut tracked, target)?;
                let mut job = Job {
                    plan,
                    phase: MigrationPhase::Cleanup,
                    source: catalog.active,
                    target: target.resource(),
                    source_contract: S::OBJECT_CONTRACT,
                    target_contract: T::OBJECT_CONTRACT,
                    source_schema: S::SCHEMA,
                    target_schema: T::SCHEMA,
                    source_version: S::VERSION,
                    target_version: T::VERSION,
                    generation: catalog.generation,
                    cursor: Vec::new(),
                    items: u64::from(budget.used_items),
                    bytes: budget.used_bytes,
                    head: None,
                    tail: None,
                    pending: 0,
                };
                job.capture(&mut tracked, job_id)?;
                job.record(tracked.inner, job_id, SOURCE_DISPOSE, catalog.active)?;

                // Keep the target alive through both publication and deferred
                // cleanup. The source loses only the catalog pin: its retained
                // children remain protected until the old root is reclaimed.
                tracked.inner.retain(job_id, job.target)?;
                tracked.inner.retain(source.catalog, job_id)?;
                tracked.inner.retain(source.catalog, job.target)?;
                tracked.inner.release(source.catalog, job.source)?;
                catalog.schema = T::SCHEMA;
                catalog.contract = T::OBJECT_CONTRACT;
                catalog.version = T::VERSION;
                catalog.generation = generation;
                catalog.active = job.target;
                catalog.job = Some(job_id);
                catalog.frozen = false;
                job.save(tracked.inner, job_id)?;
                catalog.save(tracked.inner, source.catalog)?;
                Ok((job_id, generation))
            })
        })?;
        Ok((
            Self {
                owner: source.owner,
                catalog: source.catalog,
                job,
                plan,
                marker: PhantomData,
            },
            Module {
                owner: source.owner,
                catalog: source.catalog,
                generation,
                marker: PhantomData,
            },
        ))
    }
}
