;; The same module runs on two fresh canisters. The one-byte case and
;; peer ID are the entire test input. No SDK or application code is linked.
(module
  (import "ic0" "msg_arg_data_size" (func $size (result i32)))
  (import "ic0" "msg_arg_data_copy" (func $copy (param i32 i32 i32)))
  (import "ic0" "msg_reply_data_append" (func $append (param i32 i32)))
  (import "ic0" "msg_reply" (func $reply))
  (import "ic0" "msg_reject" (func $reject (param i32 i32)))
  (import "ic0" "msg_reject_code" (func $reject_code (result i32)))
  (import "ic0" "msg_reject_msg_size" (func $reject_size (result i32)))
  (import "ic0" "msg_reject_msg_copy" (func $reject_copy (param i32 i32 i32)))
  (import "ic0" "trap" (func $trap (param i32 i32)))
  (import "ic0" "call_new" (func $new (param i32 i32 i32 i32 i32 i32 i32 i32)))
  (import "ic0" "call_data_append" (func $data (param i32 i32)))
  (import "ic0" "call_cycles_add128" (func $attach (param i64 i64)))
  (import "ic0" "call_with_best_effort_response" (func $bounded (param i32)))
  (import "ic0" "call_on_cleanup" (func $cleanup (param i32 i32)))
  (import "ic0" "call_perform" (func $perform (result i32)))
  (import "ic0" "msg_cycles_available128" (func $available (param i32)))
  (import "ic0" "msg_cycles_accept128" (func $accept (param i64 i64 i32)))
  (import "ic0" "msg_cycles_refunded128" (func $refund (param i32)))
  (memory (export "memory") 1)
  (table 5 funcref)
  (elem (i32.const 0) $returned $rejected $clean $late $unexpected)
  (data (i32.const 128) "receiveping")
  (data (i32.const 144) "refused")
  (data (i32.const 160) "before-accept")
  (data (i32.const 176) "after-accept")
  (data (i32.const 192) "after-reply")
  (data (i32.const 208) "after-suspend")
  (data (i32.const 224) "cleanup-trap")
  (data (i32.const 240) "refund=0000000000000000")
  (data (i32.const 272) "0123456789abcdef")

  ;; At offset 32 both roles expose an observed u128 amount. Offset 48
  ;; marks entry into a callback on A, or suspension on B. Offset 52 marks
  ;; committed cleanup on A. Offset 56 records availability just before
  ;; the first acceptance on B. It rolls back with other memory writes.
  (func (export "canister_query state")
    (call $append (i32.const 32) (i32.const 40)) (call $reply))
  (func $mode (result i32) (i32.load8_u (i32.const 0)))
  (func $input
    (if (i32.gt_u (call $size) (i32.const 30)) (then unreachable))
    (call $copy (i32.const 0) (i32.const 0) (call $size)))
  (func $send
    (if (call $perform) (then unreachable)))

  ;; Only mode 11 asks for a bounded-wait response.
  (func (export "canister_update forward")
    (call $input)
    (call $new (i32.const 1) (i32.sub (call $size) (i32.const 1))
      (i32.const 128) (i32.const 7) (i32.const 0) (i32.const 0) (i32.const 1) (i32.const 0))
    (call $data (i32.const 0) (call $size))
    (call $attach (i64.const 0) (i64.const 10000000000))
    (if (i32.eq (call $mode) (i32.const 11)) (then (call $bounded (i32.const 2))))
    (call $cleanup (i32.const 2) (i32.const 0))
    (call $send))

  ;; B observes and partially accepts the actual attached amount.
  (func (export "canister_update receive")
    (call $input)
    ;; Compare the replica with the spec in the same execution. Modes
    ;; 8 and 9 stage their response BEFORE reading or accepting cycles.
    (if (i32.eq (call $mode) (i32.const 8)) (then (call $reply)))
    (if (i32.eq (call $mode) (i32.const 9)) (then (call $reject (i32.const 144) (i32.const 7))))
    (call $available (i32.const 56))
    ;; Mode 10 returns normally without replying or leaving work pending.
    (if (i32.and (i32.ge_u (call $mode) (i32.const 8)) (i32.le_u (call $mode) (i32.const 10))) (then
      (call $accept (i64.const 0) (i64.const 4000000000) (i32.const 32))
      return))
    (if (i64.ne (i64.load (i32.const 56)) (i64.const 10000000000)) (then unreachable))
    (if (i32.eq (call $mode) (i32.const 2)) (then (call $trap (i32.const 160) (i32.const 13))))
    (call $accept (i64.const 0) (i64.const 4000000000) (i32.const 32))
    (if (i64.ne (i64.load (i32.const 32)) (i64.const 4000000000)) (then unreachable))
    (if (i32.eq (call $mode) (i32.const 1)) (then (call $reject (i32.const 144) (i32.const 7)) return))
    (if (i32.eq (call $mode) (i32.const 3)) (then (call $trap (i32.const 176) (i32.const 12))))
    (if (i32.eq (call $mode) (i32.const 5)) (then
      ;; B commits the first acceptance before resuming on its self-call.
      (i32.store (i32.const 48) (i32.const 1))
      (call $new (i32.const 1) (i32.sub (call $size) (i32.const 1))
        (i32.const 135) (i32.const 4) (i32.const 3) (i32.const 0) (i32.const 4) (i32.const 0))
      (call $send) return))
    (call $reply)
    (if (i32.eq (call $mode) (i32.const 4)) (then (call $trap (i32.const 192) (i32.const 11)))))
  (func (export "canister_update ping") (call $reply))
  (func $unexpected (param i32) unreachable)
  (func $late (param i32)
    ;; Tentatively accept the remainder. Only this second acceptance rolls back.
    (call $accept (i64.const 0) (i64.const 6000000000) (i32.const 32))
    (if (i64.ne (i64.load (i32.const 32)) (i64.const 6000000000)) (then unreachable))
    (call $trap (i32.const 208) (i32.const 13)))

  ;; The diagnostic survives when the reply callback cannot commit memory.
  ;; Encode all 16 hex digits of the low word after checking the high word.
  (func $trap_with_refund (local $v i64) (local $i i32)
    (if (i64.ne (i64.load (i32.const 40)) (i64.const 0)) (then unreachable))
    (local.set $v (i64.load (i32.const 32)))
    (local.set $i (i32.const 263))
    (loop $digit
      (local.set $i (i32.sub (local.get $i) (i32.const 1)))
      (i32.store8 (local.get $i)
        (i32.load8_u offset=272 (i32.and (i32.wrap_i64 (local.get $v)) (i32.const 15))))
      (local.set $v (i64.shr_u (local.get $v) (i64.const 4)))
      (br_if $digit (i32.gt_u (local.get $i) (i32.const 247))))
    (call $trap (i32.const 240) (i32.const 23)))
  (func $record
    (call $refund (i32.const 32))
    (i32.store (i32.const 48) (i32.add (i32.load (i32.const 48)) (i32.const 1))))
  (func $returned (param i32)
    (call $record)
    (if (i32.or (i32.eq (call $mode) (i32.const 6)) (i32.eq (call $mode) (i32.const 7)))
      (then (call $trap_with_refund)))
    (call $reply))
  (func $rejected (param i32)
    (call $record)
    (i32.store (i32.const 96) (call $reject_code))
    (call $append (i32.const 96) (i32.const 4))
    (call $reject_copy (i32.const 1024) (i32.const 0) (call $reject_size))
    (call $append (i32.const 1024) (call $reject_size))
    (call $reply))
  (func $clean (param i32)
    (if (i32.load (i32.const 48)) (then unreachable))
    (i32.store (i32.const 52) (i32.const 1))
    (if (i32.eq (call $mode) (i32.const 7)) (then (call $trap (i32.const 224) (i32.const 12)))))
)
