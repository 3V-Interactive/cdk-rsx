#![allow(dead_code)]

// Compile the production module itself, including its private helpers. Cargo
// kani must run this library without --tests: the SDK's cfg(test) modules are
// ordinary native tests and are outside this verification crate's scope.
#[cfg(kani)]
#[path = "../../../../../cdk-rsx/ver1/crates/cdk-rsx-platform/src/memory/page_pool.rs"]
mod page_pool;

#[cfg(kani)]
mod proofs {
    #[cfg(feature = "full-validation")]
    use super::page_pool::ROOT_BYTES;
    use super::page_pool::{
        Backing, Config, HEADER_OFFSET, Owner, PAGE_BYTES, Pool, PoolError, Run,
    };
    use core::{
        ops::Range,
        ptr::{self, NonNull},
    };
    use std::alloc::{Layout, alloc_zeroed, dealloc, handle_alloc_error};

    const ARENA_PAGES: usize = 70;
    const PROTECTED: Run = Run {
        start: 32,
        count: 2,
    };
    const CONFIG: Config = Config {
        reserved_pages: 1,
        max_pages: ARENA_PAGES,
        alignment_origin: 0,
        protected: Some(PROTECTED),
    };

    // Own raw storage without a 65,536-element aggregate initializer/copy in the
    // verifier. The allocation's Layout supplies explicit page alignment. No
    // reference into the bytes aliases production writes through control_ptr.
    struct ControlPage(NonNull<u8>);

    impl ControlPage {
        fn layout() -> Layout {
            Layout::from_size_align(PAGE_BYTES, PAGE_BYTES).unwrap()
        }

        fn new() -> Self {
            let pointer = unsafe { alloc_zeroed(Self::layout()) };
            let Some(pointer) = NonNull::new(pointer) else {
                handle_alloc_error(Self::layout());
            };
            Self(pointer)
        }
    }

    impl Drop for ControlPage {
        fn drop(&mut self) {
            unsafe { dealloc(self.0.as_ptr(), Self::layout()) };
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct ZeroEvent {
        start: usize,
        end: usize,
    }

    // This is a control-metadata provider, not a payload-memory implementation.
    // Logical pages model growth; zero() checks and records the requested range.
    // Actual payload allocation, zeroing and preservation are separate provider
    // obligations, explicitly excluded from these proofs.
    struct KaniBacking {
        control: ControlPage,
        pages: usize,
        limit: usize,
        grow_calls: usize,
        zero_calls: usize,
        last_zero: Option<ZeroEvent>,
    }

    impl KaniBacking {
        fn new(limit: usize) -> Self {
            Self {
                control: ControlPage::new(),
                pages: 1,
                limit,
                grow_calls: 0,
                zero_calls: 0,
                last_zero: None,
            }
        }
    }

    unsafe impl Backing for KaniBacking {
        fn control_ptr(&self) -> *mut u8 {
            self.control.0.as_ptr()
        }

        fn pages(&self) -> usize {
            self.pages
        }

        fn grow_to(&mut self, pages: usize) -> bool {
            self.grow_calls += 1;
            if pages > self.limit {
                return false;
            }
            self.pages = self.pages.max(pages);
            true
        }

        unsafe fn zero(&mut self, bytes: Range<usize>) {
            assert!(bytes.start <= bytes.end);
            assert!(bytes.start >= PAGE_BYTES);
            assert!(bytes.end <= self.pages * PAGE_BYTES);
            assert_eq!(bytes.start % PAGE_BYTES, 0);
            assert_eq!(bytes.end % PAGE_BYTES, 0);
            self.zero_calls += 1;
            self.last_zero = Some(ZeroEvent {
                start: bytes.start,
                end: bytes.end,
            });
        }
    }

    #[derive(Clone, Copy)]
    struct Live {
        owner: Owner,
        run: Run,
    }

    type Model = [Option<Live>; 3];

    fn disjoint(a: Run, b: Run) -> bool {
        a.start + a.count <= b.start || b.start + b.count <= a.start
    }

    fn in_run(run: Run, page: usize) -> bool {
        run.start <= page && page < run.start + run.count
    }

    fn symbolic_probe() -> usize {
        let probe = kani::any::<u8>() as usize;
        kani::assume(probe < ARENA_PAGES);
        probe
    }

    fn symbolic_owner() -> Owner {
        if kani::any() {
            Owner::Runtime
        } else {
            Owner::Store
        }
    }

    fn symbolic_count(max: u8) -> usize {
        let count: u8 = kani::any();
        kani::assume(count > 0 && count <= max);
        count as usize
    }

    fn initialize(config: Config, limit: usize) -> (Pool<KaniBacking>, *mut u8) {
        let backing = KaniBacking::new(limit);
        let control = backing.control_ptr();
        let pool = unsafe { Pool::initialize(backing, config) }.unwrap();
        (pool, control)
    }

    // The oracle records successful runs, rather than reproducing the pool's
    // search, owner-bit operations or boundary-summary implementation.
    fn check_model(pool: &Pool<KaniBacking>, model: &Model, probe: usize) {
        assert!(pool.committed_pages() >= PROTECTED.start + PROTECTED.count);
        assert!(pool.committed_pages() <= ARENA_PAGES);
        let mut expected = if probe < CONFIG.reserved_pages {
            Some(Live {
                owner: Owner::Control,
                run: Run {
                    start: 0,
                    count: CONFIG.reserved_pages,
                },
            })
        } else if in_run(PROTECTED, probe) {
            Some(Live {
                owner: Owner::Control,
                run: PROTECTED,
            })
        } else {
            None
        };
        let mut runtime = 0;
        let mut store = 0;
        for live in model.iter().flatten() {
            match live.owner {
                Owner::Runtime => runtime += live.run.count,
                Owner::Store => store += live.run.count,
                Owner::Control => unreachable!(),
            }
            assert!(live.run.start >= CONFIG.reserved_pages);
            assert!(live.run.start + live.run.count <= pool.committed_pages());
            assert!(disjoint(live.run, PROTECTED));
            if in_run(live.run, probe) {
                assert!(expected.is_none());
                expected = Some(*live);
            }
            assert!(pool.contains(live.owner, live.run.start..live.run.start + live.run.count));
            assert_eq!(pool.containing(live.owner, live.run.start), Some(live.run));
            assert_eq!(
                pool.containing(live.owner, live.run.start + live.run.count - 1),
                Some(live.run)
            );
        }
        for owner in [Owner::Runtime, Owner::Store, Owner::Control] {
            let wanted = expected
                .filter(|live| live.owner == owner)
                .map(|live| live.run);
            assert_eq!(pool.containing(owner, probe), wanted);
            assert_eq!(pool.contains(owner, probe..probe + 1), wanted.is_some());
        }
        assert_eq!(pool.allocated_pages(Owner::Runtime), runtime);
        assert_eq!(pool.allocated_pages(Owner::Store), store);
        assert_eq!(
            pool.allocated_pages(Owner::Control),
            CONFIG.reserved_pages + PROTECTED.count
        );
    }

    fn claim_recorded(
        pool: &mut Pool<KaniBacking>,
        control: *mut u8,
        model: &mut Model,
        slot: usize,
        probe: usize,
    ) {
        let count = symbolic_count(35);
        let alignment = 1usize << (kani::any::<u8>() % 4);
        let owner = symbolic_owner();
        let committed = pool.committed_pages();
        // Quantifying one independent byte checks whole-control-image equality
        // on failure without copying or unrolling a 64KiB comparison loop.
        let byte = kani::any::<u16>() as usize;
        let before = unsafe { ptr::read(control.add(byte)) };
        match pool.claim(owner, count, alignment) {
            Ok(run) => {
                assert_eq!(run.count, count);
                assert_eq!((CONFIG.alignment_origin + run.start) % alignment, 0);
                assert!(run.start >= CONFIG.reserved_pages);
                assert!(run.start + run.count <= ARENA_PAGES);
                assert_eq!(pool.committed_pages(), committed.max(run.start + count));
                assert!(disjoint(run, PROTECTED));
                for other in model.iter().flatten() {
                    assert!(disjoint(run, other.run));
                }
                assert!(model[slot].is_none());
                model[slot] = Some(Live { owner, run });
            }
            Err(error) => {
                assert_eq!(error, PoolError::Exhausted);
                assert_eq!(pool.committed_pages(), committed);
                assert_eq!(unsafe { ptr::read(control.add(byte)) }, before);
            }
        }
        check_model(pool, model, probe);
    }

    #[kani::proof]
    #[kani::unwind(96)]
    fn bounded_claim_release_history_preserves_partition() {
        let (mut pool, control) = initialize(CONFIG, ARENA_PAGES);
        let mut model: Model = [None; 3];
        let probe = symbolic_probe();
        check_model(&pool, &model, probe);
        claim_recorded(&mut pool, control, &mut model, 0, probe);
        claim_recorded(&mut pool, control, &mut model, 1, probe);
        kani::cover!(
            model[0].is_some() && model[1].is_some(),
            "two live payload runs"
        );
        let release_slot = if kani::any() { 0 } else { 1 };
        if let Some(live) = model[release_slot] {
            unsafe { pool.release(live.owner, live.run) }.unwrap();
            model[release_slot] = None;
            check_model(&pool, &model, probe);
        }
        claim_recorded(&mut pool, control, &mut model, 2, probe);
        kani::cover!(
            model[2].is_some_and(|live| live.run.start >= 34),
            "payload allocated above protected run"
        );
    }

    #[kani::proof]
    #[kani::unwind(96)]
    fn word_boundaries_preserve_exact_runs_and_protected_pages() {
        let (mut pool, _) = initialize(CONFIG, ARENA_PAGES);
        let low = pool.claim(Owner::Runtime, 31, 1).unwrap();
        let high = pool.claim(Owner::Store, 35, 1).unwrap();
        assert_eq!(
            low,
            Run {
                start: 1,
                count: 31
            }
        );
        assert_eq!(
            high,
            Run {
                start: 34,
                count: 35
            }
        );
        let mut model = [
            Some(Live {
                owner: Owner::Runtime,
                run: low,
            }),
            Some(Live {
                owner: Owner::Store,
                run: high,
            }),
            None,
        ];
        let probe = symbolic_probe();
        check_model(&pool, &model, probe);
        unsafe { pool.release(Owner::Runtime, low) }.unwrap();
        model[0] = None;
        check_model(&pool, &model, probe);
        let reused = pool.claim(Owner::Store, 31, 1).unwrap();
        assert_eq!(reused, low);
        model[0] = Some(Live {
            owner: Owner::Store,
            run: reused,
        });
        check_model(&pool, &model, probe);
        kani::cover!(probe == 64, "boundary table word crossing is reachable");
    }

    #[kani::proof]
    #[kani::unwind(96)]
    fn growth_failure_preserves_control_and_distinguished_live_run() {
        let (mut pool, control) = initialize(CONFIG, 34);
        let live = pool.claim(Owner::Runtime, 31, 1).unwrap();
        let byte = kani::any::<u16>() as usize;
        let before = unsafe { ptr::read(control.add(byte)) };
        assert_eq!(pool.claim(Owner::Store, 1, 1), Err(PoolError::Exhausted));
        assert_eq!(unsafe { ptr::read(control.add(byte)) }, before);
        assert_eq!(pool.containing(Owner::Runtime, 1), Some(live));
        assert_eq!(pool.containing(Owner::Runtime, 31), Some(live));
        assert_eq!(pool.containing(Owner::Store, 1), None);
        assert_eq!(
            pool.containing(Owner::Control, 0),
            Some(Run { start: 0, count: 1 })
        );
        assert_eq!(pool.containing(Owner::Control, 32), Some(PROTECTED));
        assert_eq!(pool.committed_pages(), 34);
        let backing = pool.into_backing();
        assert_eq!(backing.pages, 34);
        assert_eq!(backing.grow_calls, 2);
        assert_eq!(backing.zero_calls, 0);
    }

    #[kani::proof]
    #[kani::unwind(96)]
    fn rejected_claims_and_releases_do_not_change_control() {
        let (mut pool, control) = initialize(CONFIG, ARENA_PAGES);
        let live = pool.claim(Owner::Runtime, 31, 1).unwrap();
        let byte = kani::any::<u16>() as usize;
        let before = unsafe { ptr::read(control.add(byte)) };
        let invalid = kani::any::<u8>() % 6;
        let result = match invalid {
            0 => pool.claim(Owner::Control, 1, 1).map(|_| ()),
            1 => pool.claim(Owner::Store, 0, 1).map(|_| ()),
            2 => pool.claim(Owner::Store, 1, 3).map(|_| ()),
            // These intentionally exercise the documented rejection branches;
            // ordinary release histories above use only exact live runs.
            3 => unsafe { pool.release(Owner::Store, live) },
            4 => unsafe {
                pool.release(
                    Owner::Runtime,
                    Run {
                        start: 1,
                        count: 30,
                    },
                )
            },
            _ => unsafe {
                pool.release(
                    Owner::Runtime,
                    Run {
                        start: 2,
                        count: 30,
                    },
                )
            },
        };
        assert_eq!(result, Err(PoolError::Invalid));
        assert_eq!(unsafe { ptr::read(control.add(byte)) }, before);
        check_model(
            &pool,
            &[
                Some(Live {
                    owner: Owner::Runtime,
                    run: live,
                }),
                None,
                None,
            ],
            symbolic_probe(),
        );
    }

    #[kani::proof]
    #[kani::unwind(96)]
    fn recycled_store_zero_request_is_exactly_the_previously_committed_prefix() {
        let config = Config {
            protected: None,
            ..CONFIG
        };
        let (mut pool, _) = initialize(config, ARENA_PAGES);
        let old_count = symbolic_count(68);
        let new_count = symbolic_count(68);
        let old = pool.claim(Owner::Runtime, old_count, 1).unwrap();
        assert_eq!(old.start, 1);
        unsafe { pool.release(Owner::Runtime, old) }.unwrap();
        let store = pool.claim(Owner::Store, new_count, 1).unwrap();
        assert_eq!(
            store,
            Run {
                start: 1,
                count: new_count
            }
        );
        assert_eq!(pool.containing(Owner::Store, new_count), Some(store));
        let backing = pool.into_backing();
        assert_eq!(backing.pages, 1 + old_count.max(new_count));
        assert_eq!(backing.zero_calls, 1);
        assert_eq!(
            backing.last_zero,
            Some(ZeroEvent {
                start: PAGE_BYTES,
                end: (1 + old_count.min(new_count)) * PAGE_BYTES,
            })
        );
        kani::cover!(new_count > old_count, "Store reuse also grows new pages");
        kani::cover!(
            new_count < old_count,
            "Store reuse zeros only its own prefix"
        );
    }

    #[kani::proof]
    #[kani::unwind(96)]
    fn corrupt_header_recovery_rejects_before_any_write() {
        let (mut pool, control) = initialize(CONFIG, ARENA_PAGES);
        let live = pool.claim(Owner::Runtime, 31, 1).unwrap();
        // Deliberately corrupt the saved committed-page complement. This fails
        // before validate() starts its full fixed-capacity table scan.
        unsafe { ptr::write_unaligned(control.add(HEADER_OFFSET + 8).cast::<u64>(), 0) };
        let byte = kani::any::<u16>() as usize;
        let before = unsafe { ptr::read(control.add(byte)) };
        assert_eq!(pool.recover_runtime(), Err(PoolError::Corrupt));
        assert_eq!(unsafe { ptr::read(control.add(byte)) }, before);
        assert_eq!(pool.containing(Owner::Runtime, 17), Some(live));
        let backing = pool.into_backing();
        assert_eq!(backing.pages, 34);
        assert_eq!(backing.grow_calls, 1);
        assert_eq!(backing.zero_calls, 0);
    }

    // Successful recovery cannot be honestly bounded by 70: production
    // validate() traverses every one of its 98,304 metadata slots. This harness
    // is opt-in because that complete scan may be expensive for CBMC.
    #[cfg(feature = "full-validation")]
    #[kani::proof]
    #[kani::unwind(98305)]
    fn recovery_reclaims_only_runtime_and_preserves_store_control_and_roots() {
        let (mut pool, control) = initialize(CONFIG, ARENA_PAGES);
        pool.install_store().unwrap();
        let low = pool.claim(Owner::Runtime, 31, 1).unwrap();
        let store = pool.claim(Owner::Store, 35, 1).unwrap();
        let high = pool.claim(Owner::Runtime, 1, 1).unwrap();
        assert_eq!(low.start, 1);
        assert_eq!(high.start, 69);
        // Store roots are arbitrary retained content, not an all-zero fixture.
        let roots: [u8; ROOT_BYTES] = kani::any();
        unsafe { ptr::copy_nonoverlapping(roots.as_ptr(), control, ROOT_BYTES) };
        let root_byte = kani::any::<u16>() as usize;
        kani::assume(root_byte < ROOT_BYTES);
        let before_root = unsafe { ptr::read(control.add(root_byte)) };
        pool.recover_runtime().unwrap();
        assert!(pool.installed().unwrap());
        assert_eq!(unsafe { ptr::read(control.add(root_byte)) }, before_root);
        check_model(
            &pool,
            &[
                None,
                Some(Live {
                    owner: Owner::Store,
                    run: store,
                }),
                None,
            ],
            symbolic_probe(),
        );
        let backing = pool.into_backing();
        assert_eq!(backing.pages, 70);
        assert_eq!(backing.grow_calls, 3);
        assert_eq!(backing.zero_calls, 0);
    }
}
