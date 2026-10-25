//! Native public-API reproduction of root-scoped reclamation reporting.
//! No rollback is inferred from a returned error. This is not an IC cost probe.
pub mod branches;
pub mod payload;
pub mod root;

#[cfg(test)]
mod tests {
    use super::root;
    use cdk_rsx_store::storage::Stats;
    use cdk_rsx_store::{HybridMemory, Result, Store, StoreWrite, VecMemory};

    fn store() -> Result<Store<HybridMemory<VecMemory, VecMemory>>> {
        Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
    }

    fn log(case: &str, step: &str, returned: Option<usize>, stats: &Stats) {
        println!(
            "case={case} step={step} explicit_units={returned:?} retired={} live={} allocated_blocks={} allocated_bytes={}",
            stats.retired_resources,
            stats.live_resources,
            stats.allocated_blocks,
            stats.allocated_bytes
        );
    }

    #[test]
    fn explicit_zero_can_precede_committed_cascade_work() -> Result<()> {
        let mut store = store()?;
        let app = root::create(&mut store, ())?;
        app.update(&mut store, |s| s.branches().attach_payload(b"child bytes"))?;
        app.update(&mut store, |s| s.branches().detach_payload())?;
        log("cascade", "detached", None, &store.stats()?);
        assert_eq!(store.stats()?.retired_resources, 1);

        let first = app.update(&mut store, |s| s.branches().reclaim(64))?;
        log("cascade", "first", Some(first), &store.stats()?);
        assert_eq!(first, 0);
        assert_eq!(store.stats()?.retired_resources, 1);

        let second = app.update(&mut store, |s| s.branches().reclaim(64))?;
        log("cascade", "second", Some(second), &store.stats()?);
        assert_eq!(second, 0);
        assert_eq!(store.stats()?.retired_resources, 0);
        Ok(())
    }

    #[test]
    fn detaching_and_reclaiming_in_one_scope_also_reports_zero() -> Result<()> {
        let mut store = store()?;
        let app = root::create(&mut store, ())?;
        app.update(&mut store, |s| s.branches().attach_payload(b"child bytes"))?;
        let returned = app.update(&mut store, |s| {
            s.branches().detach_payload()?;
            s.branches().reclaim(64)
        })?;
        log(
            "same_scope",
            "detached_and_reclaimed",
            Some(returned),
            &store.stats()?,
        );
        assert_eq!(returned, 0);
        assert_eq!(store.stats()?.retired_resources, 1);
        Ok(())
    }

    #[test]
    fn documented_raw_write_loop_drains_across_finalization_boundaries() -> Result<()> {
        let mut store = store()?;
        let app = root::create(&mut store, ())?;
        app.update(&mut store, |s| s.branches().attach_payload(b"child bytes"))?;
        app.update(&mut store, |s| s.branches().detach_payload())?;
        let owner =
            cdk_rsx_store::module::Module::<root::memory::v1::Memory>::open(&store)?.owner();
        let mut returns = Vec::new();
        for round in 0..8 {
            let returned = store.write(owner, |w| w.reclaim_step(64))?;
            log(
                "raw_loop",
                &round.to_string(),
                Some(returned),
                &store.stats()?,
            );
            returns.push(returned);
            if returned == 0 {
                break;
            }
        }
        assert_eq!(returns.last(), Some(&0));
        assert_eq!(store.stats()?.retired_resources, 0);
        assert!(returns[..returns.len() - 1].iter().all(|&n| n > 0));
        Ok(())
    }

    #[test]
    fn an_explicit_reclaim_must_preserve_later_reattachment_in_the_same_scope() -> Result<()> {
        let mut store = store()?;
        let app = root::create(&mut store, ())?;
        app.update(&mut store, |s| s.branches().attach_payload(b"child bytes"))?;
        let before = app.read(&store, |s| s.branches().payload_identity())?;
        let returned = app.update(&mut store, |s| {
            s.branches().detach_reclaim_reattach_payload()
        })?;
        let after = app.read(&store, |s| s.branches().payload_identity())?;
        log(
            "move",
            "detach_reclaim_reattach",
            Some(returned),
            &store.stats()?,
        );
        assert_eq!(before, after);
        assert_eq!(returned, 0);
        assert_eq!(store.stats()?.retired_resources, 0);
        // The retained attachment still owns its child and Blob.
        let before_detach = store.stats()?.live_resources;
        app.update(&mut store, |s| s.branches().detach_payload())?;
        assert_eq!(store.stats()?.live_resources, before_detach - 1);
        assert_eq!(store.stats()?.retired_resources, 1);
        Ok(())
    }

    #[test]
    fn business_rejection_preserves_data_while_automatic_maintenance_commits() -> Result<()> {
        let mut store = store()?;
        let app = root::create(&mut store, ())?;
        app.update(&mut store, |s| s.branches().replace_blob(&[1; 128]))?;
        app.update(&mut store, |s| s.branches().replace_blob(&[2; 4096]))?;
        let before = app.read(&store, |s| s.branches().blob_snapshot())?;
        let stats_before = store.stats()?;
        log("rejection", "before", None, &stats_before);
        assert_eq!(stats_before.retired_resources, 1);

        // Business rejection is reply data inside the outer Store Result.
        let outcome = app.update(&mut store, |s| s.branches().forbidden_edit())?;
        assert_eq!(outcome, Err(super::branches::DomainError::Forbidden));
        let after = app.read(&store, |s| s.branches().blob_snapshot())?;
        let stats_after = store.stats()?;
        log("rejection", "after", None, &stats_after);
        assert_eq!(before, after);
        assert_eq!(stats_after.retired_resources, 0);
        assert!(stats_after.allocated_bytes < stats_before.allocated_bytes);
        println!("case=rejection logical_identity_bytes_revision_unchanged=true");
        Ok(())
    }
}
