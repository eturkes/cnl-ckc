use super::common::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};
use std::thread::Scope;

// The workers of this process: `CKC_JOBS` (a positive integer), else the host's available
// parallelism. Every map shares them, a map that another map's item starts included, so no
// nesting runs more than that many items, + child processes, at once.
struct Workers {
    limit: usize,
    busy: AtomicUsize,
}
static SHARED: LazyLock<Workers> = LazyLock::new(|| {
    Workers::new(
        std::env::var("CKC_JOBS")
            .ok()
            .and_then(|v| v.parse().ok())
            .filter(|&n: &usize| n > 0)
            .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get())),
    )
});
struct Seat<'a>(&'a Workers);
impl Drop for Seat<'_> {
    fn drop(&mut self) {
        self.0.busy.fetch_sub(1, Ordering::SeqCst);
    }
}
impl Workers {
    // The thread that calls the first map holds a seat of its own.
    const fn new(limit: usize) -> Self {
        Self {
            limit,
            busy: AtomicUsize::new(1),
        }
    }
    fn seat(&self) -> Option<Seat<'_>> {
        self.busy
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| {
                (n < self.limit).then_some(n + 1)
            })
            .ok()
            .map(|_| Seat(self))
    }
    fn map<T: Sync, R: Send>(
        &self,
        items: &[T],
        f: impl Fn(&T) -> Result<R> + Sync,
    ) -> Result<Vec<R>> {
        let run = Run {
            workers: self,
            items,
            f,
            next: AtomicUsize::new(0),
            failed: AtomicUsize::new(usize::MAX),
            slots: Mutex::new(items.iter().map(|_| None).collect()),
        };
        std::thread::scope(|scope| run.work(scope));
        let slots = run.slots.into_inner().unwrap_or_else(|e| e.into_inner());
        let mut out = Vec::with_capacity(items.len());
        for slot in slots {
            match slot {
                Some(Ok(r)) => out.push(r),
                Some(Err(e)) => return Err(e),
                None => {
                    return Err(fail(
                        "parallel",
                        "an item before the first failure did not run",
                    ));
                }
            }
        }
        Ok(out)
    }
}
struct Run<'a, T, R, F> {
    workers: &'a Workers,
    items: &'a [T],
    f: F,
    next: AtomicUsize,
    failed: AtomicUsize,
    slots: Mutex<Vec<Option<Result<R>>>>,
}
impl<T: Sync, R: Send, F: Fn(&T) -> Result<R> + Sync> Run<'_, T, R, F> {
    // The calling thread works too, on the seat it holds. Each item taken asks for one more
    // worker: a seat that another map gives back joins this one at its next item.
    fn work<'scope, 'env>(&'env self, scope: &'scope Scope<'scope, 'env>) {
        loop {
            let i = self.next.fetch_add(1, Ordering::SeqCst);
            if i >= self.items.len() || i > self.failed.load(Ordering::SeqCst) {
                return;
            }
            if i + 1 < self.items.len()
                && let Some(seat) = self.workers.seat()
            {
                scope.spawn(move || {
                    let _seat = seat;
                    self.work(scope);
                });
            }
            let result = (self.f)(&self.items[i]);
            if result.is_err() {
                self.failed.fetch_min(i, Ordering::SeqCst);
            }
            self.slots.lock().unwrap_or_else(|e| e.into_inner())[i] = Some(result);
        }
    }
}

// `f` over `items` on the shared workers: the results in item order, or the failure of
// the first failing item in item order — the one a sequential loop reports. Items
// are taken in order, and none past a failure already seen, so every item before
// the first failure has run.
pub(crate) fn map<T: Sync, R: Send>(
    items: &[T],
    f: impl Fn(&T) -> Result<R> + Sync,
) -> Result<Vec<R>> {
    SHARED.map(items, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every failing item and every item after it may have run; the reported failure
    // is the first in item order whatever the completion order.
    #[test]
    fn first_failure_in_item_order() {
        let items: Vec<u64> = (0..64).collect();
        let ok = map(&items, |&i| Ok(i * 2)).unwrap();
        assert_eq!(ok, items.iter().map(|i| i * 2).collect::<Vec<_>>());
        let late = |&i: &u64| {
            // Later failures finish first: item 40 sleeps longest.
            std::thread::sleep(std::time::Duration::from_millis(if i == 40 {
                50
            } else {
                1
            }));
            if i == 40 || i == 50 || i == 63 {
                Err(violation("probe", format!("item {i}")))
            } else {
                Ok(i)
            }
        };
        let err = map(&items, late).unwrap_err();
        assert_eq!(err.out, b"ckc: probe: item 40\n");
        let empty: Vec<u64> = Vec::new();
        assert!(map(&empty, |&i| Ok(i)).unwrap().is_empty());
    }

    // A map of maps keeps to the limit + reaches it, whatever the shape; the seats come back.
    #[test]
    fn nested_maps_share_the_workers() {
        for (limit, outer, inner) in [(1, 4, 4), (3, 8, 8), (4, 2, 30), (4, 30, 2), (64, 5, 5)] {
            let workers = Workers::new(limit);
            let (now, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
            // An item stays until the limit's number of them has met (a slow host starts a thread
            // late), then a moment longer, so that one more than the limit would show.
            let want = limit.min(outer * inner);
            let patience = std::time::Instant::now() + std::time::Duration::from_secs(60);
            let child = |&i: &usize| {
                most.fetch_max(now.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                    if most.load(Ordering::SeqCst) >= want || std::time::Instant::now() > patience {
                        break;
                    }
                }
                now.fetch_sub(1, Ordering::SeqCst);
                Ok(i)
            };
            let (rows, cells): (Vec<_>, Vec<_>) = ((0..outer).collect(), (0..inner).collect());
            let got = workers.map(&rows, |_: &usize| workers.map(&cells, child));
            assert_eq!(got.unwrap(), vec![cells.clone(); outer]);
            assert_eq!(most.into_inner(), want, "{limit} {outer} {inner}");
            assert_eq!(workers.busy.into_inner(), 1);
        }
    }
}
