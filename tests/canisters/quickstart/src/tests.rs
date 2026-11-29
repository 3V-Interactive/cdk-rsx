use crate::root::App;
use cdk_rsx_store::Store;
#[test]
fn scores_survive_service_rebind_and_root_open() {
    let store = Store::default();
    let app = App::install(&store, (1, 23)).unwrap();
    assert_eq!(app.read(|view| view.scores().get(1)).unwrap(), Some(23));
    app.with(|view| {
        view.scores().put(9, 42)?;
        view.scores().put(17, 13)
    })
    .unwrap();
    assert_eq!(app.read(|view| view.scores().get(9)).unwrap(), Some(42));
    drop(app);
    let app = App::open(&store).unwrap();
    assert_eq!(app.read(|view| view.scores().count()).unwrap(), 3);
    assert_eq!(app.read(|view| view.scores().get(1)).unwrap(), Some(23));
    assert!(app.with(|view| view.scores().remove(9)).unwrap());
    assert!(!app.with(|view| view.scores().remove(9)).unwrap());
    assert_eq!(app.read(|view| view.scores().get(17)).unwrap(), Some(13));
}
