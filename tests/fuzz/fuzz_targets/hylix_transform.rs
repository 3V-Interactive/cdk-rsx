#![no_main]
libfuzzer_sys::fuzz_target!(|data: &[u8]| newstack_fuzz::targets::hylix_transform::run(data));
