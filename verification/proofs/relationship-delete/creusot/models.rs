// Logical identity only. Actual Eq/Ord are source-derived, with the same lawful
// comparator/deep-model behavioral premises as the reviewed B9 std leaves.
impl<K: DeepModel<DeepModelTy: OrdLogic>> DeepModel for RowId<K> {
 type DeepModelTy=(Int,K::DeepModelTy);
 #[logic(open)] fn deep_model(self)->Self::DeepModelTy{(self.table.deep_model(),self.key.deep_model())}
}
impl<K: DeepModel<DeepModelTy: OrdLogic>> DeepModel for Nullify<K> {
 type DeepModelTy=((Int,K::DeepModelTy),Int);
 #[logic(open)] fn deep_model(self)->Self::DeepModelTy{(self.row.deep_model(),self.index.deep_model())}
}
struct NullState<K: DeepModel<DeepModelTy: OrdLogic>> {
 null_rows:BTreeSet<RowId<K>>,nullifies:BTreeSet<Nullify<K>>,affected:usize,bytes:usize,
}
