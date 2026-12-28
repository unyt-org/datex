use crate::shared_values::{OwnedSharedContainer, ReferencedSharedContainer, SharedContainer};

pub enum BorrowedSharedContainer<'a> {
    Shared(&'a SharedContainer),
    Owned(&'a OwnedSharedContainer),
    Referenced(&'a ReferencedSharedContainer),
}

impl<'a> From<&'a SharedContainer> for BorrowedSharedContainer<'a> {
    fn from(container: &'a SharedContainer) -> Self {
        BorrowedSharedContainer::Shared(container)
    }
}

impl<'a> From<&'a OwnedSharedContainer> for BorrowedSharedContainer<'a> {
    fn from(container: &'a OwnedSharedContainer) -> Self {
        BorrowedSharedContainer::Owned(container)
    }
}

impl<'a> From<&'a ReferencedSharedContainer> for BorrowedSharedContainer<'a> {
    fn from(container: &'a ReferencedSharedContainer) -> Self {
        BorrowedSharedContainer::Referenced(container)
    }
}

impl BorrowedSharedContainer<'_> {
    pub fn notify_borrow_dropped(&self) {
        // TODO: this could be used in the future to trigger queued updates only
        // after a borrow was dropped
    }
}
