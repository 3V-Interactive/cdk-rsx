// These are native actual-source checks, not Kani proofs of the full planner.
#[test]
fn cascade_masks_complete_closure() {
    use DeleteRule::Cascade;
    for mask in 0u8..64 {
        let mut graph = OwnedGraph { present: [true; 4], edges: [
            edge(0,1,0,Cascade), edge(0,2,0,Cascade), edge(1,3,0,Cascade),
            edge(2,3,0,Cascade), edge(3,0,0,Cascade), edge(3,2,0,Cascade),
        ] };
        let mut reach = [[false; 4]; 4];
        for i in 0..4 { reach[i][i] = true; }
        for i in 0..6 {
            graph.edges[i].enabled = mask & (1 << i) != 0;
            if graph.edges[i].enabled { reach[graph.edges[i].parent][graph.edges[i].child] = true; }
        }
        // Independent relational transitive closure; never used by actual plan.
        for k in 0..4 { for i in 0..4 { for j in 0..4 {
            reach[i][j] = reach[i][j] || (reach[i][k] && reach[k][j]);
        } } }
        let snapshot = graph.clone();
        let result = planner::plan(&graph, [row(0)], generous()).unwrap();
        assert_unique(&result);
        for i in 0..4 { assert_eq!(result.rows().contains(&row(i)), reach[0][i]); }
        assert_eq!(result.logical_bytes(), row_charge() * result.len());
        assert!(result.nullifies().is_empty());
        assert_eq!(graph, snapshot);
    }
}
#[test]
fn grouped_nullifications_and_deleted_filter() {
    let graph = transient();
    let snapshot = graph.clone();
    let result = planner::plan(&graph, [row(0)], generous()).unwrap();
    assert_unique(&result);
    assert_eq!(result.rows(), [row(0), row(2)]);
    assert_eq!(result.nullifies(), [planner::Nullify { row: row(3), index: 0 }, planner::Nullify { row: row(3), index: 1 }]);
    assert_eq!(result.logical_bytes(), transient_bytes());
    assert_eq!(graph, snapshot);
}
#[test]
fn exact_row_edge_byte_budgets() {
    let expected = transient_bytes();
    for rows in 0..=4 { for edges in 0..=9 {
        for bytes in [0, expected - 1, expected, expected + 1, usize::MAX] {
            let result = planner::plan(&transient(), [row(0)], Limits { rows, edges, bytes });
            let admitted = rows >= 3 && edges >= 8 && bytes >= expected;
            assert_eq!(result.is_ok(), admitted);
            match result {
                Ok(plan) => { assert_unique(&plan); assert_eq!(plan.logical_bytes(), expected); }
                Err(error) => assert_eq!(error, Error::Limit),
            }
        }
    } }
}
#[test]
fn roots_count_before_identity_deduplication() {
    let empty = OwnedGraph { present: [true; 4], edges: [] };
    assert_eq!(planner::plan(&empty, [row(0),row(0)], Limits { rows: 1, edges: 1, bytes: usize::MAX }).unwrap_err(), Error::Limit);
    let plan = planner::plan(&empty, [row(0),row(0)], Limits { rows: 2, edges: 1, bytes: row_charge() }).unwrap();
    assert_eq!(plan.rows(), [row(0)]);
    assert_eq!(plan.logical_bytes(), row_charge());
    assert!(planner::plan(&empty, [], generous()).unwrap().is_empty());
}
#[test]
fn immediate_restrict_including_deleted_identity() {
    let graph = OwnedGraph { present: [true;4], edges: [edge(0,0,0,DeleteRule::Restrict)] };
    assert_eq!(planner::plan(&graph, [row(0)], generous()).unwrap_err(), Error::Restricted { table: 0 });
}
#[test]
fn error_precedence_zero_roots_edges_presence_and_restrict() {
    let graph = OwnedGraph { present: [true,false,false,true], edges: [edge(0,2,0,DeleteRule::Restrict)] };
    assert_eq!(planner::plan(&graph, [row(1)], Limits { rows: 0, edges: 1, bytes: 1 }).unwrap_err(), Error::Limit);
    assert_eq!(planner::plan(&graph, [row(0),row(1)], generous()).unwrap_err(), Error::MissingRow);
    assert_eq!(planner::plan(&graph, [row(0)], generous()).unwrap_err(), Error::Corrupt);
    let graph = OwnedGraph { present: [true,false,false,true], edges: [edge(0,3,0,DeleteRule::Cascade), edge(0,2,0,DeleteRule::Restrict)] };
    assert_eq!(planner::plan(&graph, [row(0)], Limits { rows: 4, edges: 1, bytes: usize::MAX }).unwrap_err(), Error::Limit);
}
struct Swallow;
impl Graph<u8> for Swallow {
    fn exists(&self, _: RowId<u8>) -> Result<bool> { Ok(true) }
    fn incoming(&self, _: RowId<u8>, mut visit: impl FnMut(Dependent<u8>) -> Result<()>) -> Result<()> {
        let _ = visit(Dependent { row: row(2), index: 0, rule: DeleteRule::Restrict });
        let _ = visit(Dependent { row: row(3), index: 1, rule: DeleteRule::Cascade });
        Err(Error::Resource)
    }
}
#[test]
fn callback_refusal_survives_swallowed_callback_and_graph_error() {
    assert_eq!(planner::plan(&Swallow, [row(0)], generous()).unwrap_err(), Error::Restricted { table: 1 });
}
#[test]
fn exact_presence_contract_missing_parent_and_child() {
    let graph = OwnedGraph { present: [true,false,false,false], edges: [edge(0,2,0,DeleteRule::SetNull)] };
    assert_eq!(planner::plan(&graph, [row(1)], generous()).unwrap_err(), Error::MissingRow);
    assert_eq!(planner::plan(&graph, [row(0)], generous()).unwrap_err(), Error::Corrupt);
}
#[test]
fn negative_missed_cascade() {
    let plan = planner::plan(&cycle(), [row(0)], generous()).unwrap();
    assert_eq!(plan.len(), 2);
    assert!(!plan.rows().contains(&row(2)), "NEGATIVE_CONTROL_ASHROOT_MISSED_CASCADE");
}
#[test]
fn negative_duplicate_deleted_row() {
    let plan = planner::plan(&cycle(), [row(0)], generous()).unwrap();
    assert_eq!(plan.rows(), [row(0),row(2)]);
    assert!(plan.rows() == [row(0),row(2),row(0)], "NEGATIVE_CONTROL_ASHROOT_DUPLICATE_ROW");
}
#[test]
fn negative_nullify_deleted() {
    let plan = planner::plan(&transient(), [row(0)], generous()).unwrap();
    assert_unique(&plan);
    assert!(plan.nullifies().iter().any(|edit| edit.row == row(2)), "NEGATIVE_CONTROL_ASHROOT_NULLIFY_DELETED");
}
#[test]
fn negative_final_length_byte_budget() {
    let plan = planner::plan(&transient(), [row(0)], generous()).unwrap();
    let final_records = plan.len() * row_charge() + edit_charge(true) + edit_charge(false);
    assert_eq!(plan.logical_bytes(), transient_bytes());
    assert!(plan.logical_bytes() == final_records, "NEGATIVE_CONTROL_ASHROOT_FINAL_BYTES_ONLY");
}
#[test]
fn negative_graph_error_overrides_refusal() {
    let result = planner::plan(&Swallow, [row(0)], generous()).unwrap_err();
    assert_eq!(result, Error::Restricted { table: 1 });
    assert!(result == Error::Resource, "NEGATIVE_CONTROL_ASHROOT_REFUSAL_OVERWRITTEN");
}
