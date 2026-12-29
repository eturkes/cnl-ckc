#![no_main]
libfuzzer_sys::fuzz_target!(|b: &[u8]| ckc::fuzz::run("report", b));
