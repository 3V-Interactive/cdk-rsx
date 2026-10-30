  (func $_RNvMst_NtCs9dPVX9KajVc_21rrt_fourcans_canister8protocolNtB5_18CommandMessageArgs11encode_into (type 6) (param i64 i64 i64 i64)
    (local i64 i64 i64 i64 i64 i64 i64 i64 i64 i64 v128 i32)
    global.get $__stack_pointer
    i64.const 32
    i64.sub
    local.tee 4
    global.set $__stack_pointer
    block  ;; label = @1
      block  ;; label = @2
        block  ;; label = @3
          local.get 1
          i64.load offset=8
          local.tee 5
          i64.const 1000000
          i64.gt_u
          br_if 0 (;@3;)
          local.get 1
          i64.load offset=24
          local.tee 6
          i64.const 1000000
          i64.gt_u
          br_if 0 (;@3;)
          local.get 1
          i64.load offset=40
          local.tee 7
          i64.const 1000000
          i64.gt_u
          br_if 0 (;@3;)
          local.get 1
          i64.load offset=56
          local.tee 8
          i64.const 256
          i64.gt_u
          br_if 0 (;@3;)
          local.get 1
          i64.load offset=72
          local.tee 9
          i64.const 1000001
          i64.lt_u
          br_if 1 (;@2;)
        end
        local.get 0
        i64.const 0
        i64.store
        local.get 0
        i32.const 0
        i32.store8 offset=8
        br 1 (;@1;)
      end
      block  ;; label = @2
        local.get 5
        i64.const 36
        i64.add
        local.tee 10
        local.get 6
        i64.add
        local.tee 11
        local.get 7
        i64.add
        local.tee 12
        local.get 8
        i64.add
        local.get 9
        i64.add
        local.tee 13
        local.get 3
        i64.le_u
        br_if 0 (;@2;)
        local.get 0
        i64.const 0
        i64.store
        local.get 0
        i32.const 3
        i32.store8 offset=8
        br 1 (;@1;)
      end
      local.get 2
      i32.const 0
      i32.store offset=32 align=1
      local.get 2
      v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000
      local.tee 14
      v128.store offset=17 align=1
      local.get 2
      local.get 14
      v128.store offset=1 align=1
      local.get 2
      local.get 1
      i32.load8_u offset=96
      i32.store8
      local.get 4
      local.get 2
      i64.store offset=8
      local.get 4
      local.get 13
      i64.store offset=16
      i32.const 3
      local.set 15
      block  ;; label = @2
        block  ;; label = @3
          block  ;; label = @4
            block  ;; label = @5
              block  ;; label = @6
                block  ;; label = @7
                  local.get 10
                  local.get 13
                  i64.gt_u
                  br_if 0 (;@7;)
                  block  ;; label = @8
                    local.get 5
                    i64.eqz
                    br_if 0 (;@8;)
                    local.get 2
                    i64.const 36
                    i64.add
                    local.get 1
                    i64.load
                    local.get 5
                    memory.copy
                  end
                  local.get 2
                  local.get 10
                  i32.wrap_i64
                  i32.const -36
                  i32.add
                  i32.store offset=1 align=1
                  local.get 11
                  local.get 13
                  i64.gt_u
                  br_if 0 (;@7;)
                  block  ;; label = @8
                    local.get 6
                    i64.eqz
                    br_if 0 (;@8;)
                    local.get 2
                    local.get 10
                    i64.add
                    local.get 1
                    i64.load offset=16
                    local.get 6
                    memory.copy
                  end
                  local.get 2
                  local.get 11
                  i32.wrap_i64
                  i32.const -36
                  i32.add
                  i32.store offset=5 align=1
                  local.get 12
                  local.get 13
                  i64.gt_u
                  br_if 0 (;@7;)
                  block  ;; label = @8
                    local.get 7
                    i64.eqz
                    br_if 0 (;@8;)
                    local.get 2
                    local.get 11
                    i64.add
                    local.get 1
                    i64.load offset=32
                    local.get 7
                    memory.copy
                  end
                  local.get 4
                  local.get 12
                  i64.store offset=24
                  local.get 2
                  local.get 12
                  i32.wrap_i64
                  i32.const -36
                  i32.add
                  i32.store offset=9 align=1
                  local.get 4
                  i64.const 8
                  i64.add
                  local.get 1
                  i64.load offset=48
                  local.get 8
                  call $_RINvMs0_NtCs5q0vEzJghyf_16cdk_rsx_tripwire7builderINtB6_7BuilderKj24_E5bytesKj100_ECs9dPVX9KajVc_21rrt_fourcans_canister
                  local.tee 15
                  i32.const 255
                  i32.and
                  i32.const 255
                  i32.ne
                  br_if 0 (;@7;)
                  local.get 4
                  i64.load offset=16
                  local.tee 2
                  i64.const 17
                  i64.le_u
                  br_if 1 (;@6;)
                  local.get 4
                  i64.load offset=8
                  local.tee 3
                  local.get 1
                  i32.load8_u offset=97
                  i32.store8 offset=17
                  i32.const 0
                  local.set 15
                  local.get 4
                  i64.load offset=24
                  local.tee 6
                  local.get 9
                  i64.add
                  local.tee 5
                  local.get 6
                  i64.lt_u
                  br_if 0 (;@7;)
                  local.get 5
                  i64.const 4294967295
                  i64.gt_u
                  br_if 0 (;@7;)
                  i32.const 3
                  local.set 15
                  local.get 5
                  local.get 2
                  i64.gt_u
                  br_if 0 (;@7;)
                  block  ;; label = @8
                    local.get 9
                    i64.eqz
                    br_if 0 (;@8;)
                    local.get 3
                    local.get 6
                    i64.add
                    local.get 1
                    i64.load offset=64
                    local.get 9
                    memory.copy
                  end
                  local.get 2
                  i64.const 18
                  i64.eq
                  br_if 2 (;@5;)
                  local.get 3
                  local.get 1
                  i32.load8_u offset=98
                  i32.store8 offset=18
                  local.get 2
                  i64.const 26
                  i64.le_u
                  br_if 3 (;@4;)
                  local.get 3
                  local.get 1
                  i64.load offset=80
                  i64.store offset=19 align=1
                  local.get 2
                  i64.const 27
                  i64.eq
                  br_if 4 (;@3;)
                  local.get 3
                  local.get 1
                  i32.load8_u offset=99
                  i32.store8 offset=27
                  local.get 2
                  i64.const 35
                  i64.le_u
                  br_if 5 (;@2;)
                  local.get 0
                  local.get 5
                  i64.store offset=8
                  local.get 0
                  local.get 3
                  i64.store
                  local.get 3
                  local.get 1
                  i64.load offset=88
                  i64.store offset=28 align=1
                  br 6 (;@1;)
                end
                local.get 0
                i64.const 0
                i64.store
                local.get 0
                local.get 15
                i32.store8 offset=8
                br 5 (;@1;)
              end
              i64.const 17
              i64.const 18
              local.get 2
              i64.const 1096728
              call $_RNvNtNtCsbj3OgJ0fL7e_4core5slice5index16slice_index_fail
              unreachable
            end
            i64.const 18
            i64.const 19
            i64.const 18
            i64.const 1096728
            call $_RNvNtNtCsbj3OgJ0fL7e_4core5slice5index16slice_index_fail
            unreachable
          end
          i64.const 19
          i64.const 27
          local.get 2
          i64.const 1096728
          call $_RNvNtNtCsbj3OgJ0fL7e_4core5slice5index16slice_index_fail
          unreachable
        end
        i64.const 27
        i64.const 28
        i64.const 27
        i64.const 1096728
        call $_RNvNtNtCsbj3OgJ0fL7e_4core5slice5index16slice_index_fail
        unreachable
      end
      i64.const 28
      i64.const 36
      local.get 2
      i64.const 1096728
      call $_RNvNtNtCsbj3OgJ0fL7e_4core5slice5index16slice_index_fail
      unreachable
    end
    local.get 4
    i64.const 32
    i64.add
    global.set $__stack_pointer)
