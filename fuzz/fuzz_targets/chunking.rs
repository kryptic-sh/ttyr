#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| ttyr_fuzz::chunking(data));
