
use super::*;
const KEY: cdk_rsx_store::MemoryKey<memory::Memory> = unsafe { cdk_rsx_store::MemoryKey::new() };
struct Harness {
    actor: cdk_rsx_store::Actor<memory::Memory>,
    service: Rc<Admissions>,
}
impl Harness {
    fn install(store: &cdk_rsx_store::Store, owner: Principal) -> Self {
        let actor = store
            .install(&KEY, |cx| Ok(memory::new(cx, owner).unwrap()))
            .unwrap();
        Self::bind(actor, owner)
    }
    fn reopen(store: &cdk_rsx_store::Store, owner: Principal) -> Self {
        Self::bind(store.open(&KEY).unwrap(), owner)
    }
    fn bind(actor: cdk_rsx_store::Actor<memory::Memory>, owner: Principal) -> Self {
        let service = actor
            .read(|cx, root| Ok(Admissions::bind(cx, root, owner).unwrap()))
            .unwrap();
        Self { actor, service }
    }
    fn queued(&self) -> u64 {
        self.actor
            .read(|cx, _| Ok(self.service.view(cx).queued().unwrap()))
            .unwrap()
    }
    fn enqueue(
        &self,
        caller: Principal,
        workflow: Workflow,
        args: api::Start,
        at: u64,
    ) -> Outcome<u64> {
        self.actor
            .with(|cx, _| Ok(self.service.view(cx).enqueue(caller, workflow, args, at)))?
    }
    fn process_one(
        &self,
        now: u64,
        start: impl FnOnce(Workflow, Seed, u64) -> Outcome<u64>,
    ) -> Result<Option<bool>> {
        self.actor
            .with(|cx, _| Ok(self.service.view(cx).process_one(now, start)))?
    }
    fn status(&self, caller: Principal, id: u64) -> Result<Option<api::RequestStatus>> {
        self.actor
            .read(|cx, _| Ok(self.service.view(cx).status(caller, id)))?
    }
}
fn args(job: u64) -> api::Start {
    api::Start {
        run: 1u64.into(),
        job: job.into(),
        left: Principal::anonymous(),
        right: Principal::anonymous(),
        child: Principal::anonymous(),
        units: 1u64.into(),
        delay_millis: 17u64.into(),
    }
}
#[test]
fn delayed_admission_reopen_preserves_fifo_receipt_and_starts_clocks_at_admission() {
    let store =
        cdk_rsx_common::hylix::initialize(cdk_rsx_store::Store::default(), [0xa9; 32]).unwrap();
    let owner = Principal::anonymous();
    let admissions = Harness::install(&store, owner);
    assert_eq!(
        admissions
            .enqueue(owner, Workflow::Local, args(2), 7)
            .unwrap(),
        Ok(1)
    );
    assert_eq!(
        admissions
            .enqueue(owner, Workflow::Relay, args(3), 8)
            .unwrap(),
        Ok(2)
    );
    drop(admissions);
    let admissions = Harness::reopen(&store, owner);
    assert_eq!(admissions.queued(), 2);
    let now = 25 * 60 * 60 * 1_000_000_000;
    assert_eq!(
        admissions
            .process_one(now, |kind, seed, at| {
                assert_eq!(kind, Workflow::Local);
                assert_eq!(seed.job, 2);
                assert_eq!(seed.created_at, now);
                assert_eq!(seed.wake_at, now + 17_000_000);
                assert_eq!(seed.expires_at, now + 23 * 60 * 60 * 1_000_000_000);
                assert_eq!(at, now);
                Ok(Ok(71))
            })
            .unwrap(),
        Some(true)
    );
    assert!(matches!(
        admissions.status(owner, 1).unwrap(),
        Some(api::RequestStatus::Started { received_at: 7, .. })
    ));
    admissions
        .process_one(now, |kind, seed, _| {
            assert_eq!(kind, Workflow::Relay);
            assert_eq!(seed.job, 3);
            Ok(Err(Problem::Busy))
        })
        .unwrap();
    assert_eq!(admissions.queued(), 0);
    assert!(matches!(
        admissions.status(owner, 2).unwrap(),
        Some(api::RequestStatus::Rejected(Problem::Busy))
    ));
}
#[test]
fn bounds_overflow_and_pending_capacity_reject_before_effects() {
    let owner = Principal::anonymous();
    let store =
        cdk_rsx_common::hylix::initialize(cdk_rsx_store::Store::default(), [0xa9; 32]).unwrap();
    let admissions = Harness::install(&store, owner);
    let mut bad = args(0);
    bad.delay_millis = 60_001u64.into();
    assert_eq!(
        admissions.enqueue(owner, Workflow::Local, bad, 0).unwrap(),
        Err(Problem::Busy)
    );
    for _ in 0..MAX_PENDING {
        assert!(
            admissions
                .enqueue(owner, Workflow::Local, args(1), 0)
                .unwrap()
                .is_ok()
        );
    }
    assert_eq!(
        admissions
            .enqueue(owner, Workflow::Local, args(1), 0)
            .unwrap(),
        Err(Problem::Busy)
    );
    assert_eq!(
        admissions
            .process_one(u64::MAX, |_, _, _| panic!(
                "overflow must reject before effect"
            ))
            .unwrap(),
        Some(false)
    );
    assert!(
        admissions
            .enqueue(owner, Workflow::Local, args(1), 0)
            .unwrap()
            .is_ok()
    );
}
