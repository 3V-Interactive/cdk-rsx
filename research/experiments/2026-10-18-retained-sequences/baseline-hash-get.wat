  (func $_RNvMs5_NtNtCs7NCrFn21ZGy_19cdk_rsx_collections8retained8hash_mapINtB5_13HashMapReaderyyE3getCscoWSvUmisq9_24retained_native_canister (type 16) (param i64 i64 i64)
    (local i64 i64 i64 i64 i64 i64 i64 i64 i64 i64 i64 i64)
    global.get $__stack_pointer
    i64.const 32
    i64.sub
    local.tee 3
    global.set $__stack_pointer
    local.get 3
    i64.const 8
    i64.add
    local.get 2
    call $_RNvXsa_NtCs7NCrFn21ZGy_19cdk_rsx_collections7hashingyNtB5_10StableHash11stable_hash
    local.get 3
    i64.load offset=16
    local.set 4
    block  ;; label = @1
      block  ;; label = @2
        local.get 3
        i64.load offset=8
        local.tee 5
        i64.const -1
        i64.eq
        br_if 0 (;@2;)
        local.get 0
        local.get 3
        i64.load offset=24
        i64.store offset=16
        local.get 0
        local.get 4
        i64.store offset=8
        local.get 0
        local.get 5
        i64.store
        br 1 (;@1;)
      end
      block  ;; label = @2
        local.get 1
        i64.load offset=8
        local.tee 6
        local.get 1
        i64.load
        local.tee 7
        local.get 1
        i64.load offset=16
        i64.add
        local.tee 8
        local.get 1
        i64.load offset=24
        i64.const -1
        i64.add
        local.tee 9
        local.get 4
        i64.const 1
        local.get 4
        i64.const 1
        i64.gt_u
        select
        local.tee 10
        i64.and
        local.tee 5
        i64.const 13
        i64.shr_u
        i64.const 24
        i64.mul
        i64.add
        i64.const 32
        i64.add
        i64.load align=1
        local.tee 4
        i64.lt_u
        br_if 0 (;@2;)
        local.get 1
        i64.load offset=32
        i64.const 24
        i64.mul
        local.tee 11
        local.get 6
        local.get 4
        i64.sub
        i64.gt_u
        br_if 0 (;@2;)
        local.get 2
        i64.load
        local.set 12
        local.get 1
        i64.load offset=40
        local.set 13
        loop  ;; label = @3
          block  ;; label = @4
            block  ;; label = @5
              block  ;; label = @6
                block  ;; label = @7
                  local.get 7
                  local.get 4
                  i64.add
                  local.tee 14
                  local.get 5
                  i64.const 3
                  i64.shl
                  i64.const 65528
                  i64.and
                  local.tee 2
                  i64.add
                  i64.load align=1
                  local.tee 4
                  i64.eqz
                  i32.eqz
                  br_if 0 (;@7;)
                  i64.const 0
                  local.set 4
                  br 1 (;@6;)
                end
                local.get 4
                local.get 10
                i64.ne
                br_if 2 (;@4;)
                local.get 14
                local.get 13
                i64.add
                local.get 2
                i64.add
                i64.load align=1
                local.get 12
                i64.ne
                br_if 2 (;@4;)
                local.get 6
                local.get 8
                local.get 5
                i64.const 13
                i64.shr_u
                i64.const 24
                i64.mul
                i64.add
                i64.const 32
                i64.add
                i64.load align=1
                local.tee 4
                i64.lt_u
                br_if 1 (;@5;)
                local.get 11
                local.get 6
                local.get 4
                i64.sub
                i64.gt_u
                br_if 1 (;@5;)
                local.get 7
                local.get 4
                i64.add
                local.get 1
                i64.load offset=48
                i64.add
                local.get 2
                i64.add
                i64.load align=1
                local.set 5
                i64.const 1
                local.set 4
              end
              local.get 0
              local.get 5
              i64.store offset=16
              local.get 0
              local.get 4
              i64.store offset=8
              local.get 0
              i64.const -1
              i64.store
              br 4 (;@1;)
            end
            i64.const 1086128
            i64.const 47
            i64.const 1086152
            call $_RNvNtCskWZPj53a0AE_4core9panicking9panic_fmt
            unreachable
          end
          local.get 6
          local.get 8
          local.get 5
          i64.const 1
          i64.add
          local.get 9
          i64.and
          local.tee 5
          i64.const 13
          i64.shr_u
          i64.const 24
          i64.mul
          i64.add
          i64.const 32
          i64.add
          i64.load align=1
          local.tee 4
          i64.lt_u
          br_if 1 (;@2;)
          local.get 11
          local.get 6
          local.get 4
          i64.sub
          i64.le_u
          br_if 0 (;@3;)
        end
      end
      i64.const 1086128
      i64.const 47
      i64.const 1086152
      call $_RNvNtCskWZPj53a0AE_4core9panicking9panic_fmt
      unreachable
    end
    local.get 3
    i64.const 32
    i64.add
    global.set $__stack_pointer)
