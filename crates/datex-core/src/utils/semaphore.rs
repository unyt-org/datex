//! A minimal single-threaded async semaphore

use crate::prelude::*;
use core::cell::{Cell, RefCell};
use core::future::poll_fn;
use core::task::{Poll, Waker};

/// Limits how many holders of a [SemaphorePermit] can exist at the same time.
/// Waiters are woken when a permit is released and re-check availability.
#[derive(Debug)]
pub struct Semaphore {
    available: Cell<usize>,
    waiters: RefCell<Vec<Waker>>,
}

/// Returns its permit to the [Semaphore] when dropped
#[derive(Debug)]
pub struct SemaphorePermit {
    semaphore: Rc<Semaphore>,
}

impl Semaphore {
    pub fn new(permits: usize) -> Self {
        Semaphore {
            available: Cell::new(permits),
            waiters: RefCell::new(Vec::new()),
        }
    }

    /// Number of permits that can currently be acquired without waiting
    pub fn available_permits(&self) -> usize {
        self.available.get()
    }

    /// Waits until a permit is available and takes it
    pub async fn acquire(self: &Rc<Self>) -> SemaphorePermit {
        poll_fn(|cx| {
            let available = self.available.get();
            if available > 0 {
                self.available.set(available - 1);
                Poll::Ready(SemaphorePermit {
                    semaphore: self.clone(),
                })
            } else {
                let mut waiters = self.waiters.borrow_mut();
                if !waiters.iter().any(|w| w.will_wake(cx.waker())) {
                    waiters.push(cx.waker().clone());
                }
                Poll::Pending
            }
        })
        .await
    }

    fn release(&self) {
        self.available.set(self.available.get() + 1);
        for waker in self.waiters.borrow_mut().drain(..) {
            waker.wake();
        }
    }
}

impl Drop for SemaphorePermit {
    fn drop(&mut self) {
        self.semaphore.release();
    }
}
