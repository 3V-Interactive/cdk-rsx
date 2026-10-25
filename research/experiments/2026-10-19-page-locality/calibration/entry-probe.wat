
(module
  (import "ic0" "msg_arg_data_copy" (func $msg_arg_data_copy (param i64 i64 i64)))
  (import "ic0" "msg_reply" (func $msg_reply))
  (import "ic0" "canister_self_size" (func $canister_self_size (result i64)))
  (import "ic0" "canister_self_copy" (func $canister_self_copy (param i64 i64 i64)))
  (import "ic0" "call_new" (func $call_new (param i64 i64 i64 i64 i64 i64 i64 i64)))
  (import "ic0" "call_data_append" (func $call_data_append (param i64 i64)))
  (import "ic0" "call_perform" (func $call_perform (result i32)))
  (import "ic0" "global_timer_set" (func $global_timer_set (param i64) (result i64)))
  (memory (export "memory") i64 64)
  (table 2 funcref)
  (elem (i32.const 0) func $on_reply $on_reject)
  (data (i64.const 1024) "touch")
  (data (i64.const 1040) "\0c\00\00\00\00\00\00\00\0d\00\00\00\00\00\00\00")

  (func $touch
    (call $msg_arg_data_copy (i64.const 0) (i64.const 0) (i64.const 16))
    (i64.store
      (i64.mul (i64.load (i64.const 8)) (i64.const 65536))
      (i64.load (i64.mul (i64.load (i64.const 0)) (i64.const 65536))))
    (call $msg_reply))

  (func $call_self
    (call $canister_self_copy (i64.const 2048) (i64.const 0) (call $canister_self_size))
    (call $call_new
      (i64.const 2048) (call $canister_self_size)
      (i64.const 1024) (i64.const 5)
      (i64.const 0) (i64.const 0)
      (i64.const 1) (i64.const 0))
    (call $call_data_append (i64.const 1040) (i64.const 16))
    (drop (call $call_perform)))

  (func $on_reply (param i64)
    (i64.store (i64.const 1310720) (i64.const 1))
    (call $msg_reply))

  (func $on_reject (param i64)
    (call $msg_reply))

  (func $set_timer
    (drop (call $global_timer_set (i64.const 1)))
    (call $msg_reply))

  (func $timer
    (i64.store (i64.const 1966080) (i64.const 1)))

  (func $trap
    (i64.store (i64.const 2621440) (i64.const 1))
    unreachable)

  (export "canister_update touch" (func $touch))
  (export "canister_query peek" (func $touch))
  (export "canister_update call_self" (func $call_self))
  (export "canister_update set_timer" (func $set_timer))
  (export "canister_update trap" (func $trap))
  (export "canister_global_timer" (func $timer))
)
