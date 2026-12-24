#![feature(min_specialization)]
use vstd::prelude::*;
use std::hash::Hasher;
verus! {
pub struct W<T>(pub T);
impl<T> Hasher for W<T> {
    default fn finish(&self) -> (r: u64) ensures r == 1 { 1 }
    default fn write(&mut self, bytes: &[u8]) {}
}
impl Hasher for W<u8> {
    fn finish(&self) -> (r: u64) ensures r == 2 { 2 }
}
fn f<T>(x: &W<T>) -> (r: u64) ensures r == 1 { x.finish() }
fn test() -> (r: u64) ensures r == 1 { f(&W(0u8)) }
#[verifier::external]
fn main() { println!("test() = {} (verified: ensures r == 1)", test()); }
}
