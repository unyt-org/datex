//! This module contains the traits for value updates, which are used to
//! represent changes to values.
pub mod errors;
pub mod update_data;
pub mod update_handler;
mod update_return;
pub mod update_source;
pub mod update_strategies;

pub use update_return::*;
