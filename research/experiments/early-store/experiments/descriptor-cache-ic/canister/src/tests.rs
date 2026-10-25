use crate::{probe, root};
use cdk_rsx_store::{Result, Store, VecMemory};

#[test]
fn focused_alias_move_stale_scalar_and_bounded_cleanup() -> Result<()> {
    let layout = probe::layout();
    assert!(layout.3 && !layout.4 && layout.5);
    let mut store = Store::format(VecMemory::new())?;
    let app = root::create(&mut store, ())?;
    app.update(&mut store, |app| app.probe().populate(7))?;
    assert_eq!(app.update(&mut store, |app| app.probe().audit())?, (4, 2));
    let initial = app.read(&store, |app| app.probe().snapshot())?;
    assert_eq!(initial.document_bytes, vec![7; 4096]);
    assert_eq!(initial.fallback_sum, 7 * 65536);
    assert_eq!(initial.child_ids[0], initial.child_ids[1]);
    app.update(&mut store, |app| app.probe().detach_one())?;
    assert_eq!(app.update(&mut store, |app| app.probe().audit())?, (2, 1));
    let detached = app.read(&store, |app| app.probe().snapshot())?;
    app.update(&mut store, |app| app.probe().move_last())?;
    assert_eq!(app.read(&store, |app| app.probe().snapshot())?, detached);
    app.update(&mut store, |app| app.probe().set_scalar(999))?;
    assert_eq!(app.read(&store, |app| app.probe().snapshot())?.scalar, 999);
    app.update(&mut store, |app| app.probe().drop_all())?;
    assert_eq!(
        app.read(&store, |app| app.probe().stale_copies_reject())?,
        (true, true)
    );
    while app.reclaim(&mut store, 64)?.pending {}
    let baseline = store.stats()?;
    let mut warmed_blocks = None;
    for _ in 0..3 {
        app.update(&mut store, |app| app.probe().discard_batch(32))?;
        assert!(app.reclaim(&mut store, 0)?.pending);
        let mut turns = 0;
        loop {
            let progress = app.reclaim(&mut store, 1)?;
            assert!(progress.work_units <= 1);
            turns += 1;
            assert!(turns < 1024);
            if !progress.pending {
                break;
            }
        }
        let stats = store.stats()?;
        assert_eq!(stats.live_resources, baseline.live_resources);
        // The first batch can create persistent allocator/index controls.
        // Subsequent identical churn must reuse storage after bounded cleanup.
        if let Some(blocks) = warmed_blocks {
            assert_eq!(stats.allocated_blocks, blocks);
        }
        warmed_blocks = Some(stats.allocated_blocks);
    }
    Ok(())
}

#[test]
fn focused_warm_descriptor_collision_root_retire_and_serial_reuse() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let app = root::create(&mut store, ())?;
    let pair = app.update(&mut store, |app| app.probe().cache_prepare())?;
    let a = pair[0] as u32;
    let b = pair[1] as u32;
    assert_eq!(pair[2] & 63, pair[3] & 63);
    let before = app.update(&mut store, |app| app.probe().cache_touch(a))?;
    app.update(&mut store, |app| app.probe().cache_touch(b))?;
    let changed = app.update(&mut store, |app| app.probe().cache_replace_root(a, 991))?;
    assert_eq!(changed[0], 991);
    assert_ne!(&before[4..], &changed[4..]);
    assert_eq!(
        app.update(&mut store, |app| app.probe().cache_touch(a))?,
        changed
    );
    app.update(&mut store, |app| app.probe().cache_retire(a))?;
    assert!(app.update(&mut store, |app| app.probe().cache_old_rejects())?);
    while app.reclaim(&mut store, 1)?.pending {}
    let reused = app.update(&mut store, |app| app.probe().cache_reuse(a, 1234))?;
    assert_eq!(reused[1], before[1]);
    assert_ne!(reused[2], before[2]);
    assert!(app.update(&mut store, |app| app.probe().cache_old_rejects())?);
    Ok(())
}
