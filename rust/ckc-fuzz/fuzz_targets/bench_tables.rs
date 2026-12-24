#![no_main]
libfuzzer_sys::fuzz_target!(|b: &[u8]| ckc::fuzz::run("bench_tables", b));
