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
pub struct NullState<K: DeepModel<DeepModelTy: OrdLogic>> {
 pub null_rows:BTreeSet<RowId<K>>,pub nullifies:BTreeSet<Nullify<K>>,pub affected:usize,pub bytes:usize,
}
impl DeepModel for DeleteRule {
 type DeepModelTy=Int;
 #[logic(open)] fn deep_model(self)->Int{pearlite!{match self{DeleteRule::Restrict=>0,DeleteRule::Cascade=>1,DeleteRule::SetNull=>2}}}
}
impl<K: DeepModel<DeepModelTy: OrdLogic>> DeepModel for Dependent<K> {
 type DeepModelTy=((Int,K::DeepModelTy),Int,Int);
 #[logic(open)] fn deep_model(self)->Self::DeepModelTy{(self.row.deep_model(),self.index.deep_model(),self.rule.deep_model())}
}
