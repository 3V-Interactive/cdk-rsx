// Complete logical identity, with lexicographic table/key ordering supplied by
// the admitted key model. This changes no runtime fields or planner operations.
impl<K: DeepModel<DeepModelTy: OrdLogic>> DeepModel for RowId<K> {
    type DeepModelTy = (creusot_std::logic::Int, K::DeepModelTy);
    #[creusot_std::prelude::logic(open)]
    fn deep_model(self) -> Self::DeepModelTy {
        (self.table.deep_model(), self.key.deep_model())
    }
}
