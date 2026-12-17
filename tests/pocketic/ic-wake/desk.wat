;; One due job. Byte offsets 0..7 hold mode, primed, heartbeat seen, timer
;; saw heartbeat, durable deadline, committed timer runs, effects, old timer.
;; Timestamp classes 0, 1, 9 represent inactive, due, and far in the future.
(module
  (import "ic0" "global_timer_set" (func $set (param i64) (result i64)))
  (import "ic0" "time" (func $time (result i64)))
  (import "ic0" "msg_arg_data_copy" (func $copy (param i32 i32 i32)))
  (import "ic0" "msg_reply_data_append" (func $append (param i32 i32)))
  (import "ic0" "msg_reply" (func $reply))
  (memory (export "memory") 1)
  (global $future i64 (i64.const 9000000000000000000))
  (func $mode (result i32) (i32.load8_u (i32.const 0)))
  (func $arm (param $time i64)
    (if (i64.ne (call $set (local.get $time)) (i64.const 0)) (then unreachable)))
  (func (export "canister_update arm")
    (memory.fill (i32.const 0) (i32.const 0) (i32.const 24))
    (call $copy (i32.const 0) (i32.const 0) (i32.const 1))
    (i32.store8 (i32.const 4) (i32.const 1))
    (call $arm (i64.const 1))
    (call $reply))
  (func $settle
    (i32.store8 (i32.const 4) (i32.const 0))
    (i32.store8 (i32.const 6) (i32.add (i32.load8_u (i32.const 6)) (i32.const 1))))
  (func (export "canister_heartbeat")
    ;; Act once, strictly after the priming round.
    (if (i32.eqz (i32.load8_u (i32.const 1))) (then return))
    (if (i32.load8_u (i32.const 2)) (then return))
    (if (i64.le_u (call $time) (i64.load (i32.const 8))) (then return))
    (i32.store8 (i32.const 2) (i32.const 1))
    (i64.store (i32.const 16) (call $set (i64.const 0)))
    (if (i32.eq (call $mode) (i32.const 2)) (then
      ;; Cancel work and the timer.
      (i32.store8 (i32.const 4) (i32.const 0)) return))
    (if (i32.or (i32.eq (call $mode) (i32.const 3)) (i32.eq (call $mode) (i32.const 4))) (then
      ;; Move the job and the timer together.
      (i32.store8 (i32.const 4) (i32.const 9))
      (call $arm (global.get $future)) return))
    (if (i32.eq (call $mode) (i32.const 7)) (then (call $settle)))
    (call $arm (i64.load (i32.const 16))))
  (func (export "canister_global_timer")
    (i32.store8 (i32.const 5) (i32.add (i32.load8_u (i32.const 5)) (i32.const 1)))
    (if (i32.eqz (i32.load8_u (i32.const 1))) (then
      (i32.store8 (i32.const 1) (i32.const 1))
      (i64.store (i32.const 8) (call $time))
      (call $arm (i64.const 1)) return))
    (i32.store8 (i32.const 3) (i32.load8_u (i32.const 2)))
    (if (i32.eq (i32.load8_u (i32.const 4)) (i32.const 1)) (then (call $settle)))
    (if (i32.or (i32.eq (call $mode) (i32.const 5)) (i32.eq (call $mode) (i32.const 6))) (then
      (call $arm (global.get $future))
      (if (i32.eq (call $mode) (i32.const 5)) (then unreachable))
      ;; System tasks cannot reply.
      (call $reply)))
    (if (i32.and (i32.eq (call $mode) (i32.const 4))
                 (i32.eq (i32.load8_u (i32.const 4)) (i32.const 9)))
      (then (call $arm (global.get $future)))))
  (func (export "canister_update probe")
    (i64.store (i32.const 8) (call $set (i64.const 0)))
    (call $append (i32.const 0) (i32.const 24))
    (call $reply))
  (func (export "canister_on_low_wasm_memory")
    (i32.store (i32.const 24) (i32.add (i32.load (i32.const 24)) (i32.const 1))))
  (func (export "canister_query hooks")
    (call $append (i32.const 24) (i32.const 4))
    (call $reply)))
