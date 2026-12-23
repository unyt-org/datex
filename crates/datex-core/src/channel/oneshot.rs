//! Oneshot channels for handing a single value from one task to another.
//!
//! With `std`, this uses [`futures::channel::oneshot`]. Without `std`, it uses
//! [`async_unsync::oneshot`], which also works on targets without atomic
//! support

#[cfg(feature = "std")]
pub use futures::channel::oneshot::{Canceled as RecvError, Receiver, Sender, channel};

#[cfg(not(feature = "std"))]
pub use async_unsync::oneshot::{Receiver, RecvError, Sender};

#[cfg(not(feature = "std"))]
pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    async_unsync::oneshot::channel::<T>().into_split()
}
