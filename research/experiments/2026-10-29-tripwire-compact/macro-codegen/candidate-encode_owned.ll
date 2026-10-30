define internal fastcc void @_RNvCsktRAncOCxor_7codegen12encode_owned(ptr dead_on_unwind noalias nofree noundef nonnull writable writeonly align 8 captures(none) dereferenceable(24) %_0, i64 noundef %nonce, ptr noalias nofree noundef nonnull readonly captures(none) %first.0, i64 noundef range(i64 0, -9223372036854775808) %first.1, ptr noalias nofree noundef nonnull readonly captures(none) %last.0, i64 noundef range(i64 0, 4097) %last.1) unnamed_addr #2 personality ptr @rust_eh_personality !guid !84 {
start:
  %self3.i = alloca [24 x i8], align 8
  %output.i = alloca [24 x i8], align 8
  tail call void @llvm.experimental.noalias.scope.decl(metadata !85)
  %_2.i.i = icmp samesign ugt i64 %first.1, 4096
  br i1 %_2.i.i, label %bb8.i, label %bb9.i

bb8.i:                                            ; preds = %start
  %0 = getelementptr inbounds nuw i8, ptr %_0, i64 8
  store i8 0, ptr %0, align 8, !alias.scope !85, !noalias !88
  store i64 -1, ptr %_0, align 8, !alias.scope !85, !noalias !88
  br label %_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs6encode.exit

bb9.i:                                            ; preds = %start
  %_46.0.i.i = add nuw nsw i64 %first.1, 23
  %_57.0.i.i = add nuw nsw i64 %_46.0.i.i, %last.1
  call void @llvm.lifetime.start.p0(ptr nonnull %output.i), !noalias !90
  store i64 0, ptr %output.i, align 8, !noalias !90
  %1 = getelementptr inbounds nuw i8, ptr %output.i, i64 8
  store ptr inttoptr (i64 1 to ptr), ptr %1, align 8, !noalias !90
  %2 = getelementptr inbounds nuw i8, ptr %output.i, i64 16
  store i64 0, ptr %2, align 8, !noalias !90
  tail call void @llvm.experimental.noalias.scope.decl(metadata !91)
  call void @llvm.lifetime.start.p0(ptr nonnull %self3.i), !noalias !91
; call <alloc::raw_vec::RawVecInner>::finish_grow
  call fastcc void @_RNvMs8_NtCsiKxZvHAeNSg_5alloc7raw_vecNtB5_11RawVecInner11finish_growCsktRAncOCxor_7codegen(ptr noalias nofree noundef align 8 captures(none) dereferenceable(24) %self3.i, i64 0, ptr nonnull inttoptr (i64 1 to ptr), i64 noundef range(i64 23, 8216) %_57.0.i.i), !noalias !91
  %_29.i = load i64, ptr %self3.i, align 8, !range !77, !noalias !91, !noundef !76
  %3 = trunc nuw i64 %_29.i to i1
  br i1 %3, label %bb11.i, label %bb1.bb12_crit_edge.i.i

bb1.bb12_crit_edge.i.i:                           ; preds = %bb9.i
  %4 = getelementptr inbounds nuw i8, ptr %self3.i, i64 8
  %v.0.i = load ptr, ptr %4, align 8, !noalias !91, !nonnull !76, !noundef !76
  call void @llvm.lifetime.end.p0(ptr nonnull %self3.i), !noalias !91
  store ptr %v.0.i, ptr %1, align 8, !alias.scope !91
  store i64 %_57.0.i.i, ptr %output.i, align 8, !alias.scope !91
  tail call void @llvm.experimental.noalias.scope.decl(metadata !94)
  %len.i.i.i = load i64, ptr %2, align 8, !alias.scope !97, !noalias !90, !noundef !76
  %_9.i.i.i = sub i64 %_57.0.i.i, %len.i.i.i
  %_7.i.i.i = icmp ult i64 %_9.i.i.i, 8
  br i1 %_7.i.i.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i.i, !prof !100

cleanup.i:                                        ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i99.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i81.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i63.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i47.i, %bb1.i34.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i28.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i.i
  %5 = landingpad { ptr, i32 }
          cleanup
  %output.val.i = load i64, ptr %output.i, align 8, !noalias !90
  %6 = icmp eq i64 %output.val.i, 0
  br i1 %6, label %bb7.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i.i

_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i.i: ; preds = %cleanup.i
  %output.val6.i = load ptr, ptr %1, align 8, !noalias !90, !nonnull !76, !noundef !76
  call void @free(ptr noundef nonnull %output.val6.i) #23, !dbg !101, !noalias !90
  br label %bb7.i

bb11.i:                                           ; preds = %bb9.i
  call void @llvm.lifetime.end.p0(ptr nonnull %self3.i), !noalias !91
  %7 = getelementptr inbounds nuw i8, ptr %_0, i64 8
  store i8 6, ptr %7, align 8, !alias.scope !85, !noalias !88
  store i64 -1, ptr %_0, align 8, !alias.scope !85, !noalias !88
  %output.val7.i = load i64, ptr %output.i, align 8, !noalias !90
  %8 = icmp eq i64 %output.val7.i, 0
  br i1 %8, label %_RINvNtCs90G41Ahx1TB_4core3ptr9drop_glueINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen.exit14.i, label %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i13.i

_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i13.i: ; preds = %bb11.i
  %output.val8.i = load ptr, ptr %1, align 8, !noalias !90, !nonnull !76, !noundef !76
  tail call void @free(ptr noundef nonnull %output.val8.i) #23, !dbg !101, !noalias !90
  br label %_RINvNtCs90G41Ahx1TB_4core3ptr9drop_glueINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen.exit14.i

_RINvNtCs90G41Ahx1TB_4core3ptr9drop_glueINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen.exit14.i: ; preds = %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i13.i, %bb11.i
  call void @llvm.lifetime.end.p0(ptr nonnull %output.i), !noalias !90
  br label %_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs6encode.exit

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i.i: ; preds = %bb1.bb12_crit_edge.i.i
; invoke <alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>
  invoke fastcc void @_RINvNvMs5_NtCsiKxZvHAeNSg_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsktRAncOCxor_7codegen(ptr noalias nofree noundef nonnull align 8 dereferenceable(24) %output.i, i64 noundef %len.i.i.i, i64 noundef 8)
          to label %.noexc.i unwind label %cleanup.i

.noexc.i:                                         ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i.i
  %len1.i.i = load i64, ptr %2, align 8, !alias.scope !94, !noalias !90, !noundef !76
  %_102.i.i = icmp sgt i64 %len1.i.i, -1
  tail call void @llvm.assume(i1 %_102.i.i)
  %self2.i.i18.pre.i = load i64, ptr %output.i, align 8, !range !75, !alias.scope !114, !noalias !90
  %_11.i.i.pre = load ptr, ptr %1, align 8, !alias.scope !94, !noalias !90
  br label %bb13.i

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i.i: ; preds = %bb1.bb12_crit_edge.i.i
  %_10.i.i = icmp sgt i64 %len.i.i.i, -1
  tail call void @llvm.assume(i1 %_10.i.i)
  br label %bb13.i

bb13.i:                                           ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i.i, %.noexc.i
  %_11.i.i = phi ptr [ %_11.i.i.pre, %.noexc.i ], [ %v.0.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i.i ]
  %self2.i.i18.i = phi i64 [ %self2.i.i18.pre.i, %.noexc.i ], [ %_57.0.i.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i.i ]
  %len4.i.i = phi i64 [ %len1.i.i, %.noexc.i ], [ %len.i.i.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i.i ]
  %dst.i.i = getelementptr inbounds nuw i8, ptr %_11.i.i, i64 %len4.i.i
  store i64 %nonce, ptr %dst.i.i, align 1, !noalias !119
  %9 = add nuw i64 %len4.i.i, 8
  store i64 %9, ptr %2, align 8, !alias.scope !94, !noalias !90
  %_22.i = trunc nuw nsw i64 %first.1 to i32
  tail call void @llvm.experimental.noalias.scope.decl(metadata !120)
  %_9.i.i19.i = sub i64 %self2.i.i18.i, %9
  %_7.i.i20.i = icmp ult i64 %_9.i.i19.i, 4
  br i1 %_7.i.i20.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i28.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i21.i, !prof !100

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i28.i: ; preds = %bb13.i
; invoke <alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>
  invoke fastcc void @_RINvNvMs5_NtCsiKxZvHAeNSg_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsktRAncOCxor_7codegen(ptr noalias nofree noundef nonnull align 8 dereferenceable(24) %output.i, i64 noundef %9, i64 noundef 4)
          to label %.noexc31.i unwind label %cleanup.i

.noexc31.i:                                       ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i28.i
  %len1.i29.i = load i64, ptr %2, align 8, !alias.scope !120, !noalias !90, !noundef !76
  %_102.i30.i = icmp sgt i64 %len1.i29.i, -1
  tail call void @llvm.assume(i1 %_102.i30.i)
  %_11.i25.pre.i = load ptr, ptr %1, align 8, !alias.scope !120, !noalias !90
  %self1.i.pre.i = load i64, ptr %output.i, align 8, !range !75, !alias.scope !121, !noalias !90
  br label %bb15.i

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i21.i: ; preds = %bb13.i
  %_10.i22.i = icmp sgt i64 %9, -1
  tail call void @llvm.assume(i1 %_10.i22.i)
  br label %bb15.i

bb15.i:                                           ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i21.i, %.noexc31.i
  %self1.i.i = phi i64 [ %self1.i.pre.i, %.noexc31.i ], [ %self2.i.i18.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i21.i ]
  %_11.i25.i = phi ptr [ %_11.i25.pre.i, %.noexc31.i ], [ %_11.i.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i21.i ]
  %len4.i24.i = phi i64 [ %len1.i29.i, %.noexc31.i ], [ %9, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i21.i ]
  %dst.i26.i = getelementptr inbounds nuw i8, ptr %_11.i25.i, i64 %len4.i24.i
  store i32 %_22.i, ptr %dst.i26.i, align 1, !noalias !124
  %10 = add nuw i64 %len4.i24.i, 4
  store i64 %10, ptr %2, align 8, !alias.scope !120, !noalias !90
  %_4.i.i = icmp eq i64 %10, %self1.i.i
  br i1 %_4.i.i, label %bb1.i34.i, label %bb17.i

bb1.i34.i:                                        ; preds = %bb15.i
; invoke <alloc::raw_vec::RawVec<u8>>::grow_one
  invoke void @_RNvMs7_NtCsiKxZvHAeNSg_5alloc7raw_vecINtB5_6RawVechE8grow_oneB7_(ptr noalias nofree noundef nonnull align 8 dereferenceable(24) %output.i)
          to label %bb1.i34.bb17_crit_edge.i unwind label %cleanup.i, !noalias !90

bb1.i34.bb17_crit_edge.i:                         ; preds = %bb1.i34.i
  %_14.i.pre.i = load ptr, ptr %1, align 8, !alias.scope !121, !noalias !90
  br label %bb17.i

bb17.i:                                           ; preds = %bb1.i34.bb17_crit_edge.i, %bb15.i
  %_14.i.i = phi ptr [ %_14.i.pre.i, %bb1.i34.bb17_crit_edge.i ], [ %_11.i25.i, %bb15.i ]
  %end.i.i = getelementptr inbounds nuw i8, ptr %_14.i.i, i64 %10
  store i8 0, ptr %end.i.i, align 1, !noalias !90
  %11 = add nuw i64 %len4.i24.i, 5
  store i64 %11, ptr %2, align 8, !alias.scope !121, !noalias !90
  %_32.i = add nuw nsw i32 %_22.i, 6
  call void @llvm.experimental.noalias.scope.decl(metadata !125)
  %self2.i.i37.i = load i64, ptr %output.i, align 8, !range !75, !alias.scope !128, !noalias !90, !noundef !76
  %_9.i.i38.i = sub i64 %self2.i.i37.i, %11
  %_7.i.i39.i = icmp ult i64 %_9.i.i38.i, 4
  br i1 %_7.i.i39.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i47.i, label %bb18.i, !prof !100

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i47.i: ; preds = %bb17.i
; invoke <alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>
  invoke fastcc void @_RINvNvMs5_NtCsiKxZvHAeNSg_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsktRAncOCxor_7codegen(ptr noalias nofree noundef nonnull align 8 dereferenceable(24) %output.i, i64 noundef %11, i64 noundef 4)
          to label %.noexc50.i unwind label %cleanup.i

.noexc50.i:                                       ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i47.i
  %len1.i48.i = load i64, ptr %2, align 8, !alias.scope !125, !noalias !90, !noundef !76
  br label %bb18.i

bb18.i:                                           ; preds = %.noexc50.i, %bb17.i
  %.sink.i = phi i64 [ %len1.i48.i, %.noexc50.i ], [ %11, %bb17.i ]
  %_10.i41.i = icmp sgt i64 %.sink.i, -1
  call void @llvm.assume(i1 %_10.i41.i)
  %_11.i44.i = load ptr, ptr %1, align 8, !alias.scope !125, !noalias !90, !nonnull !76, !noundef !76
  %dst.i45.i = getelementptr inbounds nuw i8, ptr %_11.i44.i, i64 %.sink.i
  store i32 %_32.i, ptr %dst.i45.i, align 1, !noalias !131
  %12 = add nuw i64 %.sink.i, 4
  store i64 %12, ptr %2, align 8, !alias.scope !125, !noalias !90
  call void @llvm.experimental.noalias.scope.decl(metadata !132)
  %self2.i.i53.i = load i64, ptr %output.i, align 8, !range !75, !alias.scope !135, !noalias !90, !noundef !76
  %_9.i.i54.i = sub i64 %self2.i.i53.i, %12
  %_7.i.i55.i = icmp ugt i64 %first.1, %_9.i.i54.i
  br i1 %_7.i.i55.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i63.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i56.i, !prof !100

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i63.i: ; preds = %bb18.i
; invoke <alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>
  invoke fastcc void @_RINvNvMs5_NtCsiKxZvHAeNSg_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsktRAncOCxor_7codegen(ptr noalias nofree noundef nonnull align 8 dereferenceable(24) %output.i, i64 noundef %12, i64 noundef %first.1)
          to label %.noexc66.i unwind label %cleanup.i

.noexc66.i:                                       ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i63.i
  %len1.i64.i = load i64, ptr %2, align 8, !alias.scope !132, !noalias !90, !noundef !76
  %_102.i65.i = icmp sgt i64 %len1.i64.i, -1
  call void @llvm.assume(i1 %_102.i65.i)
  br label %bb2.i58.i

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i56.i: ; preds = %bb18.i
  %_10.i57.i = icmp sgt i64 %12, -1
  call void @llvm.assume(i1 %_10.i57.i)
  %_6.not.i.i = icmp eq i64 %first.1, 0
  br i1 %_6.not.i.i, label %bb20.i, label %bb2.i58.i

bb2.i58.i:                                        ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i56.i, %.noexc66.i
  %len4.i59.i = phi i64 [ %len1.i64.i, %.noexc66.i ], [ %12, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i56.i ]
  %_11.i60.i = load ptr, ptr %1, align 8, !alias.scope !132, !noalias !90, !nonnull !76, !noundef !76
  %dst.i61.i = getelementptr inbounds nuw i8, ptr %_11.i60.i, i64 %len4.i59.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst.i61.i, ptr nonnull readonly align 1 %first.0, i64 %first.1, i1 false), !noalias !138
  %self2.i.i69.pre.i = load i64, ptr %output.i, align 8, !range !75, !alias.scope !139, !noalias !90
  br label %bb20.i

bb20.i:                                           ; preds = %bb2.i58.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i56.i
  %self2.i.i69.i = phi i64 [ %self2.i.i69.pre.i, %bb2.i58.i ], [ %self2.i.i53.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i56.i ]
  %len5.i.i = phi i64 [ %len4.i59.i, %bb2.i58.i ], [ %12, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i56.i ]
  %13 = add nuw i64 %len5.i.i, %first.1
  store i64 %13, ptr %2, align 8, !alias.scope !132, !noalias !90
  call void @llvm.experimental.noalias.scope.decl(metadata !144)
  %_9.i.i70.i = sub i64 %self2.i.i69.i, %13
  %_7.i.i71.i = icmp ult i64 %_9.i.i70.i, 6
  br i1 %_7.i.i71.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i81.i, label %bb22.i, !prof !100

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i81.i: ; preds = %bb20.i
; invoke <alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>
  invoke fastcc void @_RINvNvMs5_NtCsiKxZvHAeNSg_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsktRAncOCxor_7codegen(ptr noalias nofree noundef nonnull align 8 dereferenceable(24) %output.i, i64 noundef %13, i64 noundef 6)
          to label %.noexc84.i unwind label %cleanup.i

.noexc84.i:                                       ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i81.i
  %len1.i82.i = load i64, ptr %2, align 8, !alias.scope !144, !noalias !90, !noundef !76
  br label %bb22.i

bb22.i:                                           ; preds = %.noexc84.i, %bb20.i
  %len1.i82.i.sink = phi i64 [ %len1.i82.i, %.noexc84.i ], [ %13, %bb20.i ]
  %_102.i83.i = icmp sgt i64 %len1.i82.i.sink, -1
  call void @llvm.assume(i1 %_102.i83.i)
  %_11.i77.i = load ptr, ptr %1, align 8, !alias.scope !144, !noalias !90, !nonnull !76, !noundef !76
  %dst.i78.i = getelementptr inbounds nuw i8, ptr %_11.i77.i, i64 %len1.i82.i.sink
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(6) %dst.i78.i, ptr noundef nonnull readonly align 1 dereferenceable(6) @alloc_6d44daf22e8424e75fe857a1d4048a82, i64 6, i1 false), !noalias !145
  %self2.i.i87.pre.i = load i64, ptr %output.i, align 8, !range !75, !alias.scope !146, !noalias !90
  %14 = add nuw i64 %len1.i82.i.sink, 6
  store i64 %14, ptr %2, align 8, !alias.scope !144, !noalias !90
  call void @llvm.experimental.noalias.scope.decl(metadata !151)
  %_9.i.i88.i = sub i64 %self2.i.i87.pre.i, %14
  %_7.i.i89.i = icmp ugt i64 %last.1, %_9.i.i88.i
  br i1 %_7.i.i89.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i99.i, label %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i90.i, !prof !100

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i99.i: ; preds = %bb22.i
; invoke <alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>
  invoke fastcc void @_RINvNvMs5_NtCsiKxZvHAeNSg_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsktRAncOCxor_7codegen(ptr noalias nofree noundef nonnull align 8 dereferenceable(24) %output.i, i64 noundef %14, i64 noundef %last.1)
          to label %.noexc102.i unwind label %cleanup.i

.noexc102.i:                                      ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.thread.i99.i
  %len1.i100.i = load i64, ptr %2, align 8, !alias.scope !151, !noalias !90, !noundef !76
  %_102.i101.i = icmp sgt i64 %len1.i100.i, -1
  call void @llvm.assume(i1 %_102.i101.i)
  br label %bb2.i93.i

_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i90.i: ; preds = %bb22.i
  %_10.i91.i = icmp sgt i64 %14, -1
  call void @llvm.assume(i1 %_10.i91.i)
  %_6.not.i92.i = icmp eq i64 %last.1, 0
  br i1 %_6.not.i92.i, label %bb24.i, label %bb2.i93.i

bb2.i93.i:                                        ; preds = %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i90.i, %.noexc102.i
  %len4.i94.i = phi i64 [ %len1.i100.i, %.noexc102.i ], [ %14, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i90.i ]
  %_11.i95.i = load ptr, ptr %1, align 8, !alias.scope !151, !noalias !90, !nonnull !76, !noundef !76
  %dst.i96.i = getelementptr inbounds nuw i8, ptr %_11.i95.i, i64 %len4.i94.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst.i96.i, ptr nonnull readonly align 1 %last.0, i64 %last.1, i1 false), !noalias !152
  br label %bb24.i

bb24.i:                                           ; preds = %bb2.i93.i, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i90.i
  %len5.i98.i = phi i64 [ %len4.i94.i, %bb2.i93.i ], [ %14, %_RNvMs_NtCsiKxZvHAeNSg_5alloc3vecINtB4_3VechE7reserveCsktRAncOCxor_7codegen.exit.i90.i ]
  %15 = add nuw i64 %len5.i98.i, %last.1
  store i64 %15, ptr %2, align 8, !alias.scope !151, !noalias !90
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 8 dereferenceable(24) %_0, ptr noundef nonnull align 8 dereferenceable(24) %output.i, i64 24, i1 false), !noalias !88
  call void @llvm.lifetime.end.p0(ptr nonnull %output.i), !noalias !90
  br label %_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs6encode.exit

bb7.i:                                            ; preds = %_RNvXs1_NtCsiKxZvHAeNSg_5alloc5allocNtB5_6GlobalNtNtCs90G41Ahx1TB_4core5alloc9Allocator10deallocate.exit.i.i.i4.i.i, %cleanup.i
  resume { ptr, i32 } %5

_RNvMs_CsktRAncOCxor_7codegenNtB4_12ResponseArgs6encode.exit: ; preds = %bb24.i, %_RINvNtCs90G41Ahx1TB_4core3ptr9drop_glueINtNtCsiKxZvHAeNSg_5alloc3vec3VechEECsktRAncOCxor_7codegen.exit14.i, %bb8.i
  ret void
}

