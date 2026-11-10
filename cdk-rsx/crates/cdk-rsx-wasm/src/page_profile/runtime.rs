use anyhow::{Result, ensure};

pub const METRICS: u64 = 14;
pub const RECORD_WORDS: u64 = 1835;
pub const QUERY: &str = "canister_query __cdk_rsx_page_profile";

#[derive(Clone, Copy)]
pub struct Layout {
    pub base: u64,
    pub len: u64,
    pub entries: u64,
    pub records: u64,
    pub heap_table: u64,
    pub heap_regions: u64,
    pub table: u64,
    pub capacity: u64,
}

impl Layout {
    pub fn new(base: u64, len: u64, entries: u64, heap_regions: u64) -> Result<Self> {
        ensure!(
            base % 65536 == 0 && len == 2162688,
            "invalid diagnostic reservation"
        );
        ensure!(
            (1..=128).contains(&entries),
            "profiler supports 1..128 entry categories"
        );
        let records = base
            .checked_add(4096)
            .ok_or_else(|| anyhow::anyhow!("scratch overflow"))?;
        let heap_table = records
            .checked_add(entries * RECORD_WORDS * 8)
            .ok_or_else(|| anyhow::anyhow!("counter overflow"))?
            .next_multiple_of(16);
        let table = heap_table
            .checked_add(heap_regions * 8)
            .ok_or_else(|| anyhow::anyhow!("heap shadow overflow"))?;
        let slots = base
            .checked_add(len)
            .and_then(|end| end.checked_sub(table))
            .ok_or_else(|| anyhow::anyhow!("scratch cannot fit entry counters and heap shadow"))?
            / 16;
        ensure!(slots >= 1024, "scratch has insufficient shadow slots");
        let capacity = 1u64 << (63 - slots.leading_zeros());
        Ok(Self {
            base,
            len,
            entries,
            records,
            heap_table,
            heap_regions,
            table,
            capacity,
        })
    }

    pub fn emit(self, known_labels: u64) -> String {
        let Self {
            base,
            len,
            entries,
            records,
            heap_table,
            heap_regions,
            table,
            capacity,
        } = self;
        let end = base + len;
        let current = base + 2048;
        let stack = base + 128;
        let metric_bytes = METRICS * 8;
        let record_stride = RECORD_WORDS * 8;
        let global_offset = (1 + 2 * METRICS) * 8;
        // These helpers are compiled separately and appended after the original
        // program has been rewritten. Their memory operations are never hooked.
        format!(
            r#"
  (global $active (mut i32) (i32.const 0))
  (global $flags (mut i64) (i64.const 0))
  (global $epoch (mut i32) (i32.const 0))
  (global $completed (mut i64) (i64.const 0))
  (global $entry (mut i64) (i64.const 0))
  (global $depth (mut i32) (i32.const 0))
  (global $label (mut i32) (i32.const 0))
  (global $ancestors (mut i64) (i64.const 0))
  (global $cached_key (mut i64) (i64.const -1))
  (global $cached_r (mut i32) (i32.const 0))
  (global $cached_w (mut i32) (i32.const 0))
  (func $invalid (param $bit i64)
    (global.set $flags (i64.or (global.get $flags) (local.get $bit))))
  (func $inc (param $p i64) (param $n i64) (local $old i64) (local $new i64)
    (local.set $old (i64.load (local.get $p)))
    (local.set $new (i64.add (local.get $old) (local.get $n)))
    (if (i64.lt_u (local.get $new) (local.get $old))
      (then (call $invalid (i64.const 2)) (local.set $new (i64.const -1))))
    (i64.store (local.get $p) (local.get $new)))
  (func $begin (export "__pp_begin") (param $id i32)
    (if (global.get $active) (then (call $invalid (i64.const 32)) (return)))
    (global.set $active (i32.const 1))
    (global.set $depth (i32.const 0))
    (global.set $label (i32.const 0))
    (global.set $ancestors (i64.const 0))
    (global.set $cached_key (i64.const -1))
    (if (i32.eq (global.get $epoch) (i32.const -1))
      (then (call $invalid (i64.const 16)))
      (else (global.set $epoch (i32.add (global.get $epoch) (i32.const 1)))))
    (global.set $entry (i64.add (i64.const {records})
      (i64.mul (i64.extend_i32_u (local.get $id)) (i64.const {record_stride}))))
    (memory.fill (i64.const {current}) (i32.const 0) (i64.const {metric_bytes})))
  (func $finish (export "__pp_finish") (local $i i64) (local $n i64) (local $p i64)
    (if (i32.ne (global.get $active) (i32.const 1))
      (then (call $invalid (i64.const 32)) (return)))
    (if (global.get $depth) (then (call $invalid (i64.const 4))))
    (call $inc (global.get $entry) (i64.const 1))
    (if (i64.eq (global.get $completed) (i64.const -1))
      (then (call $invalid (i64.const 2)))
      (else (global.set $completed (i64.add (global.get $completed) (i64.const 1)))))
    (loop $next
      (local.set $n (i64.load (i64.add (i64.const {current}) (local.get $i))))
      (local.set $p (i64.add (global.get $entry) (i64.add (i64.const 8) (local.get $i))))
      (if (i64.gt_u (local.get $n) (i64.load (local.get $p)))
        (then (i64.store (local.get $p) (local.get $n))))
      (i64.store (i64.add (local.get $p) (i64.const {metric_bytes})) (local.get $n))
      (local.set $i (i64.add (local.get $i) (i64.const 8)))
      (br_if $next (i64.lt_u (local.get $i) (i64.const {metric_bytes}))))
    (global.set $active (i32.const 0)))
  (func $scope_enter (export "__pp_scope_enter") (param $id i32) (result i32)
    (local $old i32) (local $p i64)
    (local.set $old (global.get $depth))
    (if (i32.ne (global.get $active) (i32.const 1)) (then (return (local.get $old))))
    (if (i32.or (i32.ge_u (local.get $old) (i32.const 64))
                (i32.or (i32.or (i32.eqz (local.get $id)) (i32.ge_u (local.get $id) (i32.const 64)))
                  (i64.eqz (i64.and (i64.const {known_labels}) (i64.shl (i64.const 1) (i64.extend_i32_u (local.get $id)))))))
      (then (call $invalid (i64.const 4)) (return (local.get $old))))
    (local.set $p (i64.add (i64.const {stack}) (i64.mul (i64.extend_i32_u (local.get $old)) (i64.const 16))))
    (i64.store (local.get $p) (global.get $ancestors))
    (i32.store offset=8 (local.get $p) (global.get $label))
    (global.set $depth (i32.add (local.get $old) (i32.const 1)))
    (global.set $label (local.get $id))
    (global.set $ancestors (i64.or (global.get $ancestors) (i64.shl (i64.const 1) (i64.extend_i32_u (local.get $id)))))
    (local.get $old))
  (func $scope_exit (export "__pp_scope_exit") (param $token i32) (local $p i64)
    (if (i32.ne (global.get $active) (i32.const 1)) (then (return)))
    (if (i32.or (i32.ge_u (local.get $token) (i32.const 64))
                (i32.ne (global.get $depth) (i32.add (local.get $token) (i32.const 1))))
      (then (call $invalid (i64.const 4)) (return)))
    (local.set $p (i64.add (i64.const {stack}) (i64.mul (i64.extend_i32_u (local.get $token)) (i64.const 16))))
    (global.set $ancestors (i64.load (local.get $p)))
    (global.set $label (i32.load offset=8 (local.get $p)))
    (global.set $depth (local.get $token)))
  (func $event (param $metric i32) (param $n i32) (local $p i64) (local $bits i64) (local $id i64)
    (if (i32.eqz (local.get $n)) (then (return)))
    (local.set $p (i64.mul (i64.extend_i32_u (local.get $metric)) (i64.const 8)))
    (call $inc (i64.add (i64.const {current}) (local.get $p)) (i64.extend_i32_u (local.get $n)))
    (local.set $p (i64.add (global.get $entry) (i64.add (i64.const {global_offset}) (local.get $p))))
    (call $inc (local.get $p) (i64.extend_i32_u (local.get $n)))
    (call $inc (i64.add (local.get $p)
      (i64.mul (i64.add (i64.const 1) (i64.extend_i32_u (global.get $label))) (i64.const {metric_bytes})))
      (i64.extend_i32_u (local.get $n)))
    (local.set $bits (global.get $ancestors))
    (if (i64.eqz (local.get $bits)) (then (return)))
    (loop $ancestor
      (local.set $id (i64.ctz (local.get $bits)))
      (call $inc (i64.add (local.get $p)
        (i64.mul (i64.add (i64.const 65) (local.get $id)) (i64.const {metric_bytes})))
        (i64.extend_i32_u (local.get $n)))
      (local.set $bits (i64.and (local.get $bits) (i64.sub (local.get $bits) (i64.const 1))))
      (br_if $ancestor (i64.ne (local.get $bits) (i64.const 0)))))
  ;; Sparse stable logical/model entries return their common8B metadata.
  (func $lookup (param $key i64) (param $insert i32) (result i64)
    (local $slot i64) (local $p i64) (local $tries i64)
    (local.set $slot (i64.and (i64.mul (local.get $key) (i64.const -7046029254386353131)) (i64.const {capacity_mask})))
    (loop $probe
      (local.set $p (i64.add (i64.const {table}) (i64.mul (local.get $slot) (i64.const 16))))
      (if (i32.ne (i32.load offset=8 (local.get $p)) (global.get $epoch))
        (then
          (if (i32.eqz (local.get $insert)) (then (return (i64.const 0))))
          (i64.store (local.get $p) (local.get $key))
          (i32.store offset=8 (local.get $p) (global.get $epoch))
          (i32.store offset=12 (local.get $p) (i32.const 0))
          (return (i64.add (local.get $p) (i64.const 8)))))
      (if (i64.eq (i64.load (local.get $p)) (local.get $key))
        (then (return (i64.add (local.get $p) (i64.const 8)))))
      (local.set $tries (i64.add (local.get $tries) (i64.const 1)))
      (if (i64.ge_u (local.get $tries) (i64.const {capacity}))
        (then (call $invalid (i64.const 1)) (return (i64.const 0))))
      (local.set $slot (i64.and (i64.add (local.get $slot) (i64.const 1)) (i64.const {capacity_mask})))
      (br $probe))
    (unreachable))
  (func $stable_all_new (param $addr i64) (param $len i64) (result i32)
    (local $end i64) (local $last i64) (local $region i64) (local $stop i64) (local $p i64)
    (local $first i32) (local $n i32) (local $mask i32) (local $used i32)
    (if (i64.eqz (local.get $len)) (then (return (i32.const 1))))
    (local.set $end (i64.add (local.get $addr) (local.get $len)))
    (local.set $region (i64.shr_u (local.get $addr) (i64.const 16)))
    (local.set $last (i64.shr_u (i64.sub (local.get $end) (i64.const 1)) (i64.const 16)))
    (loop $next
      (local.set $first (i32.wrap_i64 (i64.and (i64.shr_u (local.get $addr) (i64.const 12)) (i64.const 15))))
      (local.set $stop (if (result i64) (i64.eq (local.get $region) (local.get $last))
        (then (i64.add (i64.and (i64.shr_u (i64.sub (local.get $end) (i64.const 1)) (i64.const 12)) (i64.const 15)) (i64.const 1)))
        (else (i64.const 16))))
      (local.set $n (i32.sub (i32.wrap_i64 (local.get $stop)) (local.get $first)))
      (local.set $mask (i32.shl (i32.sub (i32.shl (i32.const 1) (local.get $n)) (i32.const 1)) (local.get $first)))
      (local.set $p (call $lookup (i64.or (i64.shl (local.get $region) (i64.const 2)) (i64.const 1)) (i32.const 0)))
      (if (i64.ne (global.get $flags) (i64.const 0)) (then (return (i32.const 0))))
      (if (i64.ne (local.get $p) (i64.const 0))
        (then
          (local.set $used (i32.or (i32.load16_u offset=4 (local.get $p)) (i32.load16_u offset=6 (local.get $p))))
          (if (i32.and (local.get $used) (local.get $mask)) (then (return (i32.const 0))))))
      (if (i64.eq (local.get $region) (local.get $last)) (then (return (i32.const 1))))
      (local.set $region (i64.add (local.get $region) (i64.const 1)))
      (local.set $addr (i64.shl (local.get $region) (i64.const 16)))
      (br $next))
    (unreachable))
  (func $stable_read_model (param $addr i64) (param $len i64)
    (if (i32.or (i32.ne (global.get $active) (i32.const 1)) (i64.ne (global.get $flags) (i64.const 0))) (then (return)))
    (if (i32.eqz (call $stable_all_new (local.get $addr) (local.get $len)))
      (then (call $touch (i32.const 2) (local.get $addr) (local.get $len) (i32.const 0)))))
  (func $region (param $space i32) (param $region i64) (param $mask i32) (param $write i32)
    (local $key i64) (local $slot i64) (local $p i64) (local $tries i64)
    (local $r i32) (local $w i32) (local $used i32) (local $m i32)
    (local.set $key (i64.or (i64.shl (local.get $region) (i64.const 2)) (i64.extend_i32_u (local.get $space))))
    (if (i64.eq (local.get $key) (global.get $cached_key))
      (then
        (local.set $used (if (result i32) (local.get $write) (then (global.get $cached_w)) (else (global.get $cached_r))))
        (if (i32.eqz (i32.and (local.get $mask) (i32.xor (local.get $used) (i32.const -1)))) (then (return)))))
    (if (i32.eqz (local.get $space))
      (then
        (if (i64.ge_u (local.get $region) (i64.const {heap_regions})) (then (call $invalid (i64.const 8)) (return)))
        (local.set $p (i64.add (i64.const {heap_table}) (i64.mul (local.get $region) (i64.const 8))))
        (if (i32.ne (i32.load (local.get $p)) (global.get $epoch))
          (then (i32.store (local.get $p) (global.get $epoch)) (i32.store offset=4 (local.get $p) (i32.const 0)))))
      (else
        (local.set $p (call $lookup (local.get $key) (i32.const 1)))
        (if (i64.eqz (local.get $p)) (then (return)))))
    (local.set $r (i32.load16_u offset=4 (local.get $p)))
    (local.set $w (i32.load16_u offset=6 (local.get $p)))
    (local.set $used (i32.or (local.get $r) (local.get $w)))
    (if (i32.eq (local.get $space) (i32.const 2))
      (then
        (if (i32.eqz (local.get $used)) (then (call $event (i32.const 12) (i32.const 1))))
        (if (local.get $write)
          (then
            (if (i32.eqz (local.get $w)) (then (call $event (i32.const 13) (i32.const 1))))
            (local.set $w (i32.const 65535)))
          (else (local.set $r (i32.const 65535)))))
      (else
    (local.set $m (i32.mul (local.get $space) (i32.const 6)))
    (call $event (i32.add (local.get $m) (i32.const 1))
      (i32.popcnt (i32.and (local.get $mask) (i32.xor (local.get $used) (i32.const -1)))))
    (if (i32.eqz (local.get $used)) (then (call $event (i32.add (local.get $m) (i32.const 4)) (i32.const 1))))
    (if (local.get $write)
      (then
        (call $event (i32.add (local.get $m) (i32.const 2))
          (i32.popcnt (i32.and (local.get $mask) (i32.xor (local.get $w) (i32.const -1)))))
        (if (i32.eqz (local.get $w)) (then (call $event (i32.add (local.get $m) (i32.const 5)) (i32.const 1))))
        (local.set $w (i32.or (local.get $w) (local.get $mask))))
      (else
        (call $event (local.get $m)
          (i32.popcnt (i32.and (local.get $mask) (i32.xor (local.get $r) (i32.const -1)))))
        (if (i32.eqz (local.get $r)) (then (call $event (i32.add (local.get $m) (i32.const 3)) (i32.const 1))))
        (local.set $r (i32.or (local.get $r) (local.get $mask)))))
      ))
    (i32.store16 offset=4 (local.get $p) (local.get $r))
    (i32.store16 offset=6 (local.get $p) (local.get $w))
    (global.set $cached_key (local.get $key))
    (global.set $cached_r (local.get $r))
    (global.set $cached_w (local.get $w)))
  (func $touch (export "__pp_touch") (param $space i32) (param $addr i64) (param $len i64) (param $write i32)
    (local $end i64) (local $last i64) (local $region i64) (local $stop i64)
    (local $first i32) (local $n i32) (local $mask i32)
    (if (i32.or (i32.ne (global.get $active) (i32.const 1)) (i64.ne (global.get $flags) (i64.const 0))) (then (return)))
    (if (i64.eqz (local.get $len)) (then (return)))
    (local.set $end (i64.add (local.get $addr) (local.get $len)))
    (if (i64.lt_u (local.get $end) (local.get $addr)) (then (call $invalid (i64.const 8)) (return)))
    (if (i32.and (i32.eqz (local.get $space))
      (i32.and (i64.lt_u (local.get $addr) (i64.const {end})) (i64.gt_u (local.get $end) (i64.const {base}))))
      (then (call $invalid (i64.const 8)) (return)))
    (local.set $region (i64.shr_u (local.get $addr) (i64.const 16)))
    (local.set $last (i64.shr_u (i64.sub (local.get $end) (i64.const 1)) (i64.const 16)))
    (loop $next
      (local.set $first (i32.wrap_i64 (i64.and (i64.shr_u (local.get $addr) (i64.const 12)) (i64.const 15))))
      (local.set $stop (if (result i64) (i64.eq (local.get $region) (local.get $last))
        (then (i64.add (i64.and (i64.shr_u (i64.sub (local.get $end) (i64.const 1)) (i64.const 12)) (i64.const 15)) (i64.const 1)))
        (else (i64.const 16))))
      (local.set $n (i32.sub (i32.wrap_i64 (local.get $stop)) (local.get $first)))
      (local.set $mask (i32.shl (i32.sub (i32.shl (i32.const 1) (local.get $n)) (i32.const 1)) (local.get $first)))
      (call $region (local.get $space) (local.get $region) (local.get $mask) (local.get $write))
      (if (i64.ne (global.get $flags) (i64.const 0)) (then (return)))
      (if (i64.eq (local.get $region) (local.get $last)) (then (return)))
      (local.set $region (i64.add (local.get $region) (i64.const 1)))
      (local.set $addr (i64.shl (local.get $region) (i64.const 16)))
      (br $next)))
  (func (export "__pp_unsupported_upgrade") (call $invalid (i64.const 128)))
  (func $query (export "__pp_query")
    (i64.store (i64.const {base}) (i64.const 3553417416888504899))
    (i64.store (i64.const {base_8}) (i64.const 1))
    (i64.store (i64.const {base_16}) (global.get $flags))
    (i64.store (i64.const {base_24}) (global.get $completed))
    (i64.store (i64.const {base_32}) (i64.const {entries}))
    (i64.store (i64.const {base_40}) (i64.const 64))
    (i64.store (i64.const {base_48}) (i64.const {metrics}))
    (i64.store (i64.const {base_56}) (i64.const 3))
    (i64.store (i64.const {base_64}) (i64.const {capacity}))
    (i64.store (i64.const {base_72}) (i64.const {base}))
    (i64.store (i64.const {base_80}) (i64.const {len}))
    (i64.store (i64.const {base_88}) (i64.const {metrics}))
    (call $reply_append (i64.const {base}) (i64.const 96))
    (call $reply_append (i64.const {records}) (i64.const {record_bytes}))
    (call $reply))
"#,
            capacity_mask = capacity - 1,
            metrics = METRICS,
            known_labels = known_labels as i64,
            base_8 = base + 8,
            base_16 = base + 16,
            base_24 = base + 24,
            base_32 = base + 32,
            base_40 = base + 40,
            base_48 = base + 48,
            base_56 = base + 56,
            base_64 = base + 64,
            base_72 = base + 72,
            base_80 = base + 80,
            base_88 = base + 88,
            record_bytes = entries * RECORD_WORDS * 8,
        )
    }
}
