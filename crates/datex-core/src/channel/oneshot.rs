//! Oneshot channels for handing a single value from one task to another.
//!
//! With `std`, this uses [`futures::channel::oneshot`]. Without `std`, it uses
//! [`async_unsync::oneshot`], which also works on targets without atomic
//! support

#[cfg(feature = "std")]
pub use futures::channel::oneshot::{Canceled as RecvError, Receiver, Sender, channel};

#[cfg(not(feature = "std"))]
pub use no_std::{Receiver, RecvError, Sender, channel};

#[cfg(not(feature = "std"))]
mod no_std {
    use async_unsync::oneshot;
    pub use async_unsync::oneshot::RecvError;
    use core::future::Future;
    use core::pin::Pin;
    use core::task::{Context, Poll};

    /// Creates a new oneshot channel, returning the sender and receiver.
    pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
        let (sender, receiver) = oneshot::channel::<Option<T>>().into_split();
        (Sender(Some(sender)), Receiver(receiver))
    }

    #[derive(Debug)]
    pub struct Sender<T>(Option<oneshot::Sender<Option<T>>>);

    impl<T> Sender<T> {
        /// Sends a value to the receiver. Returns the value as an Err if the
        /// receiver was dropped.
        pub fn send(mut self, value: T) -> Result<(), T> {
            match self.0.take() {
                Some(sender) => sender.send(Some(value)).map_err(|err| err.0.unwrap()),
                None => Err(value),
            }
        }
    }

    impl<T> Drop for Sender<T> {
        fn drop(&mut self) {
            if let Some(sender) = self.0.take() {
                // ignore error if the receiver was already dropped
                let _ = sender.send(None);
            }
        }
    }

    #[derive(Debug)]
    pub struct Receiver<T>(oneshot::Receiver<Option<T>>);

    impl<T> Future for Receiver<T> {
        type Output = Result<T, RecvError>;

        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            Pin::new(&mut self.0)
                .poll(cx)
                .map(|result| result.and_then(|value| value.ok_or(RecvError)))
        }
    }
}
