//! Walk: works through a growing pile of things to look at, such as folders that lead to more, on a few threads.

// ── Imports ───────────────────────────────
use std::sync::{Condvar, Mutex, PoisonError};
use std::thread;

// ── Constants ─────────────────────────────
/// The most threads that read: more only wait on the same disk.
const THREADS: usize = 16;

// ── Types ─────────────────────────────────
struct Pile<T> {
    waiting: Vec<T>,
    /// How many threads are looking at one, which may add more.
    busy: usize,
}

// ── Private helpers ───────────────────────
fn work<T, A: Default>(pile: &Mutex<Pile<T>>, more: &Condvar, visit: impl Fn(T, &mut Vec<T>, &mut A)) -> A {
    let mut answer = A::default();
    let lock = || pile.lock().unwrap_or_else(PoisonError::into_inner);
    let mut now = lock();
    loop {
        let Some(next) = now.waiting.pop() else {
            if now.busy == 0 {
                more.notify_all();
                return answer;
            }
            now = more.wait(now).unwrap_or_else(PoisonError::into_inner);
            continue;
        };
        now.busy += 1;
        drop(now);
        let mut found = Vec::new();
        visit(next, &mut found, &mut answer);
        now = lock();
        now.busy -= 1;
        now.waiting.append(&mut found);
        more.notify_all();
    }
}

// ── Public API ────────────────────────────
/// Visits each of `start` and all that a visit adds, in no order. Gives what each thread gathered.
pub fn walk<T: Send, A: Default + Send>(start: Vec<T>, visit: impl Fn(T, &mut Vec<T>, &mut A) + Sync) -> Vec<A> {
    let (pile, more) = (Mutex::new(Pile { waiting: start, busy: 0 }), Condvar::new());
    let threads = thread::available_parallelism().map_or(1, |n| n.get().min(THREADS));
    thread::scope(|scope| {
        let threads: Vec<_> = (0..threads).map(|_| scope.spawn(|| work(&pile, &more, &visit))).collect();
        threads.into_iter().filter_map(|thread| thread.join().ok()).collect()
    })
}
