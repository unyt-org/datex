//! The `prelude` module contains re-exports of commonly used types, traits, and
//! functions from the alloc crate and other modules.
pub use crate::collections::*;

pub use alloc::borrow::{Cow, ToOwned};
pub use alloc::boxed::Box;
pub use alloc::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};
pub use alloc::rc::Rc;
pub use alloc::string::{String, ToString};
#[cfg(target_has_atomic = "ptr")]
pub use alloc::sync::Arc;
// alloc::sync does not exist on esp32c3
pub use alloc::vec::Vec;
pub use alloc::{format, vec};
#[cfg(not(target_has_atomic = "ptr"))]
pub use portable_atomic_util::Arc;
