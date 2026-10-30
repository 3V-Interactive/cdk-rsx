#[test]
fn staged_cohort_checks_exact_batch_and_refuses_replacement() {
    use cdk_rsx_compression_lz4::block;
    super::install(()).unwrap();
    let raw = b"0123456789abcdef0123456789abcdef".repeat(64);
    let mut encoded = vec![0; block::get_maximum_output_size(raw.len())];
    let length = block::compress_into(&raw, &mut encoded).unwrap();
    encoded.truncate(length);
    let setup = super::with(|app| app.bench().setup(raw.clone(), 8, 1, 15, 15, false));
    assert!(setup.ok, "{}", setup.error);
    assert_eq!(setup.output_slots, 8);
    let occupied = super::with(|app| app.bench().setup(vec![], 1, 0, 0, 0, false));
    assert!(!occupied.ok);
    assert!(super::with(|app| app
        .bench()
        .reference(setup.fixture_id, encoded.clone())));
    assert!(!super::with(|app| app
        .bench()
        .reference(setup.fixture_id, encoded)));
    for _ in 0..2 {
        let report = super::with(|app| app.bench().run(setup.fixture_id, false, 0));
        assert!(report.ok);
        assert_eq!(report.logical_operations, 8);
        assert_eq!(report.verified_outputs, 8);
        assert_eq!(report.written, vec![raw.len() as u32; 8]);
        assert_eq!(report.logical_input_bytes, raw.len() as u64 * 8);
        assert!(report.full_cohort_checked);
        assert_eq!(
            &*super::read(|app| app.bench().sample(setup.fixture_id)),
            &raw
        );
    }
    super::with(|app| app.bench().clear());
    let setup = super::with(|app| app.bench().setup(raw.clone(), 500, 0, 0, 0, true));
    assert!(setup.ok);
    assert_eq!(setup.output_slots, 1);
    let report = super::with(|app| app.bench().run(setup.fixture_id, false, 0));
    assert!(report.ok);
    assert_eq!(report.verified_outputs, 1);
    assert_eq!(report.written.len(), 500);
    assert!(!report.full_cohort_checked);
    super::with(|app| app.bench().clear());
    assert!(!super::read(|app| app.bench().footprint()).active_fixture);
}
