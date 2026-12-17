use crate::root::App;
use cdk_rsx::Principal;
use cdk_rsx_store::Store;

#[test]
fn callback_requires_the_same_user_and_the_same_grant() {
    let store = Store::default();
    let app = App::install(&store).unwrap();
    let user = Principal::from_slice(&[42]);
    let peer = Principal::from_slice(&[7]);
    assert_eq!(
        app.with(|v| v.counters().begin_guarded(user)).unwrap(),
        None
    );
    app.with(|v| v.counters().grant_exclusive(user)).unwrap();
    let first = app
        .with(|v| v.counters().begin_guarded(user))
        .unwrap()
        .unwrap();
    assert_eq!(
        app.with(|v| v.counters().begin_guarded(peer)).unwrap(),
        None
    );
    app.with(|v| v.counters().grant_exclusive(peer)).unwrap();
    let second = app
        .with(|v| v.counters().begin_guarded(peer))
        .unwrap()
        .unwrap();
    assert!(
        app.with(|v| v.counters().finish_guarded(peer, second, 2))
            .unwrap()
    );
    app.with(|v| v.counters().grant_exclusive(user)).unwrap();
    drop(app);
    let app = App::open(&store).unwrap();
    assert_eq!(app.read(|v| v.counters().epoch(user)).unwrap(), Some(3));
    assert!(
        !app.with(|v| v.counters().finish_guarded(user, first, 1))
            .unwrap()
    );
    assert_eq!(app.read(|v| v.counters().guarded_value()).unwrap(), 2);
    assert_eq!(
        app.read(|v| v.counters().stats()).unwrap(),
        crate::api::Stats {
            started: 2,
            completed: 2,
            rejected: 1,
            value: 0,
        }
    );
}

#[test]
fn fresh_frames_record_success_rejection_and_service_rebind() {
    let store = Store::default();
    let app = App::install(&store).unwrap();
    app.with(|view| view.counters().begin(19)).unwrap();
    // Model the suspension boundary by ending the first frame completely.
    app.with(|view| view.counters().complete(false)).unwrap();
    app.with(|view| view.counters().begin(23)).unwrap();
    app.with(|view| view.counters().complete(true)).unwrap();
    drop(app);
    let app = App::open(&store).unwrap();
    assert_eq!(
        app.read(|view| view.counters().stats()).unwrap(),
        crate::api::Stats {
            started: 2,
            completed: 2,
            rejected: 1,
            value: 23
        }
    );
}
