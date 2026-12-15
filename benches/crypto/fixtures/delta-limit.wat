(module
  (import "ic0" "msg_reply" (func $reply))
  ;; 192 MiB crosses the configured 200,000,000-byte scheduler limit while
  ;; remaining well below one instruction slice. Both runs start at zero.
  (memory (export "memory") 3072)
  (func $write
    (memory.fill (i32.const 0) (i32.const 1) (i32.const 201326592)))
  (func (export "canister_update fill")
    (call $write)
    (call $reply))
  (func (export "canister_update zero")
    (call $write)
    (memory.fill (i32.const 0) (i32.const 0) (i32.const 201326592))
    (call $reply))
  (func (export "canister_update after") (call $reply)))
