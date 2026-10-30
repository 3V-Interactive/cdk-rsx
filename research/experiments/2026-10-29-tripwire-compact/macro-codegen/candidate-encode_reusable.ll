define internal fastcc void @_RNvCsktRAncOCxor_7codegen15encode_reusable(ptr dead_on_unwind noalias nofree noundef nonnull writable writeonly align 8 captures(none) dereferenceable(16) initializes((0, 9)) %_0, ptr noalias nofree noundef nonnull readonly captures(none) %first.0, i64 noundef range(i64 0, -9223372036854775808) %first.1, ptr noalias nofree noundef nonnull readonly captures(none) %last.0, i64 noundef range(i64 0, 4097) %last.1, ptr noalias nofree noundef nonnull %storage.0, i64 noundef range(i64 0, -9223372036854775808) %storage.1) unnamed_addr #5 !guid !153 {
start:
  tail call void @llvm.experimental.noalias.scope.decl(metadata !154)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !157)
  %_2.i.i = icmp samesign ugt i64 %first.1, 4096
  br i1 %_2.i.i, label %bb13.i, label %bb14.i

bb13.i:                                           ; preds = %start
  %0 = getelementptr inbounds nuw i8, ptr %_0, i64 8
  store i8 0, ptr %0, align 8, !alias.scope !154, !noalias !159
  store ptr null, ptr %_0, align 8, !alias.scope !154, !noalias !159
  br label %_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs11encode_into.exit

bb14.i:                                           ; preds = %start
  %_46.0.i.i = add nuw nsw i64 %first.1, 23
  %_57.0.i.i = add nuw nsw i64 %last.1, %_46.0.i.i
  %_48.not.i = icmp samesign ugt i64 %_57.0.i.i, %storage.1
  br i1 %_48.not.i, label %bb17.i, label %_RNvMNtCsg4VtBbvtsdK_16cdk_rsx_tripwire7builderINtB2_7BuilderKj11_E6finishCsktRAncOCxor_7codegen.exit.i

bb17.i:                                           ; preds = %bb14.i
  %1 = getelementptr inbounds nuw i8, ptr %_0, i64 8
  store i8 3, ptr %1, align 8, !alias.scope !154, !noalias !159
  store ptr null, ptr %_0, align 8, !alias.scope !154, !noalias !159
  br label %_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs11encode_into.exit

_RNvMNtCsg4VtBbvtsdK_16cdk_rsx_tripwire7builderINtB2_7BuilderKj11_E6finishCsktRAncOCxor_7codegen.exit.i: ; preds = %bb14.i
  %_33.0.i.i = add nuw nsw i64 %first.1, 17
  store i64 -1, ptr %storage.0, align 1, !alias.scope !161, !noalias !164
  %_72.i.i = getelementptr inbounds nuw i8, ptr %storage.0, i64 17
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %_72.i.i, ptr nonnull readonly align 1 %first.0, i64 range(i64 0, 4097) %first.1, i1 false), !alias.scope !165, !noalias !169
  %_89.i.i = getelementptr inbounds nuw i8, ptr %storage.0, i64 8
  %2 = trunc nuw nsw i64 %_33.0.i.i to i32
  %_38.i.i = add nsw i32 %2, -17
  store i32 %_38.i.i, ptr %_89.i.i, align 1, !alias.scope !173, !noalias !177
  %_32.i.i = getelementptr inbounds nuw i8, ptr %storage.0, i64 12
  store i8 0, ptr %_32.i.i, align 1, !alias.scope !180, !noalias !164
  %_72.i42.i = getelementptr inbounds nuw i8, ptr %storage.0, i64 %_33.0.i.i
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(6) %_72.i42.i, ptr noundef nonnull readonly align 1 dereferenceable(6) @alloc_6d44daf22e8424e75fe857a1d4048a82, i64 range(i64 0, 4097) 6, i1 false), !alias.scope !183, !noalias !187
  %_89.i46.i = getelementptr inbounds nuw i8, ptr %storage.0, i64 13
  %3 = trunc nuw nsw i64 %_46.0.i.i to i32
  %_38.i47.i = add nsw i32 %3, -17
  store i32 %_38.i47.i, ptr %_89.i46.i, align 1, !alias.scope !191, !noalias !195
  %_72.i61.i = getelementptr inbounds nuw i8, ptr %storage.0, i64 %_46.0.i.i
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %_72.i61.i, ptr nonnull readonly align 1 %last.0, i64 range(i64 0, 4097) %last.1, i1 false), !alias.scope !198, !noalias !202
  store ptr %storage.0, ptr %_0, align 8, !alias.scope !154, !noalias !159
  %4 = getelementptr inbounds nuw i8, ptr %_0, i64 8
  store i64 %_57.0.i.i, ptr %4, align 8, !alias.scope !154, !noalias !159
  br label %_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs11encode_into.exit

_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs11encode_into.exit: ; preds = %_RNvMNtCsg4VtBbvtsdK_16cdk_rsx_tripwire7builderINtB2_7BuilderKj11_E6finishCsktRAncOCxor_7codegen.exit.i, %bb17.i, %bb13.i
  ret void
}

