use super::*;
#[kani::proof]
#[kani::unwind(12)]
fn actual_cycle_probe() {
    let result = planner::plan(&cycle(), [row(0)], generous()).unwrap();
    assert!(result.rows() == [row(0), row(2)]);
    assert!(result.nullifies().is_empty());
    kani::cover!(result.len() == 2, "actual cycle reaches two tables");
}
