// Owning consumer of the checked implementation, using real std collections.
// Reserve may fail on either call; the result invariant holds on every return.
#[requires(first != second)]
#[requires(4 * creusot_std::std::mem::size_of_logic::<RowId<u64>>() <= usize::MAX@)]
#[ensures(forall<value: RowId<u64>> stdlib::contents(result.1).contains(value.deep_model()) == result.0@.contains(value))]
#[ensures(result.2@ == result.0@.len())]
#[ensures(result.0@.len() <= 2)]
#[ensures(result.4 == Ok(()) || result.4 == Err(Error::Limit) || result.4 == Err(Error::Resource))]
#[ensures(result.4 == Ok(()) ==> result.0@.len() == 2 && result.0@[0] == RowId { table: 0usize, key: first } && result.0@[1] == RowId { table: 0usize, key: second })]
#[ensures(result.4 == Ok(()) ==> result.3@ == 4 * creusot_std::std::mem::size_of_logic::<RowId<u64>>())]
pub fn admit_two_owned(first: u64, second: u64)
    -> (Vec<RowId<u64>>, BTreeSet<RowId<u64>>, usize, usize, Result<()>)
{
    let mut rows = Vec::new();
    let mut visited = BTreeSet::new();
    let null_rows = BTreeSet::new();
    let mut affected = 0usize;
    let mut bytes = 0usize;
    let limits = Limits { rows: 2, edges: usize::MAX, bytes: usize::MAX };
    let first_result = admit_checked(RowId { table: 0, key: first }, &mut rows,
        &mut visited, &null_rows, &mut affected, &mut bytes, limits);
    if let Err(error) = first_result {
        return (rows, visited, affected, bytes, Err(error));
    }
    let outcome = admit_checked(RowId { table: 0, key: second }, &mut rows,
        &mut visited, &null_rows, &mut affected, &mut bytes, limits);
    (rows, visited, affected, bytes, outcome)
}
