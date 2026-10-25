(module
  ;; Diagnostic System API probe, deliberately independent of the SDK wrapper.
  ;; Inputs are eight [operation, address, length, other] little-endian u64s.
  (import "ic0" "performance_counter" (func $counter (param i32) (result i64)))
  (import "ic0" "msg_arg_data_size" (func $arg_size (result i64)))
  (import "ic0" "msg_arg_data_copy" (func $arg_copy (param i64 i64 i64)))
  (import "ic0" "msg_reply_data_append" (func $reply_append (param i64 i64)))
  (import "ic0" "msg_reply" (func $reply))
  (import "ic0" "stable64_size" (func $stable_size (result i64)))
  (import "ic0" "stable64_grow" (func $stable_grow (param i64) (result i64)))
  (import "ic0" "stable64_read" (func $stable_read (param i64 i64 i64)))
  (import "ic0" "stable64_write" (func $stable_write (param i64 i64 i64)))
  (memory (export "memory") i64 128 98304)
  (global $sink (mut i64) (i64.const 0))

  (func (export "canister_init")
    (drop (call $stable_grow (i64.const 256)))
    ;; Nonzero committed source data; this initialization is never timed.
    (memory.fill (i64.const 65536) (i32.const 90) (i64.const 2097152))
    (call $stable_write (i64.const 0) (i64.const 65536) (i64.const 2097152)))

  (func $respond
    (i64.store (i64.const 0) (i64.const 0x535441424c453031))
    (i64.store (i64.const 8) (call $stable_size))
    (i64.store (i64.const 80) (global.get $sink))
    (call $reply_append (i64.const 0) (i64.const 88))
    (call $reply))

  (func (export "canister_update noop") (call $respond))

  ;; 0=nop, 1=stable read, 2=stable write, 3=stable grow,
  ;; 4=heap byte read, 5=heap byte write, 6=heap fill, 7=heap copy,
  ;; 8=stable size, 9=heap grow. Grow results are returned in sink.
  (func $work (param $op i32) (param $a i64) (param $n i64) (param $b i64)
    (if (i32.eqz (local.get $op)) (then (return)))
    (if (i32.eq (local.get $op) (i32.const 1)) (then
      (call $stable_read (local.get $b) (local.get $a) (local.get $n)) (return)))
    (if (i32.eq (local.get $op) (i32.const 2)) (then
      (call $stable_write (local.get $a) (local.get $b) (local.get $n)) (return)))
    (if (i32.eq (local.get $op) (i32.const 3)) (then
      (global.set $sink (call $stable_grow (local.get $a))) (return)))
    (if (i32.eq (local.get $op) (i32.const 4)) (then
      (global.set $sink (i64.xor (global.get $sink) (i64.load8_u (local.get $a)))) (return)))
    (if (i32.eq (local.get $op) (i32.const 5)) (then
      (i64.store8 (local.get $a) (local.get $b)) (return)))
    (if (i32.eq (local.get $op) (i32.const 6)) (then
      (memory.fill (local.get $a) (i32.wrap_i64 (local.get $b)) (local.get $n)) (return)))
    (if (i32.eq (local.get $op) (i32.const 7)) (then
      (memory.copy (local.get $b) (local.get $a) (local.get $n)) (return)))
    (if (i32.eq (local.get $op) (i32.const 8)) (then
      (global.set $sink (call $stable_size)) (return)))
    (if (i32.eq (local.get $op) (i32.const 9)) (then
      (global.set $sink (memory.grow (local.get $a))) (return)))
    (unreachable))

  (func $span (param $op i32) (param $a i64) (param $n i64) (param $b i64) (result i64)
    (local $before i64)
    (local.set $before (call $counter (i32.const 0)))
    (call $work (local.get $op) (local.get $a) (local.get $n) (local.get $b))
    (i64.sub (call $counter (i32.const 0)) (local.get $before)))

  (func (export "canister_update measure")
    (local $i i64) (local $p i64)
    (if (i64.ne (call $arg_size) (i64.const 256)) (then (unreachable)))
    ;; Arguments and replies share already-dirty region zero, outside all targets.
    (call $arg_copy (i64.const 2048) (i64.const 0) (i64.const 256))
    (global.set $sink (i64.const 0))
    (loop $each
      (local.set $p (i64.add (i64.const 2048) (i64.mul (local.get $i) (i64.const 32))))
      (i64.store (i64.add (i64.const 16) (i64.mul (local.get $i) (i64.const 8)))
        (call $span
          (i32.wrap_i64 (i64.load (local.get $p)))
          (i64.load offset=8 (local.get $p))
          (i64.load offset=16 (local.get $p))
          (i64.load offset=24 (local.get $p))))
      (local.set $i (i64.add (local.get $i) (i64.const 1)))
      (br_if $each (i64.lt_u (local.get $i) (i64.const 8))))
    (call $respond))
)
