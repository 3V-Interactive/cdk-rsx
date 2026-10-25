            loop  ;; label = @5
              i64.const 17
              local.set 10
              i64.const 1101912
              local.set 11
              block  ;; label = @6
                local.get 3
                local.get 9
                i64.add
                local.tee 1
                i64.load8_u
                local.tee 2
                i64.const 53
                i64.le_u
                br_if 0 (;@6;)
                i64.const 2
                local.set 1
                br 2 (;@4;)
              end
              local.get 1
              i64.const 3
              i64.add
              i32.load8_u
              local.set 12
              local.get 1
              i64.const 2
              i64.add
              i32.load8_u
              local.set 7
              local.get 1
              i64.const 1
              i64.add
              i32.load8_u
              local.set 8
              i64.const 2
              local.set 1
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
              local.get 8
              i32.const 255
              i32.and
              i32.const 53
              i32.gt_u
              br_if 1 (;@4;)
              i64.const 2
              local.set 1
              local.get 4
              local.get 8
              i64.extend_i32_u
              i64.const 255
              i64.and
              i64.const 2
              i64.shl
              i64.add
              local.tee 2
              local.get 2
              i32.load
              i32.const 1
              i32.add
              i32.store
              local.get 7
              i32.const 255
              i32.and
              i32.const 53
              i32.gt_u
              br_if 1 (;@4;)
              i64.const 2
              local.set 1
              local.get 4
              local.get 7
              i64.extend_i32_u
              i64.const 255
              i64.and
              i64.const 2
              i64.shl
              i64.add
              local.tee 2
              local.get 2
              i32.load
              i32.const 1
              i32.add
              i32.store
              local.get 12
              i32.const 255
              i32.and
              i32.const 53
              i32.gt_u
              br_if 1 (;@4;)
              local.get 4
              local.get 12
              i64.extend_i32_u
              i64.const 255
              i64.and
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
              i64.const 4
              i64.add
              local.tee 9
              i64.const 4096
              i64.eq
              br_if 2 (;@3;)
              br 0 (;@5;)
            end
