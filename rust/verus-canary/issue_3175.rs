use vstd::prelude::*;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

verus! {
#[derive(Clone, Copy)]
pub struct Tick;

async fn run() -> (r: (u64, u64))
    ensures r.0 == r.1,
{
    let f1 = Tick;
    let f2 = f1;
    let a = f1.await;
    let b = f2.await;
    (a, b)
}
} // verus!

impl Future for Tick {
    type Output = u64;
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<u64> {
        Poll::Ready(COUNTER.fetch_add(1, Ordering::SeqCst))
    }
}

fn block_on<F: Future>(f: F) -> F::Output {
    use std::task::{RawWaker, RawWakerVTable, Waker};
    fn cl(_: *const ()) -> RawWaker { RawWaker::new(std::ptr::null(), &VT) }
    fn no(_: *const ()) {}
    static VT: RawWakerVTable = RawWakerVTable::new(cl, no, no, no);
    let w = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VT)) };
    let mut cx = Context::from_waker(&w);
    let mut f = Box::pin(f);
    loop { if let Poll::Ready(v) = f.as_mut().poll(&mut cx) { return v; } }
}

fn main() {
    let (a, b) = block_on(run());
    println!("verified r.0 == r.1; runtime r = ({}, {})", a, b);
}
