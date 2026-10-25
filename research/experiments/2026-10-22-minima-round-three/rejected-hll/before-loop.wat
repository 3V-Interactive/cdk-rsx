            loop  ;; label = @5
              i64.const 17
              local.set 11
              i64.const 1101928
              local.set 12
              block  ;; label = @6
                local.get 10
                local.get 9
                i64.add
                local.tee 1
                i64.load8_u
                local.tee 2
                i64.const 53
                i64.le_u
                br_if 0 (;@6;)
                i64.const 2
                local.set 3
                br 2 (;@4;)
              end
              i64.const 2
              local.set 3
              local.get 4
              local.get 2
              i64.const 2
              i64.shl
              i64.add
              local.tee 2
              local.get 2
              i32.load
              i32.const 1
              i32.add
              i32.store
              local.get 1
              i64.const 1
              i64.add
              i64.load8_u
              local.tee 1
              i64.const 53
              i64.gt_u
              br_if 1 (;@4;)
              local.get 4
              local.get 1
              i64.const 2
              i64.shl
              i64.add
              local.tee 1
              local.get 1
              i32.load
              i32.const 1
              i32.add
              i32.store
              local.get 9
              i64.const 2
              i64.add
              local.tee 9
              i64.const 4096
              i64.eq
              br_if 2 (;@3;)
              br 0 (;@5;)
            end
