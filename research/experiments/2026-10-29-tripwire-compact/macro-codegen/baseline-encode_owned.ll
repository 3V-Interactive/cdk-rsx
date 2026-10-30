define internal fastcc void @_RNvCsktRAncOCxor_7codegen12encode_owned(ptr dead_on_unwind noalias nofree noundef nonnull writable writeonly align 8 captures(none) dereferenceable(24) initializes((0, 9)) %_0, i64 noundef %nonce, ptr noalias nofree noundef nonnull readonly captures(none) %first.0, i64 noundef range(i64 0, -9223372036854775808) %first.1, ptr noalias nofree noundef nonnull readonly captures(none) %last.0, i64 noundef range(i64 0, 4097) %last.1) unnamed_addr #5 personality ptr @rust_eh_personality !guid !84 {
start:
  tail call void @llvm.experimental.noalias.scope.decl(metadata !85)
  %_2.i.i = icmp samesign ugt i64 %first.1, 4096
  br i1 %_2.i.i, label %bb10.i, label %bb11.i

bb10.i:                                           ; preds = %start
  %0 = getelementptr inbounds nuw i8, ptr %_0, i64 8
  store i8 0, ptr %0, align 8, !alias.scope !85, !noalias !88
  store i64 -1, ptr %_0, align 8, !alias.scope !85, !noalias !88
  br label %_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs6encode.exit

bb11.i:                                           ; preds = %start
  %_46.0.i.i = add nuw nsw i64 %first.1, 23
  %_57.0.i.i = add nuw nsw i64 %last.1, %_46.0.i.i
  %1 = tail call noundef ptr @malloc(i64 noundef range(i64 1, 4294967296) %_57.0.i.i) #24, !dbg !90, !noalias !104
  %2 = icmp eq ptr %1, null
  br i1 %2, label %bb12.i, label %bb15.i

bb12.i:                                           ; preds = %bb11.i
  %3 = getelementptr inbounds nuw i8, ptr %_0, i64 8
  store i8 6, ptr %3, align 8, !alias.scope !85, !noalias !88
  store i64 -1, ptr %_0, align 8, !alias.scope !85, !noalias !88
  br label %_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs6encode.exit

bb15.i:                                           ; preds = %bb11.i
  %_33.0.i.i = add nuw nsw i64 %first.1, 17
  %4 = add nsw i64 %_57.0.i.i, -1
  tail call void @llvm.memset.p0.i64(ptr nonnull align 1 %1, i8 0, i64 %4, i1 false), !noalias !111
  %5 = getelementptr i8, ptr %1, i64 %4
  store i8 0, ptr %5, align 1, !noalias !111
  store i64 %nonce, ptr %1, align 1, !alias.scope !116, !noalias !121
  %_72.i.i.i = getelementptr inbounds nuw i8, ptr %1, i64 17
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %_72.i.i.i, ptr nonnull readonly align 1 %first.0, i64 range(i64 0, 4097) %first.1, i1 false), !alias.scope !124, !noalias !128
  %_89.i.i.i = getelementptr inbounds nuw i8, ptr %1, i64 8
  %6 = trunc nuw nsw i64 %_33.0.i.i to i32
  %_38.i.i.i = add nsw i32 %6, -17
  store i32 %_38.i.i.i, ptr %_89.i.i.i, align 1, !alias.scope !132, !noalias !136
  %_32.i.i.i = getelementptr inbounds nuw i8, ptr %1, i64 12
  store i8 0, ptr %_32.i.i.i, align 1, !alias.scope !139, !noalias !121
  %_72.i42.i.i = getelementptr inbounds nuw i8, ptr %1, i64 %_33.0.i.i
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(6) %_72.i42.i.i, ptr noundef nonnull readonly align 1 dereferenceable(6) @alloc_6d44daf22e8424e75fe857a1d4048a82, i64 range(i64 0, 4097) 6, i1 false), !alias.scope !142, !noalias !146
  %_89.i46.i.i = getelementptr inbounds nuw i8, ptr %1, i64 13
  %7 = trunc nuw nsw i64 %_46.0.i.i to i32
  %_38.i47.i.i = add nsw i32 %7, -17
  store i32 %_38.i47.i.i, ptr %_89.i46.i.i, align 1, !alias.scope !150, !noalias !154
  %_72.i61.i.i = getelementptr inbounds nuw i8, ptr %1, i64 %_46.0.i.i
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %_72.i61.i.i, ptr nonnull readonly align 1 %last.0, i64 range(i64 0, 4097) %last.1, i1 false), !alias.scope !157, !noalias !161
  store i64 %_57.0.i.i, ptr %_0, align 8, !alias.scope !85, !noalias !88
  %_16.sroa.4.0._0.sroa_idx.i = getelementptr inbounds nuw i8, ptr %_0, i64 8
  store ptr %1, ptr %_16.sroa.4.0._0.sroa_idx.i, align 8, !alias.scope !85, !noalias !88
  %_16.sroa.5.0._0.sroa_idx.i = getelementptr inbounds nuw i8, ptr %_0, i64 16
  store i64 %_57.0.i.i, ptr %_16.sroa.5.0._0.sroa_idx.i, align 8, !alias.scope !85, !noalias !88
  br label %_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs6encode.exit

_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs6encode.exit: ; preds = %bb15.i, %bb12.i, %bb10.i
  ret void
}

