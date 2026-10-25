
use super::*;
use cdk_rsx_store::MemoryKey;
const KEY: MemoryKey<memory::Memory> = unsafe { MemoryKey::new() };
fn command(job: u64) -> crate::wire::Command {
    crate::wire::Command {
        kind: crate::wire::Kind::Open,
        run: 1u64.into(),
        job: job.into(),
        units: 5u64.into(),
        topic: vec![],
        metadata: cdk_rsx_rechain::idempotency::Metadata {
            memo: Some(vec![0, 255]),
            created_at_time: Some(10),
            expire_at: Some(20),
        },
    }
}
#[test]
fn reopening_keeps_controls_admission_counts_and_exact_retry_evidence() -> Result<()> {
    let store =
        cdk_rsx_common::hylix::initialize(cdk_rsx_store::Store::default(), [0xa9; 32]).unwrap();
    let actor = store.install(&KEY, |cx| Ok(memory::new(cx).unwrap()))?;
    let config = actor.read(|cx, root| Ok(Config::bind(cx, root).unwrap()))?;
    let saved_rejection = actor.with(|cx, _| {
        let view = config.view(cx);
        view.set_telemetry(true).unwrap();
        view.record_admission(true).unwrap();
        view.record_admission(false).unwrap();
        view.reject_next(2).unwrap();
        assert!(view.should_reject(&command(7)).unwrap());
        assert!(view.should_reject(&command(7)).unwrap());
        let data = view.memory.read()?;
        let bytes = &data.faults.rejected;
        assert_eq!(
            bytes.to_transient(),
            cdk_rsx_takt::encode_message(&command(7)).unwrap()
        );
        Ok(cdk_rsx_engine_hylix::encode(bytes))
    })?;
    drop(config);
    drop(actor);
    let actor = store.open(&KEY)?;
    let config = actor.read(|cx, root| Ok(Config::bind(cx, root).unwrap()))?;
    actor.read(|cx, _| {
        let view = config.view(cx);
        assert!(view.telemetry().unwrap());
        assert_eq!(view.admissions().unwrap(), (1, 1));
        assert!(view.retry_bytes_match().unwrap());
        assert_eq!(
            cdk_rsx_engine_hylix::encode(&view.memory.read()?.faults.rejected),
            saved_rejection
        );
        Ok(())
    })?;
    actor.with(|cx, _| {
        let view = config.view(cx);
        assert!(!view.should_reject(&command(7)).unwrap());
        assert!(view.retry_bytes_match().unwrap());
        view.reject_next(1).unwrap();
        assert!(view.should_reject(&command(7)).unwrap());
        assert!(!view.should_reject(&command(8)).unwrap());
        assert!(!view.retry_bytes_match().unwrap());
        Ok(())
    })?;
    Ok(())
}
