#![no_main]
libfuzzer_sys::fuzz_target!(|data: &[u8]| newstack_fuzz::targets::minima_collections::run(data));
