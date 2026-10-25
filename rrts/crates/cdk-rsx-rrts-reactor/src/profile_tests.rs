
    use super::*;
    #[test]
    fn boundaries_and_nested_phases_preserve_results() {
        let result = scoped(Operation::Process, |scope| {
            scope.body(|| measure(Phase::Router, || Err::<(), _>("rejected")))
        });
        assert_eq!(result, Err("rejected"));
        let snapshot = snapshot();
        assert!(snapshot.enabled);
        let (_, measured) = snapshot.operations[Operation::Process as usize];
        assert_eq!(measured.entry.count, 1);
        assert_eq!(measured.body.count, 1);
        assert_eq!(measured.exit.count, 1);
        assert_eq!(snapshot.phases[Phase::Router as usize].1.count, 1);
    }
