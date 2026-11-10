//! Semantic checks for prepared controls, independent of release measurements.
use super::*;
use cdk_rsx_store::{Actor, Store};

fn installed() -> (Actor<Memory>, Components) {
    #[cfg(feature = "hylix")]
    let store = Store::default()
        .with_hylix(
            cdk_rsx_engine_hylix::Arena::format(
                cdk_rsx_platform::memory::VecMemory::new(),
                [94; 32],
            )
            .unwrap(),
        )
        .unwrap();
    #[cfg(not(feature = "hylix"))]
    let store = Store::default();
    #[cfg(feature = "minima")]
    let resources = {
        let arena =
            cdk_rsx_engine_minima::Arena::format(cdk_rsx_platform::memory::VecMemory::new())
                .unwrap();
        Resources::minima(
            arena.root(),
            std::rc::Rc::new(std::cell::RefCell::new(arena)),
        )
        .unwrap()
    };
    #[cfg(not(feature = "minima"))]
    let resources = Resources::default();
    let actor = store
        .install(&memory::KEY, |scope| Ok(create(scope, &resources).unwrap()))
        .unwrap();
    let components = actor
        .read(|scope, root| Ok(Components::bind(scope, root, resources).unwrap()))
        .unwrap();
    (actor, components)
}
fn run(actor: &Actor<Memory>, components: &Components, request: Request) -> Result<Outcome> {
    actor
        .with(|scope, _| Ok(components.view(scope).run(request)))
        .unwrap()
}
fn request(op: u16, key: u64) -> Request {
    Request {
        op,
        key,
        row: api::Row::seeded(key),
        ..Default::default()
    }
}

#[test]
fn primary_composition_and_selected_sets_do_exactly_the_advertised_work() {
    let (actor, components) = installed();
    assert_eq!(
        run(&actor, &components, request(op::PRIMITIVE_PRIMARY, 7))
            .unwrap()
            .changed,
        1
    );
    for id in [9, 3, 7] {
        let mut r = request(op::PRIMITIVE_COMPOSED, id);
        r.row.score = 100;
        assert_eq!(run(&actor, &components, r).unwrap().changed, 5);
    }
    let mut r = request(op::PRIMITIVE_INDEX, 17);
    r.index = 2;
    assert_eq!(run(&actor, &components, r).unwrap().changed, 1);
    actor
        .read(|scope, _| {
            let v = components.view(scope);
            assert_eq!(
                v.page(240, None, 256)
                    .unwrap()
                    .iter()
                    .map(|r| r.0)
                    .collect::<Vec<_>>(),
                vec![7]
            );
            assert_eq!(
                v.page(241, None, 256)
                    .unwrap()
                    .iter()
                    .map(|r| r.0)
                    .collect::<Vec<_>>(),
                vec![3, 7, 9]
            );
            for index in 0..4 {
                assert_eq!(v.index_page(241, index, None, 256).unwrap().len(), 3);
                assert_eq!(
                    v.index_page(246, index, None, 256).unwrap().len(),
                    usize::from(index == 2)
                );
            }
            assert_eq!(
                v.index_page(241, 3, None, 256)
                    .unwrap()
                    .iter()
                    .map(|r| r.1)
                    .collect::<Vec<_>>(),
                vec![3, 7, 9]
            );
            assert_eq!(
                v.index_page(
                    241,
                    3,
                    Some((
                        api::Key {
                            a: 100,
                            ..Default::default()
                        },
                        3
                    )),
                    256
                )
                .unwrap()
                .iter()
                .map(|r| r.1)
                .collect::<Vec<_>>(),
                vec![7, 9]
            );
            Ok(())
        })
        .unwrap();
}
#[test]
fn temporary_unique_representations_agree_without_retaining_rows() {
    let (actor, components) = installed();
    for sought in [0, 19, 99] {
        let mut r = request(op::PRIMITIVE_UNIQUE_MAP, sought);
        r.rows = (0..32).map(|id| (id, api::Row::seeded(id))).collect();
        let map = run(&actor, &components, r.clone()).unwrap();
        r.op = op::PRIMITIVE_UNIQUE_SET;
        assert_eq!(map, run(&actor, &components, r).unwrap());
        assert_eq!(map, Outcome::scalar(if sought < 32 { sought } else { 0 }));
    }
    actor
        .read(|scope, _| {
            let v = components.view(scope);
            assert!(v.page(242, None, 256).unwrap().is_empty());
            assert!(v.page(243, None, 256).unwrap().is_empty());
            Ok(())
        })
        .unwrap();
}

#[test]
fn temporary_unique_build_errors_leave_no_persistent_rows() {
    let (actor, components) = installed();
    for op in [op::PRIMITIVE_UNIQUE_MAP, op::PRIMITIVE_UNIQUE_SET] {
        let mut r = request(op, 1);
        r.rows = (1..32).map(|id| (id, api::Row::seeded(id))).collect();
        r.rows.last_mut().unwrap().1.name = "x".repeat(25);
        assert_eq!(run(&actor, &components, r.clone()), Err(Error::InvalidKey));
        r.rows.last_mut().unwrap().1 = api::Row::seeded(31);
        assert_eq!(run(&actor, &components, r).unwrap(), Outcome::scalar(1));
    }
    actor
        .read(|scope, _| {
            let view = components.view(scope);
            assert!(view.page(242, None, 256).unwrap().is_empty());
            assert!(view.page(243, None, 256).unwrap().is_empty());
            Ok(())
        })
        .unwrap();
}
#[test]
fn sorted_builder_preserves_order_and_rejects_invalid_preconditions_before_mutation() {
    let (actor, components) = installed();
    let mut r = Request {
        op: op::PRIMITIVE_SORTED_BUILD,
        rows: vec![(2, api::Row::seeded(2)), (1, api::Row::seeded(1))],
        ..Default::default()
    };
    assert_eq!(run(&actor, &components, r.clone()), Err(Error::InvalidKey));
    r.rows = (0..513)
        .map(|id| (id * 13, api::Row::seeded(id * 13)))
        .collect();
    assert_eq!(
        run(&actor, &components, r.clone()).unwrap(),
        Outcome::scalar(513)
    );
    assert_eq!(run(&actor, &components, r), Err(Error::DuplicatePrimary));
    actor
        .read(|scope, _| {
            let v = components.view(scope);
            let mut rows = Vec::new();
            let mut after = None;
            loop {
                let page = v.page(244, after, 256).unwrap();
                if page.is_empty() {
                    break;
                }
                after = page.last().map(|r| r.0);
                rows.extend(page);
            }
            assert_eq!(rows.len(), 513);
            for (i, (id, row)) in rows.iter().enumerate() {
                assert_eq!(*id, i as u64 * 13);
                assert_eq!(*row, api::Row::seeded(*id));
            }
            Ok(())
        })
        .unwrap();
}
#[test]
fn validation_and_projection_controls_observe_all_four_keys() {
    let (actor, components) = installed();
    let mut r = request(op::PRIMITIVE_VALIDATE, 27);
    assert_eq!(
        run(&actor, &components, r.clone()).unwrap(),
        Outcome::default()
    );
    r.row.age = 201;
    assert_eq!(run(&actor, &components, r), Err(Error::InvalidKey));
    let r = request(op::PRIMITIVE_PROJECT, 27);
    let mut expected = Outcome::default();
    expected.entry_parts(r.row.age, 0, "", 27);
    expected.entry_parts(0, 0, &r.row.name, 27);
    expected.entry_parts(r.row.country, 0, "", 27);
    expected.entry_parts(r.row.score, 0, "", 27);
    assert_eq!(run(&actor, &components, r).unwrap(), expected);
}
#[cfg(feature = "minima")]
#[test]
fn grouped_slots_restore_duplicate_missing_and_filtered_input_order() {
    let (actor, components) = installed();
    actor
        .with(|scope, _| Ok(components.view(scope).seed(245, 1, 100).unwrap()))
        .unwrap();
    let mut r = Request {
        op: op::PRIMITIVE_GROUPED_READ,
        keys: vec![90, 0, 7, 90, 15, 3, 8],
        visits: 6,
        limit: 4,
        filter: 3,
        ..Default::default()
    };
    let mut expected = Outcome::default();
    for &id in r.keys.iter().take(6) {
        if expected.returned >= 4 {
            break;
        }
        expected.consumed += 1;
        let row = (id >= 1 && id <= 100).then(|| Row::from_input(&api::Row::seeded(id)).unwrap());
        expected.row(id, row.as_ref(), 3);
    }
    assert_eq!(run(&actor, &components, r.clone()).unwrap(), expected);
    r.limit = 0;
    assert_eq!(
        run(&actor, &components, r.clone()).unwrap(),
        Outcome::default()
    );
    r.limit = 4;
    r.visits = 0;
    assert_eq!(run(&actor, &components, r).unwrap(), Outcome::default());
}
