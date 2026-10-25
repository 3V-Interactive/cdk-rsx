use crate::root::App;
use cdk_rsx_store::Store;
#[test]
fn nested_modules_rebind_and_checkout_uses_one_scope() {
    let store = Store::default();
    let app = App::install(&store).unwrap();
    app.with(|view| {
        assert!(view.branches().open(9)?);
        assert!(view.branches().put(9, 44, 100, 8)?);
        assert!(view.settings().set_tax(500)?);
        Ok(())
    })
    .unwrap();
    assert_eq!(
        app.with(|view| view.checkout().buy(9, 44, 3)).unwrap(),
        Some(315)
    );
    assert_eq!(
        app.read(|view| view.branches().get(9, 44))
            .unwrap()
            .unwrap()
            .stock,
        5
    );
    assert_eq!(
        app.with(|view| view.checkout().buy(9, 44, 6)).unwrap(),
        None
    );
    drop(app);
    let app = App::open(&store).unwrap();
    assert_eq!(app.read(|view| view.settings().tax()).unwrap(), 500);
    assert_eq!(app.read(|view| view.branches().ids()).unwrap(), vec![9]);
    assert!(app.with(|view| view.branches().close(9)).unwrap());
    assert!(app.with(|view| view.branches().open(9)).unwrap());
    assert_eq!(app.read(|view| view.branches().get(9, 44)).unwrap(), None);
}
#[test]
fn admission_and_overflow_reject_before_changing_stock() {
    let store = Store::default();
    let app = App::install(&store).unwrap();
    app.with(|view| {
        for branch in 0..32 {
            assert!(view.branches().open(branch)?);
        }
        assert!(!view.branches().open(32)?);
        assert!(!view.settings().set_tax(10_001)?);
        assert!(view.settings().set_tax(10_000)?);
        assert!(view.branches().put(0, 1, u64::MAX, 1)?);
        Ok(())
    })
    .unwrap();
    assert_eq!(app.with(|view| view.checkout().buy(0, 1, 1)).unwrap(), None);
    assert_eq!(
        app.read(|view| view.branches().get(0, 1))
            .unwrap()
            .unwrap()
            .stock,
        1
    );
}
