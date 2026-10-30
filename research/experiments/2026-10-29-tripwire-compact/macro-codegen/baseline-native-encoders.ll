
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


define internal fastcc void @_RNvCsktRAncOCxor_7codegen15encode_reusable(ptr dead_on_unwind noalias nofree noundef nonnull writable writeonly align 8 captures(none) dereferenceable(16) initializes((0, 9)) %_0, ptr noalias nofree noundef nonnull readonly captures(none) %first.0, i64 noundef range(i64 0, -9223372036854775808) %first.1, ptr noalias nofree noundef nonnull readonly captures(none) %last.0, i64 noundef range(i64 0, 4097) %last.1, ptr noalias nofree noundef nonnull %storage.0, i64 noundef range(i64 0, -9223372036854775808) %storage.1) unnamed_addr #6 !guid !165 {
start:
  tail call void @llvm.experimental.noalias.scope.decl(metadata !166)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !169)
  %_2.i.i = icmp samesign ugt i64 %first.1, 4096
  br i1 %_2.i.i, label %bb13.i, label %bb14.i

bb13.i:                                           ; preds = %start
  %0 = getelementptr inbounds nuw i8, ptr %_0, i64 8
  store i8 0, ptr %0, align 8, !alias.scope !166, !noalias !171
  store ptr null, ptr %_0, align 8, !alias.scope !166, !noalias !171
  br label %_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs11encode_into.exit

bb14.i:                                           ; preds = %start
  %_46.0.i.i = add nuw nsw i64 %first.1, 23
  %_57.0.i.i = add nuw nsw i64 %last.1, %_46.0.i.i
  %_48.not.i = icmp samesign ugt i64 %_57.0.i.i, %storage.1
  br i1 %_48.not.i, label %bb17.i, label %_RNvMNtCsg4VtBbvtsdK_16cdk_rsx_tripwire7builderINtB2_7BuilderKj11_E6finishCsktRAncOCxor_7codegen.exit.i

bb17.i:                                           ; preds = %bb14.i
  %1 = getelementptr inbounds nuw i8, ptr %_0, i64 8
  store i8 3, ptr %1, align 8, !alias.scope !166, !noalias !171
  store ptr null, ptr %_0, align 8, !alias.scope !166, !noalias !171
  br label %_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs11encode_into.exit

_RNvMNtCsg4VtBbvtsdK_16cdk_rsx_tripwire7builderINtB2_7BuilderKj11_E6finishCsktRAncOCxor_7codegen.exit.i: ; preds = %bb14.i
  %_33.0.i.i = add nuw nsw i64 %first.1, 17
  store i64 -1, ptr %storage.0, align 1, !alias.scope !173, !noalias !176
  %_72.i.i = getelementptr inbounds nuw i8, ptr %storage.0, i64 17
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %_72.i.i, ptr nonnull readonly align 1 %first.0, i64 range(i64 0, 4097) %first.1, i1 false), !alias.scope !177, !noalias !181
  %_89.i.i = getelementptr inbounds nuw i8, ptr %storage.0, i64 8
  %2 = trunc nuw nsw i64 %_33.0.i.i to i32
  %_38.i.i = add nsw i32 %2, -17
  store i32 %_38.i.i, ptr %_89.i.i, align 1, !alias.scope !185, !noalias !189
  %_32.i.i = getelementptr inbounds nuw i8, ptr %storage.0, i64 12
  store i8 0, ptr %_32.i.i, align 1, !alias.scope !192, !noalias !176
  %_72.i42.i = getelementptr inbounds nuw i8, ptr %storage.0, i64 %_33.0.i.i
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(6) %_72.i42.i, ptr noundef nonnull readonly align 1 dereferenceable(6) @alloc_6d44daf22e8424e75fe857a1d4048a82, i64 range(i64 0, 4097) 6, i1 false), !alias.scope !195, !noalias !199
  %_89.i46.i = getelementptr inbounds nuw i8, ptr %storage.0, i64 13
  %3 = trunc nuw nsw i64 %_46.0.i.i to i32
  %_38.i47.i = add nsw i32 %3, -17
  store i32 %_38.i47.i, ptr %_89.i46.i, align 1, !alias.scope !203, !noalias !207
  %_72.i61.i = getelementptr inbounds nuw i8, ptr %storage.0, i64 %_46.0.i.i
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %_72.i61.i, ptr nonnull readonly align 1 %last.0, i64 range(i64 0, 4097) %last.1, i1 false), !alias.scope !210, !noalias !214
  store ptr %storage.0, ptr %_0, align 8, !alias.scope !166, !noalias !171
  %4 = getelementptr inbounds nuw i8, ptr %_0, i64 8
  store i64 %_57.0.i.i, ptr %4, align 8, !alias.scope !166, !noalias !171
  br label %_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs11encode_into.exit

_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs11encode_into.exit: ; preds = %_RNvMNtCsg4VtBbvtsdK_16cdk_rsx_tripwire7builderINtB2_7BuilderKj11_E6finishCsktRAncOCxor_7codegen.exit.i, %bb17.i, %bb13.i
  ret void
}


define internal void @_RNvYNCNvCsktRAncOCxor_7codegen65owned_and_reusable_encoders_match_exact_bytes_for_variable_inputs0INtNtNtCs90G41Ahx1TB_4core3ops8function6FnOnceuE9call_onceB6_(ptr dead_on_unwind noalias nofree noundef writable writeonly sret([24 x i8]) align 8 captures(none) dereferenceable(24) %_0) unnamed_addr #4 personality ptr @rust_eh_personality !guid !919 {
start:
  %_57.i.i = alloca [16 x i8], align 8
  %_43.i.i = alloca [16 x i8], align 8
  %output.i.i = alloca [16 x i8], align 8
  %expected.i.i = alloca [24 x i8], align 8
  %_12.i.i = alloca [8 x i8], align 8
  %_11.i.i = alloca [24 x i8], align 8
  %encoded.i.i = alloca [24 x i8], align 8
  %iter.i.i = alloca [56 x i8], align 8
  tail call void @llvm.experimental.noalias.scope.decl(metadata !920)
  call void @llvm.lifetime.start.p0(ptr nonnull %iter.i.i), !noalias !920
  store i64 0, ptr %iter.i.i, align 8, !noalias !920
  %_1.sroa.4.0.iter.sroa_idx.i.i = getelementptr inbounds nuw i8, ptr %iter.i.i, i64 8
  store i64 5, ptr %_1.sroa.4.0.iter.sroa_idx.i.i, align 8, !noalias !920
  %_1.sroa.5.0.iter.sroa_idx.i.i = getelementptr inbounds nuw i8, ptr %iter.i.i, i64 16
  store i64 0, ptr %_1.sroa.5.0.iter.sroa_idx.i.i, align 8, !noalias !920
  %_1.sroa.6.0.iter.sroa_idx.i.i = getelementptr inbounds nuw i8, ptr %iter.i.i, i64 24
  store i64 1, ptr %_1.sroa.6.0.iter.sroa_idx.i.i, align 8, !noalias !920
  %_1.sroa.7.0.iter.sroa_idx.i.i = getelementptr inbounds nuw i8, ptr %iter.i.i, i64 32
  store i64 31, ptr %_1.sroa.7.0.iter.sroa_idx.i.i, align 8, !noalias !920
  %_1.sroa.8.0.iter.sroa_idx.i.i = getelementptr inbounds nuw i8, ptr %iter.i.i, i64 40
  store i64 128, ptr %_1.sroa.8.0.iter.sroa_idx.i.i, align 8, !noalias !920
  %_1.sroa.9.0.iter.sroa_idx.i.i = getelementptr inbounds nuw i8, ptr %iter.i.i, i64 48
  store i64 4096, ptr %_1.sroa.9.0.iter.sroa_idx.i.i, align 8, !noalias !920
  %0 = getelementptr inbounds nuw i8, ptr %expected.i.i, i64 8
  %1 = getelementptr inbounds nuw i8, ptr %expected.i.i, i64 16
  %2 = getelementptr inbounds nuw i8, ptr %encoded.i.i, i64 16
  %3 = getelementptr inbounds nuw i8, ptr %encoded.i.i, i64 8
  %4 = getelementptr inbounds nuw i8, ptr %_43.i.i, i64 8
  %5 = getelementptr inbounds nuw i8, ptr %output.i.i, i64 8
  %6 = getelementptr inbounds nuw i8, ptr %_57.i.i, i64 8
  br label %bb3.i.i

bb3.i.i:                                          ; preds = %bb24.i.i, %start
  %7 = phi i64 [ 0, %start ], [ %_11.i.i.i, %bb24.i.i ]
  %_11.i.i.i = add nuw nsw i64 %7, 1
  %self3.i.i.i = getelementptr inbounds nuw [8 x i8], ptr %_1.sroa.5.0.iter.sroa_idx.i.i, i64 %7
  %_14.i.i.i = load i64, ptr %self3.i.i.i, align 8, !alias.scope !923, !noalias !920, !noundef !76
  %_38.i.i.i.i.i = icmp sgt i64 %_14.i.i.i, -1
  br i1 %_38.i.i.i.i.i, label %bb18.i.i.i.i.i, label %bb3.i.i.i.i

bb18.i.i.i.i.i:                                   ; preds = %bb3.i.i
  %8 = icmp eq i64 %_14.i.i.i, 0
  br i1 %8, label %bb5.i.i.i36.i.i.thread, label %_RNvCsliXqPUoegt5_7___rustc12___rust_alloc.exit

_RNvCsliXqPUoegt5_7___rustc12___rust_alloc.exit:  ; preds = %bb18.i.i.i.i.i
  %9 = call noundef ptr @malloc(i64 noundef range(i64 1, -9223372036854775808) %_14.i.i.i) #24, !dbg !90, !noalias !926
  %10 = icmp eq ptr %9, null
  br i1 %10, label %bb3.i.i.i.i, label %bb34.i.i

bb3.i.i.i.i:                                      ; preds = %_RNvCsliXqPUoegt5_7___rustc12___rust_alloc.exit, %bb3.i.i
  %_4.sroa.4.0.ph.i.i.i.i = phi i64 [ 1, %_RNvCsliXqPUoegt5_7___rustc12___rust_alloc.exit ], [ 0, %bb3.i.i ]
; call alloc::raw_vec::handle_error
  call void @_RNvNtCsiKxZvHAeNSg_5alloc7raw_vec12handle_error(i64 noundef %_4.sroa.4.0.ph.i.i.i.i, i64 %_14.i.i.i) #23, !noalias !920
  unreachable

bb34.i.i:                                         ; preds = %_RNvCsliXqPUoegt5_7___rustc12___rust_alloc.exit
  call void @llvm.memset.p0.i64(ptr nonnull align 1 %9, i8 -107, i64 %_14.i.i.i, i1 false), !noalias !931
  %_9.i.i = sub nsw i64 4096, %_14.i.i.i
  %_38.i.i.i32.i.i = icmp samesign ult i64 %_14.i.i.i, 4097
  br i1 %_38.i.i.i32.i.i, label %bb18.i.i.i35.i.i, label %bb3.i.i33.i.i

bb18.i.i.i35.i.i:                                 ; preds = %bb34.i.i
  %11 = icmp eq i64 %_14.i.i.i, 4096
  br i1 %11, label %bb35.i.i, label %bb5.i.i.i36.i.i.thread

bb5.i.i.i36.i.i.thread:                           ; preds = %bb18.i.i.i35.i.i, %bb18.i.i.i.i.i
  %_9440448.i.i10 = phi i64 [ 4096, %bb18.i.i.i.i.i ], [ %_9.i.i, %bb18.i.i.i35.i.i ]
  %12 = phi ptr [ inttoptr (i64 1 to ptr), %bb18.i.i.i.i.i ], [ %9, %bb18.i.i.i35.i.i ]
  %13 = call noundef ptr @malloc(i64 noundef range(i64 1, -9223372036854775808) %_9440448.i.i10) #24, !dbg !90, !noalias !932
  %14 = icmp eq ptr %13, null
  br i1 %14, label %bb3.i.i33.i.i, label %bb10.i.i.i37.i.i

bb10.i.i.i37.i.i:                                 ; preds = %bb5.i.i.i36.i.i.thread
  %15 = ptrtoint ptr %13 to i64
  br label %bb35.i.i

bb3.i.i33.i.i:                                    ; preds = %bb5.i.i.i36.i.i.thread, %bb34.i.i
  %.lcssa = phi i1 [ %8, %bb5.i.i.i36.i.i.thread ], [ false, %bb34.i.i ]
  %_9441.i.i = phi i64 [ %_9440448.i.i10, %bb5.i.i.i36.i.i.thread ], [ %_9.i.i, %bb34.i.i ]
  %16 = phi ptr [ %12, %bb5.i.i.i36.i.i.thread ], [ %9, %bb34.i.i ]
  %_4.sroa.4.0.ph.i.i34.i.i = phi i64 [ 1, %bb5.i.i.i36.i.i.thread ], [ 0, %bb34.i.i ]
  store i64 %_11.i.i.i, ptr %iter.i.i, align 8, !alias.scope !923, !noalias !920
; invoke alloc::raw_vec::handle_error
  invoke void @_RNvNtCsiKxZvHAeNSg_5alloc7raw_vec12handle_error(i64 noundef %_4.sroa.4.0.ph.i.i34.i.i, i64 %_9441.i.i) #23
          to label %.noexc39.i.i unwind label %cleanup1.i.i, !noalias !920

.noexc39.i.i:                                     ; preds = %bb3.i.i33.i.i
  unreachable

bb30.i.i:                                         ; preds = %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i43.i.i, %cleanup2.loopexit.split-lp.i.i, %bb29.i.i
  %.pn12.pn.i.i = phi { ptr, i32 } [ %.pn10.i.i, %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i43.i.i ], [ %.pn10.i.i, %bb29.i.i ], [ %lpad.loopexit.split-lp.i.i, %cleanup2.loopexit.split-lp.i.i ]
  br i1 %8, label %bb32.i.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i.i.i

_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i.i.i: ; preds = %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i41.i.i, %cleanup1.i.i, %bb30.i.i
  %.pn12.pn.i2.i = phi { ptr, i32 } [ %18, %cleanup1.i.i ], [ %.pn12.pn.i.i, %bb30.i.i ], [ %.pn12451.i.i, %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i41.i.i ]
  %17 = phi ptr [ %16, %cleanup1.i.i ], [ %20, %bb30.i.i ], [ %20, %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i41.i.i ]
  call void @llvm.assume(i1 true) [ "nonnull"(ptr %17) ]
  call void @free(ptr noundef nonnull %17) #24, !dbg !937, !noalias !920
  br label %bb32.i.i

cleanup1.i.i:                                     ; preds = %bb3.i.i33.i.i
  %18 = landingpad { ptr, i32 }
          cleanup
  br i1 %.lcssa, label %bb32.i.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i.i.i

bb35.i.i:                                         ; preds = %bb10.i.i.i37.i.i, %bb18.i.i.i35.i.i
  %19 = phi i1 [ false, %bb10.i.i.i37.i.i ], [ true, %bb18.i.i.i35.i.i ]
  %20 = phi ptr [ %12, %bb10.i.i.i37.i.i ], [ %9, %bb18.i.i.i35.i.i ]
  %_9440449.i.i = phi i64 [ %_9440448.i.i10, %bb10.i.i.i37.i.i ], [ 0, %bb18.i.i.i35.i.i ]
  %_4.sroa.10.0.i.i38.i.i = phi i64 [ %15, %bb10.i.i.i37.i.i ], [ 1, %bb18.i.i.i35.i.i ]
  %21 = inttoptr i64 %_4.sroa.10.0.i.i38.i.i to ptr
  call void @llvm.memset.p0.i64(ptr align 1 %21, i8 55, i64 %_9440449.i.i, i1 false), !noalias !941
  call void @llvm.lifetime.start.p0(ptr nonnull %encoded.i.i), !noalias !920
  call void @llvm.lifetime.start.p0(ptr nonnull %_11.i.i), !noalias !920
  call void @llvm.lifetime.start.p0(ptr nonnull %_12.i.i), !noalias !920
  store i64 -1, ptr %_12.i.i, align 8, !noalias !920
  call void asm sideeffect "", "r,~{memory}"(ptr nonnull %_12.i.i) #24, !noalias !920
  %22 = load i64, ptr %_12.i.i, align 8, !noalias !920, !noundef !76
; call codegen::encode_owned
  call fastcc void @_RNvCsktRAncOCxor_7codegen12encode_owned(ptr noalias nofree noundef align 8 captures(address) dereferenceable(24) %_11.i.i, i64 noundef %22, ptr noalias nofree noundef nonnull readonly captures(address, read_provenance) %20, i64 noundef %_14.i.i.i, ptr noalias nofree noundef nonnull readonly captures(address, read_provenance) %21, i64 noundef %_9440449.i.i)
  call void @llvm.lifetime.end.p0(ptr nonnull %_12.i.i), !noalias !920
  %23 = load i64, ptr %_11.i.i, align 8, !range !942, !noalias !920, !noundef !76
  %24 = icmp eq i64 %23, -1
  br i1 %24, label %bb37.i.i, label %bb38.i.i, !prof !943

bb29.i.i:                                         ; preds = %bb28.i.i
  br i1 %19, label %bb30.i.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i41.i.i

_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i41.i.i: ; preds = %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i43.i.i, %cleanup2.loopexit.split-lp.i.i, %bb29.i.i
  %.pn12451.i.i = phi { ptr, i32 } [ %.pn10.i.i, %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i43.i.i ], [ %.pn10.i.i, %bb29.i.i ], [ %lpad.loopexit.split-lp.i.i, %cleanup2.loopexit.split-lp.i.i ]
  call void @free(ptr noundef nonnull %21) #24, !dbg !937, !noalias !920
  br i1 %8, label %bb32.i.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i.i.i

cleanup2.loopexit.split-lp.i.i:                   ; preds = %bb37.i.i
  %lpad.loopexit.split-lp.i.i = landingpad { ptr, i32 }
          cleanup
  br i1 %19, label %bb30.i.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i41.i.i

bb37.i.i:                                         ; preds = %bb35.i.i
  store i64 %_11.i.i.i, ptr %iter.i.i, align 8, !alias.scope !923, !noalias !920
  %25 = getelementptr inbounds nuw i8, ptr %_11.i.i, i64 8
  %_85.i.i = load i8, ptr %25, align 8, !range !347, !noalias !920, !noundef !76
; invoke core::result::unwrap_failed::<cdk_rsx_tripwire::error::Error>
  invoke fastcc void @_RINvNtCs90G41Ahx1TB_4core6result13unwrap_failedNtNtCsg4VtBbvtsdK_16cdk_rsx_tripwire5error5ErrorECsktRAncOCxor_7codegen(i8 noundef %_85.i.i, ptr noalias nofree noundef readonly align 8 captures(address, read_provenance) dereferenceable(24) @alloc_3a0f7e475c165b48b30d1bfe43ea5946) #23
          to label %unreachable.i.i unwind label %cleanup2.loopexit.split-lp.i.i

bb38.i.i:                                         ; preds = %bb35.i.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 8 dereferenceable(24) %encoded.i.i, ptr noundef nonnull align 8 dereferenceable(24) %_11.i.i, i64 24, i1 false), !noalias !920
  call void @llvm.lifetime.end.p0(ptr nonnull %_11.i.i), !noalias !920
  call void @llvm.lifetime.start.p0(ptr nonnull %expected.i.i), !noalias !920
  %26 = call noundef dereferenceable_or_null(8) ptr @malloc(i64 noundef 8) #24, !dbg !90, !noalias !944
  %27 = icmp eq ptr %26, null
  br i1 %27, label %bb40.i.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i.i.i

bb28.i.i:                                         ; preds = %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i48.i.i, %bb27.i.i, %cleanup3.i.i
  %.pn10.i.i = phi { ptr, i32 } [ %29, %cleanup3.i.i ], [ %.pn.i.i, %bb27.i.i ], [ %.pn.i.i, %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i48.i.i ]
  %encoded.val.i.i = load i64, ptr %encoded.i.i, align 8, !noalias !920
  %28 = icmp eq i64 %encoded.val.i.i, 0
  br i1 %28, label %bb29.i.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i43.i.i

_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i43.i.i: ; preds = %bb28.i.i
  %encoded.val18.i.i = load ptr, ptr %3, align 8, !noalias !920, !nonnull !76, !noundef !76
  call void @free(ptr noundef nonnull %encoded.val18.i.i) #24, !dbg !937, !noalias !920
  br i1 %19, label %bb30.i.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i41.i.i

cleanup3.i.i:                                     ; preds = %bb40.i.i
  %29 = landingpad { ptr, i32 }
          cleanup
  br label %bb28.i.i

bb40.i.i:                                         ; preds = %bb38.i.i
  store i64 %_11.i.i.i, ptr %iter.i.i, align 8, !alias.scope !923, !noalias !920
; invoke alloc::raw_vec::handle_error
  invoke void @_RNvNtCsiKxZvHAeNSg_5alloc7raw_vec12handle_error(i64 noundef 1, i64 8) #23
          to label %unreachable.i.i unwind label %cleanup3.i.i, !noalias !920

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i.i.i: ; preds = %bb38.i.i
  store i64 8, ptr %expected.i.i, align 8, !noalias !920
  store ptr %26, ptr %0, align 8, !noalias !920
  store i64 -1, ptr %26, align 1, !noalias !920
  store i64 8, ptr %1, align 8, !noalias !920
  %_23.i.i = trunc nuw nsw i64 %_14.i.i.i to i32
  call void @llvm.experimental.noalias.scope.decl(metadata !947)
; invoke <alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>
  invoke fastcc void @_RINvNvMs5_NtCsiKxZvHAeNSg_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsktRAncOCxor_7codegen(ptr noalias nofree noundef nonnull align 8 dereferenceable(24) %expected.i.i, i64 noundef 8, i64 noundef 4)
          to label %bb42.i.i unwind label %cleanup4.loopexit.i.i

bb27.i.i:                                         ; preds = %_RINvNtCs90G41Ahx1TB_4core3ptr9drop_glueINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen.exit124.i.i, %cleanup4.loopexit.split-lp.i.i, %cleanup4.loopexit.i.i
  %.pn.i.i = phi { ptr, i32 } [ %41, %_RINvNtCs90G41Ahx1TB_4core3ptr9drop_glueINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen.exit124.i.i ], [ %lpad.loopexit164.i.i, %cleanup4.loopexit.i.i ], [ %lpad.loopexit.split-lp165.i.i, %cleanup4.loopexit.split-lp.i.i ]
  %expected.val.i.i = load i64, ptr %expected.i.i, align 8, !noalias !920
  %30 = icmp eq i64 %expected.val.i.i, 0
  br i1 %30, label %bb28.i.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i48.i.i

_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i48.i.i: ; preds = %bb27.i.i
  %expected.val19.i.i = load ptr, ptr %0, align 8, !noalias !920, !nonnull !76, !noundef !76
  call void @free(ptr noundef nonnull %expected.val19.i.i) #24, !dbg !937, !noalias !920
  br label %bb28.i.i

cleanup4.loopexit.i.i:                            ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i109.i.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i92.i.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i76.i.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i62.i.i, %bb1.i51.i.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i.i.i
  %lpad.loopexit164.i.i = landingpad { ptr, i32 }
          cleanup
  store i64 %_11.i.i.i, ptr %iter.i.i, align 8, !alias.scope !923, !noalias !920
  br label %bb27.i.i

cleanup4.loopexit.split-lp.i.i:                   ; preds = %bb3.i.i115.i.i, %bb7.i.i
  %lpad.loopexit.split-lp165.i.i = landingpad { ptr, i32 }
          cleanup
  br label %bb27.i.i

bb42.i.i:                                         ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i.i.i
  %len1.i.i.i = load i64, ptr %1, align 8, !alias.scope !947, !noalias !920, !noundef !76
  %_11.i46.pre.i.i = load ptr, ptr %0, align 8, !alias.scope !947, !noalias !920
  %dst.i.i.i = getelementptr inbounds nuw i8, ptr %_11.i46.pre.i.i, i64 %len1.i.i.i
  store i32 %_23.i.i, ptr %dst.i.i.i, align 1, !noalias !950
  %31 = add nuw i64 %len1.i.i.i, 4
  store i64 %31, ptr %1, align 8, !alias.scope !947, !noalias !920
  %self1.i.i.i = load i64, ptr %expected.i.i, align 8, !range !75, !alias.scope !951, !noalias !920, !noundef !76
  %_4.i.i.i = icmp eq i64 %31, %self1.i.i.i
  br i1 %_4.i.i.i, label %bb1.i51.i.i, label %bb44.i.i

bb1.i51.i.i:                                      ; preds = %bb42.i.i
; invoke <alloc::raw_vec::RawVec<u8>>::grow_one
  invoke void @_RNvMs7_NtCsiKxZvHAeNSg_5alloc7raw_vecINtB5_6RawVechE8grow_oneB7_(ptr noalias nofree noundef nonnull align 8 dereferenceable(24) %expected.i.i)
          to label %bb44.i.i unwind label %cleanup4.loopexit.i.i, !noalias !920

bb44.i.i:                                         ; preds = %bb1.i51.i.i, %bb42.i.i
  %_14.i50.i.i = load ptr, ptr %0, align 8, !alias.scope !951, !noalias !920, !nonnull !76, !noundef !76
  %end.i.i.i = getelementptr inbounds nuw i8, ptr %_14.i50.i.i, i64 %31
  store i8 0, ptr %end.i.i.i, align 1, !noalias !920
  %32 = add nuw i64 %len1.i.i.i, 5
  store i64 %32, ptr %1, align 8, !alias.scope !951, !noalias !920
  %_29.i.i = add nuw nsw i32 %_23.i.i, 6
  call void @llvm.experimental.noalias.scope.decl(metadata !954)
  %self2.i.i54.i.i = load i64, ptr %expected.i.i, align 8, !range !75, !alias.scope !957, !noalias !920, !noundef !76
  %_9.i.i55.i.i = sub i64 %self2.i.i54.i.i, %32
  %_7.i.i56.i.i = icmp ult i64 %_9.i.i55.i.i, 4
  br i1 %_7.i.i56.i.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i62.i.i, label %bb45.i.i, !prof !943

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i62.i.i: ; preds = %bb44.i.i
; invoke <alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>
  invoke fastcc void @_RINvNvMs5_NtCsiKxZvHAeNSg_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsktRAncOCxor_7codegen(ptr noalias nofree noundef nonnull align 8 dereferenceable(24) %expected.i.i, i64 noundef %32, i64 noundef 4)
          to label %.noexc65.i.i unwind label %cleanup4.loopexit.i.i

.noexc65.i.i:                                     ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i62.i.i
  %len1.i63.i.i = load i64, ptr %1, align 8, !alias.scope !954, !noalias !920, !noundef !76
  br label %bb45.i.i

bb45.i.i:                                         ; preds = %.noexc65.i.i, %bb44.i.i
  %.sink.i.i = phi i64 [ %len1.i63.i.i, %.noexc65.i.i ], [ %32, %bb44.i.i ]
  %_10.i58.i.i = icmp sgt i64 %.sink.i.i, -1
  call void @llvm.assume(i1 %_10.i58.i.i)
  %_11.i60.i.i = load ptr, ptr %0, align 8, !alias.scope !954, !noalias !920, !nonnull !76, !noundef !76
  %dst.i61.i.i = getelementptr inbounds nuw i8, ptr %_11.i60.i.i, i64 %.sink.i.i
  store i32 %_29.i.i, ptr %dst.i61.i.i, align 1, !noalias !960
  %33 = add nuw i64 %.sink.i.i, 4
  store i64 %33, ptr %1, align 8, !alias.scope !954, !noalias !920
  call void @llvm.experimental.noalias.scope.decl(metadata !961)
  %self2.i.i68.i.i = load i64, ptr %expected.i.i, align 8, !range !75, !alias.scope !964, !noalias !920, !noundef !76
  %_9.i.i69.i.i = sub i64 %self2.i.i68.i.i, %33
  %_7.i.i70.i.i = icmp ugt i64 %_14.i.i.i, %_9.i.i69.i.i
  br i1 %_7.i.i70.i.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i76.i.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i71.i.i, !prof !943

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i76.i.i: ; preds = %bb45.i.i
; invoke <alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>
  invoke fastcc void @_RINvNvMs5_NtCsiKxZvHAeNSg_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsktRAncOCxor_7codegen(ptr noalias nofree noundef nonnull align 8 dereferenceable(24) %expected.i.i, i64 noundef %33, i64 noundef %_14.i.i.i)
          to label %.noexc79.i.i unwind label %cleanup4.loopexit.i.i

.noexc79.i.i:                                     ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i76.i.i
  %len1.i77.i.i = load i64, ptr %1, align 8, !alias.scope !961, !noalias !920, !noundef !76
  %_102.i78.i.i = icmp sgt i64 %len1.i77.i.i, -1
  call void @llvm.assume(i1 %_102.i78.i.i)
  br label %bb2.i.i.i

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i71.i.i: ; preds = %bb45.i.i
  %_10.i72.i.i = icmp sgt i64 %33, -1
  call void @llvm.assume(i1 %_10.i72.i.i)
  br i1 %8, label %bb47.i.i, label %bb2.i.i.i

bb2.i.i.i:                                        ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i71.i.i, %.noexc79.i.i
  %len4.i73.i.i = phi i64 [ %len1.i77.i.i, %.noexc79.i.i ], [ %33, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i71.i.i ]
  %_11.i74.i.i = load ptr, ptr %0, align 8, !alias.scope !961, !noalias !920, !nonnull !76, !noundef !76
  %dst.i75.i.i = getelementptr inbounds nuw i8, ptr %_11.i74.i.i, i64 %len4.i73.i.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst.i75.i.i, ptr nonnull readonly align 1 %20, i64 %_14.i.i.i, i1 false), !noalias !967
  %self2.i.i82.pre.i.i = load i64, ptr %expected.i.i, align 8, !range !75, !alias.scope !968, !noalias !920
  br label %bb47.i.i

bb47.i.i:                                         ; preds = %bb2.i.i.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i71.i.i
  %self2.i.i82.i.i = phi i64 [ %self2.i.i82.pre.i.i, %bb2.i.i.i ], [ %self2.i.i68.i.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i71.i.i ]
  %len5.i.i.i = phi i64 [ %len4.i73.i.i, %bb2.i.i.i ], [ %33, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i71.i.i ]
  %34 = add nuw i64 %len5.i.i.i, %_14.i.i.i
  store i64 %34, ptr %1, align 8, !alias.scope !961, !noalias !920
  call void @llvm.experimental.noalias.scope.decl(metadata !973)
  %_9.i.i83.i.i = sub i64 %self2.i.i82.i.i, %34
  %_7.i.i84.i.i = icmp ult i64 %_9.i.i83.i.i, 6
  br i1 %_7.i.i84.i.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i92.i.i, label %bb49.i.i, !prof !943

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i92.i.i: ; preds = %bb47.i.i
; invoke <alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>
  invoke fastcc void @_RINvNvMs5_NtCsiKxZvHAeNSg_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsktRAncOCxor_7codegen(ptr noalias nofree noundef nonnull align 8 dereferenceable(24) %expected.i.i, i64 noundef %34, i64 noundef 6)
          to label %.noexc95.i.i unwind label %cleanup4.loopexit.i.i

.noexc95.i.i:                                     ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i92.i.i
  %len1.i93.i.i = load i64, ptr %1, align 8, !alias.scope !973, !noalias !920, !noundef !76
  br label %bb49.i.i

bb49.i.i:                                         ; preds = %.noexc95.i.i, %bb47.i.i
  %.sink575.i.i = phi i64 [ %len1.i93.i.i, %.noexc95.i.i ], [ %34, %bb47.i.i ]
  %_10.i86.i.i = icmp sgt i64 %.sink575.i.i, -1
  call void @llvm.assume(i1 %_10.i86.i.i)
  %_11.i89.i.i = load ptr, ptr %0, align 8, !alias.scope !973, !noalias !920, !nonnull !76, !noundef !76
  %dst.i90.i.i = getelementptr inbounds nuw i8, ptr %_11.i89.i.i, i64 %.sink575.i.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(6) %dst.i90.i.i, ptr noundef nonnull align 1 dereferenceable(6) @alloc_6d44daf22e8424e75fe857a1d4048a82, i64 6, i1 false), !noalias !974
  %35 = add nuw i64 %.sink575.i.i, 6
  store i64 %35, ptr %1, align 8, !alias.scope !973, !noalias !920
  call void @llvm.experimental.noalias.scope.decl(metadata !975)
  %self2.i.i98.i.i = load i64, ptr %expected.i.i, align 8, !range !75, !alias.scope !978, !noalias !920, !noundef !76
  %_9.i.i99.i.i = sub i64 %self2.i.i98.i.i, %35
  %_7.i.i100.i.i = icmp ugt i64 %_9440449.i.i, %_9.i.i99.i.i
  br i1 %_7.i.i100.i.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i109.i.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i101.i.i, !prof !943

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i109.i.i: ; preds = %bb49.i.i
; invoke <alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>
  invoke fastcc void @_RINvNvMs5_NtCsiKxZvHAeNSg_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsktRAncOCxor_7codegen(ptr noalias nofree noundef nonnull align 8 dereferenceable(24) %expected.i.i, i64 noundef %35, i64 noundef %_9440449.i.i)
          to label %.noexc112.i.i unwind label %cleanup4.loopexit.i.i

.noexc112.i.i:                                    ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i109.i.i
  %len1.i110.i.i = load i64, ptr %1, align 8, !alias.scope !975, !noalias !920, !noundef !76
  %_102.i111.i.i = icmp sgt i64 %len1.i110.i.i, -1
  call void @llvm.assume(i1 %_102.i111.i.i)
  br label %bb2.i104.i.i

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i101.i.i: ; preds = %bb49.i.i
  %_10.i102.i.i = icmp sgt i64 %35, -1
  call void @llvm.assume(i1 %_10.i102.i.i)
  br i1 %19, label %bb51.i.i, label %bb2.i104.i.i

bb2.i104.i.i:                                     ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i101.i.i, %.noexc112.i.i
  %len4.i105.i.i = phi i64 [ %len1.i110.i.i, %.noexc112.i.i ], [ %35, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i101.i.i ]
  %_11.i106.i.i = load ptr, ptr %0, align 8, !alias.scope !975, !noalias !920, !nonnull !76, !noundef !76
  %dst.i107.i.i = getelementptr inbounds nuw i8, ptr %_11.i106.i.i, i64 %len4.i105.i.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst.i107.i.i, ptr nonnull readonly align 1 %21, i64 %_9440449.i.i, i1 false), !noalias !981
  br label %bb51.i.i

bb51.i.i:                                         ; preds = %bb2.i104.i.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i101.i.i
  %len5.i108.i.i = phi i64 [ %len4.i105.i.i, %bb2.i104.i.i ], [ %35, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i101.i.i ]
  %36 = add nuw i64 %len5.i108.i.i, %_9440449.i.i
  store i64 %36, ptr %1, align 8, !alias.scope !975, !noalias !920
  %_183.i.i = load i64, ptr %2, align 8, !noalias !920, !noundef !76
  %_188.i.i = icmp eq i64 %_183.i.i, %36
  br i1 %_188.i.i, label %bb53.i.i, label %bb7.i.i, !prof !982

bb53.i.i:                                         ; preds = %bb51.i.i
  %_187.i.i = load ptr, ptr %0, align 8, !noalias !920, !nonnull !76, !noundef !76
  %_184.i.i = load ptr, ptr %3, align 8, !noalias !920, !nonnull !76, !noundef !76
  %bcmp.i.i = call i32 @bcmp(ptr nonnull %_184.i.i, ptr nonnull %_187.i.i, i64 %36), !noalias !920
  %_37.i.i = icmp eq i32 %bcmp.i.i, 0
  br i1 %_37.i.i, label %bb6.i.i, label %bb7.i.i, !prof !982

bb7.i.i:                                          ; preds = %bb53.i.i, %bb51.i.i
  store i64 %_11.i.i.i, ptr %iter.i.i, align 8, !alias.scope !923, !noalias !920
; invoke core::panicking::assert_failed::<alloc::vec::Vec<u8>, alloc::vec::Vec<u8>>
  invoke fastcc void @_RINvNtCs90G41Ahx1TB_4core9panicking13assert_failedINtNtCsiKxZvHAeNSg_5alloc3vec3VechEBM_ECsktRAncOCxor_7codegen(ptr noalias nofree noundef readonly align 8 captures(address, read_provenance) dereferenceable(24) %encoded.i.i, ptr noalias nofree noundef readonly align 8 captures(address, read_provenance) dereferenceable(24) %expected.i.i) #23
          to label %unreachable.i.i unwind label %cleanup4.loopexit.split-lp.i.i

bb6.i.i:                                          ; preds = %bb53.i.i
  %_190.i.i = icmp sgt i64 %36, -1
  call void @llvm.assume(i1 %_190.i.i)
  %_40.i.i = add nuw i64 %36, 1
  %_38.i.i.i114.i.i = icmp sgt i64 %_40.i.i, -1
  br i1 %_38.i.i.i114.i.i, label %bb18.i.i.i117.i.i, label %bb3.i.i115.i.i

bb18.i.i.i117.i.i:                                ; preds = %bb6.i.i
  %37 = call noundef ptr @malloc(i64 noundef range(i64 1, -9223372036854775808) %_40.i.i) #24, !dbg !90, !noalias !983
  %38 = icmp eq ptr %37, null
  br i1 %38, label %bb3.i.i115.i.i, label %bb56.i.i

bb3.i.i115.i.i:                                   ; preds = %bb18.i.i.i117.i.i, %bb6.i.i
  %_4.sroa.4.0.ph.i.i116.i.i = phi i64 [ 1, %bb18.i.i.i117.i.i ], [ 0, %bb6.i.i ]
  store i64 %_11.i.i.i, ptr %iter.i.i, align 8, !alias.scope !923, !noalias !920
; invoke alloc::raw_vec::handle_error
  invoke void @_RNvNtCsiKxZvHAeNSg_5alloc7raw_vec12handle_error(i64 noundef %_4.sroa.4.0.ph.i.i116.i.i, i64 %_40.i.i) #23
          to label %.noexc121.i.i unwind label %cleanup4.loopexit.split-lp.i.i, !noalias !920

.noexc121.i.i:                                    ; preds = %bb3.i.i115.i.i
  unreachable

unreachable.i.i:                                  ; preds = %bb19.i.i, %bb16.i.i, %bb65.i.i, %bb12.i.i, %bb10.i.i, %bb57.i.i, %bb7.i.i, %bb40.i.i, %bb37.i.i
  unreachable

bb56.i.i:                                         ; preds = %bb18.i.i.i117.i.i
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 1 dereferenceable(1) %37, i8 -91, i64 %_40.i.i, i1 false), !noalias !988
  call void @llvm.lifetime.start.p0(ptr nonnull %output.i.i), !noalias !920
  call void @llvm.lifetime.start.p0(ptr nonnull %_43.i.i), !noalias !920
; call codegen::encode_reusable
  call fastcc void @_RNvCsktRAncOCxor_7codegen15encode_reusable(ptr noalias nofree noundef align 8 captures(address) dereferenceable(16) %_43.i.i, ptr noalias nofree noundef nonnull readonly captures(address, read_provenance) %20, i64 noundef %_14.i.i.i, ptr noalias nofree noundef nonnull readonly captures(address, read_provenance) %21, i64 noundef %_9440449.i.i, ptr noalias nofree noundef nonnull %37, i64 noundef %_40.i.i)
  %39 = load ptr, ptr %_43.i.i, align 8, !noalias !920, !noundef !76
  %40 = icmp eq ptr %39, null
  br i1 %40, label %bb57.i.i, label %bb58.i.i, !prof !943

_RINvNtCs90G41Ahx1TB_4core3ptr9drop_glueINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen.exit124.i.i: ; preds = %bb19.i.i, %bb16.i.i, %bb65.i.i, %bb12.i.i, %bb10.i.i, %bb57.i.i
  %41 = landingpad { ptr, i32 }
          cleanup
  call void @free(ptr noundef nonnull %37) #24, !dbg !937, !noalias !920
  br label %bb27.i.i

bb57.i.i:                                         ; preds = %bb56.i.i
  store i64 %_11.i.i.i, ptr %iter.i.i, align 8, !alias.scope !923, !noalias !920
  %_204.i.i = load i8, ptr %4, align 8, !range !347, !noalias !920, !noundef !76
; invoke core::result::unwrap_failed::<cdk_rsx_tripwire::error::Error>
  invoke fastcc void @_RINvNtCs90G41Ahx1TB_4core6result13unwrap_failedNtNtCsg4VtBbvtsdK_16cdk_rsx_tripwire5error5ErrorECsktRAncOCxor_7codegen(i8 noundef %_204.i.i, ptr noalias nofree noundef readonly align 8 captures(address, read_provenance) dereferenceable(24) @alloc_3d9b09c727d3b792cd5a8dfeb7966db1) #23
          to label %unreachable.i.i unwind label %_RINvNtCs90G41Ahx1TB_4core3ptr9drop_glueINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen.exit124.i.i

bb58.i.i:                                         ; preds = %bb56.i.i
  %42 = load i64, ptr %4, align 8, !noalias !920, !noundef !76
  store ptr %39, ptr %output.i.i, align 8, !noalias !920, !captures !514
  store i64 %42, ptr %5, align 8, !noalias !920
  call void @llvm.lifetime.end.p0(ptr nonnull %_43.i.i), !noalias !920
  %_210.i.i = icmp eq i64 %42, %36
  br i1 %_210.i.i, label %bb59.i.i, label %bb10.i.i, !prof !982

bb59.i.i:                                         ; preds = %bb58.i.i
  %bcmp8.i.i = call i32 @bcmp(ptr nonnull %39, ptr nonnull %_187.i.i, i64 %36), !noalias !920
  %_49.i.i = icmp eq i32 %bcmp8.i.i, 0
  br i1 %_49.i.i, label %bb62.i.i, label %bb10.i.i, !prof !982

bb10.i.i:                                         ; preds = %bb59.i.i, %bb58.i.i
  store i64 %_11.i.i.i, ptr %iter.i.i, align 8, !alias.scope !923, !noalias !920
; invoke core::panicking::assert_failed::<&[u8], alloc::vec::Vec<u8>>
  invoke fastcc void @_RINvNtCs90G41Ahx1TB_4core9panicking13assert_failedRShINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen(ptr noalias nofree noundef readonly align 8 captures(address, read_provenance) dereferenceable(16) %output.i.i, ptr noalias nofree noundef readonly align 8 captures(address, read_provenance) dereferenceable(24) %expected.i.i) #23
          to label %unreachable.i.i unwind label %_RINvNtCs90G41Ahx1TB_4core3ptr9drop_glueINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen.exit124.i.i

bb62.i.i:                                         ; preds = %bb59.i.i
  %left_val.i.i = getelementptr inbounds nuw i8, ptr %37, i64 %36
  %_53.i.i = load i8, ptr %left_val.i.i, align 1, !noalias !920, !noundef !76
  %43 = icmp eq i8 %_53.i.i, -91
  br i1 %43, label %bb11.i.i, label %bb12.i.i, !prof !982

bb11.i.i:                                         ; preds = %bb62.i.i
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 1 dereferenceable(1) %37, i8 -91, i64 %_40.i.i, i1 false), !noalias !920
  call void @llvm.lifetime.start.p0(ptr nonnull %_57.i.i), !noalias !920
  %_61.i.i = add nsw i64 %36, -1
  %_241.not.i.i = icmp ugt i64 %_61.i.i, %_40.i.i
  br i1 %_241.not.i.i, label %bb65.i.i, label %bb64.i.i, !prof !989

bb12.i.i:                                         ; preds = %bb62.i.i
  %left_val.i.i.le = getelementptr inbounds nuw i8, ptr %37, i64 %36
  store i64 %_11.i.i.i, ptr %iter.i.i, align 8, !alias.scope !923, !noalias !920
; invoke core::panicking::assert_failed::<u8, u8>
  invoke fastcc void @_RINvNtCs90G41Ahx1TB_4core9panicking13assert_failedhhECsktRAncOCxor_7codegen(ptr noalias nofree noundef readonly captures(address, read_provenance) dereferenceable(1) %left_val.i.i.le) #23
          to label %unreachable.i.i unwind label %_RINvNtCs90G41Ahx1TB_4core3ptr9drop_glueINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen.exit124.i.i

bb65.i.i:                                         ; preds = %bb11.i.i
  store i64 %_11.i.i.i, ptr %iter.i.i, align 8, !alias.scope !923, !noalias !920
; invoke core::slice::index::slice_index_fail
  invoke void @_RNvNtNtCs90G41Ahx1TB_4core5slice5index16slice_index_fail(i64 noundef 0, i64 noundef %_61.i.i, i64 noundef %_40.i.i, ptr noalias nofree noundef readonly align 8 captures(address, read_provenance) dereferenceable(24) @alloc_ed54e9a60dcade2a14ad33f350c60d0d) #23
          to label %unreachable.i.i unwind label %_RINvNtCs90G41Ahx1TB_4core3ptr9drop_glueINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen.exit124.i.i, !noalias !920

bb64.i.i:                                         ; preds = %bb11.i.i
; call codegen::encode_reusable
  call fastcc void @_RNvCsktRAncOCxor_7codegen15encode_reusable(ptr noalias nofree noundef align 8 captures(address) dereferenceable(16) %_57.i.i, ptr noalias nofree noundef nonnull readonly captures(address, read_provenance) %20, i64 noundef %_14.i.i.i, ptr noalias nofree noundef nonnull readonly captures(address, read_provenance) %21, i64 noundef %_9440449.i.i, ptr noalias nofree noundef nonnull %37, i64 noundef %_61.i.i)
  %_57.val.i.i = load ptr, ptr %_57.i.i, align 8, !noalias !920, !noundef !76
  %_57.val31.i.i = load i8, ptr %6, align 8, !noalias !920
  %44 = icmp eq ptr %_57.val.i.i, null
  %_0.i.i.i.i = icmp eq i8 %_57.val31.i.i, 3
  %spec.select.i.i.i = select i1 %44, i1 %_0.i.i.i.i, i1 false
  br i1 %spec.select.i.i.i, label %bb15.i.i, label %bb16.i.i, !prof !982

bb16.i.i:                                         ; preds = %bb64.i.i
  store i64 %_11.i.i.i, ptr %iter.i.i, align 8, !alias.scope !923, !noalias !920
; invoke core::panicking::assert_failed::<core::result::Result<&[u8], cdk_rsx_tripwire::error::Error>, core::result::Result<&[u8], cdk_rsx_tripwire::error::Error>>
  invoke fastcc void @_RINvNtCs90G41Ahx1TB_4core9panicking13assert_failedINtNtB4_6result6ResultRShNtNtCsg4VtBbvtsdK_16cdk_rsx_tripwire5error5ErrorEBM_ECsktRAncOCxor_7codegen(ptr noalias nofree noundef readonly align 8 captures(address, read_provenance) dereferenceable(16) %_57.i.i) #23
          to label %unreachable.i.i unwind label %_RINvNtCs90G41Ahx1TB_4core3ptr9drop_glueINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen.exit124.i.i

bb15.i.i:                                         ; preds = %bb64.i.i
  call void @llvm.lifetime.end.p0(ptr nonnull %_57.i.i), !noalias !920
  %_254.i.i = getelementptr inbounds nuw i8, ptr %37, i64 %_40.i.i
  br label %bb13.i.i.i

bb1.i125.i.i:                                     ; preds = %bb13.i.i.i
  %_22.i.i.i = getelementptr inbounds nuw i8, ptr %_221.i.i.i415, i64 1
  %_12.i.i.i = icmp eq ptr %_22.i.i.i, %_254.i.i
  br i1 %_12.i.i.i, label %bb20.i.i, label %bb13.i.i.i

bb13.i.i.i:                                       ; preds = %bb15.i.i, %bb1.i125.i.i
  %_221.i.i.i415 = phi ptr [ %37, %bb15.i.i ], [ %_22.i.i.i, %bb1.i125.i.i ]
  %ptr.val.i.i.i = load i8, ptr %_221.i.i.i415, align 1, !noalias !990, !noundef !76
  %_0.i.i126.i.i = icmp eq i8 %ptr.val.i.i.i, -91
  br i1 %_0.i.i126.i.i, label %bb1.i125.i.i, label %bb19.i.i

bb19.i.i:                                         ; preds = %bb13.i.i.i
  store i64 %_11.i.i.i, ptr %iter.i.i, align 8, !alias.scope !923, !noalias !920
; invoke core::panicking::panic
  invoke void @_RNvNtCs90G41Ahx1TB_4core9panicking5panic(ptr noalias nofree noundef nonnull readonly captures(address, read_provenance) @alloc_7351a45644f29b452bb3550c3d94b553, i64 noundef 58, ptr noalias nofree noundef readonly align 8 captures(address, read_provenance) dereferenceable(24) @alloc_e5b1a3a5f6df5e23cef03f0113953905) #23
          to label %unreachable.i.i unwind label %_RINvNtCs90G41Ahx1TB_4core3ptr9drop_glueINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen.exit124.i.i, !noalias !920

bb20.i.i:                                         ; preds = %bb1.i125.i.i
  call void @llvm.lifetime.end.p0(ptr nonnull %output.i.i), !noalias !920
  call void @free(ptr noundef nonnull %37) #24, !dbg !937, !noalias !920
  %expected.val27.i.i = load i64, ptr %expected.i.i, align 8, !noalias !920
  %45 = icmp eq i64 %expected.val27.i.i, 0
  br i1 %45, label %bb21.i.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i129.i.i

_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i129.i.i: ; preds = %bb20.i.i
  call void @free(ptr noundef nonnull %_187.i.i) #24, !dbg !937, !noalias !920
  br label %bb21.i.i

bb21.i.i:                                         ; preds = %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i129.i.i, %bb20.i.i
  call void @llvm.lifetime.end.p0(ptr nonnull %expected.i.i), !noalias !920
  %encoded.val25.i.i = load i64, ptr %encoded.i.i, align 8, !noalias !920
  %46 = icmp eq i64 %encoded.val25.i.i, 0
  br i1 %46, label %bb22.i.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i131.i.i

_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i131.i.i: ; preds = %bb21.i.i
  call void @free(ptr noundef nonnull %_184.i.i) #24, !dbg !937, !noalias !920
  br label %bb22.i.i

bb22.i.i:                                         ; preds = %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i131.i.i, %bb21.i.i
  call void @llvm.lifetime.end.p0(ptr nonnull %encoded.i.i), !noalias !920
  br i1 %19, label %bb23.i.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i133.i.i

_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i133.i.i: ; preds = %bb22.i.i
  call void @free(ptr noundef nonnull %21) #24, !dbg !937, !noalias !920
  br label %bb23.i.i

bb23.i.i:                                         ; preds = %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i133.i.i, %bb22.i.i
  br i1 %8, label %bb24.i.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i135.i.i

_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i135.i.i: ; preds = %bb23.i.i
  call void @free(ptr noundef nonnull %20) #24, !dbg !937, !noalias !920
  br label %bb24.i.i

bb24.i.i:                                         ; preds = %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i135.i.i, %bb23.i.i
  %_5.not.i.i.i = icmp eq i64 %_11.i.i.i, 5
  br i1 %_5.not.i.i.i, label %_RNCNvCsktRAncOCxor_7codegen65owned_and_reusable_encoders_match_exact_bytes_for_variable_inputs0B3_.exit, label %bb3.i.i

bb32.i.i:                                         ; preds = %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i41.i.i, %cleanup1.i.i, %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i.i.i, %bb30.i.i
  %.pn12.pn.i3.i = phi { ptr, i32 } [ %18, %cleanup1.i.i ], [ %.pn12.pn.i2.i, %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i.i.i ], [ %.pn12.pn.i.i, %bb30.i.i ], [ %.pn12451.i.i, %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i41.i.i ]
  resume { ptr, i32 } %.pn12.pn.i3.i

_RNCNvCsktRAncOCxor_7codegen65owned_and_reusable_encoders_match_exact_bytes_for_variable_inputs0B3_.exit: ; preds = %bb24.i.i
  call void @llvm.lifetime.end.p0(ptr nonnull %iter.i.i), !noalias !920
  store i64 -1, ptr %_0, align 8, !alias.scope !993
  ret void
}
