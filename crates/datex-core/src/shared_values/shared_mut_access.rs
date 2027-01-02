use crate::shared_values::borrowed_shared_container::BorrowedSharedContainer;
use core::cell::RefMut;
use core::ops::{Deref, DerefMut};

/// Wrapper around a RefMut used for accessing mutable references to values of
/// [SharedContainer]s
pub struct SharedMutAccess<'a, T> {
    ref_mut: Option<RefMut<'a, T>>,
    container: BorrowedSharedContainer<'a>,
}

impl<'a, T> SharedMutAccess<'a, T> {
    pub fn new(ref_mut: RefMut<'a, T>, container: impl Into<BorrowedSharedContainer<'a>>) -> Self {
        Self {
            ref_mut: Some(ref_mut),
            container: container.into(),
        }
    }
}

impl<T> Drop for SharedMutAccess<'_, T> {
    fn drop(&mut self) {
        // drop the ref_mut directly and notify the container that the borrow
        // has been dropped
        self.ref_mut.take();
        self.container.notify_borrow_dropped();
    }
}

impl<T> Deref for SharedMutAccess<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.ref_mut.as_ref().unwrap()
    }
}

impl<T> DerefMut for SharedMutAccess<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.ref_mut.as_mut().unwrap()
    }
}
