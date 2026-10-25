use crate::root::App;
use cdk_rsx_store::Store;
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
