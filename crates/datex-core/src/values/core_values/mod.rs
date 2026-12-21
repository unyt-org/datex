//! This module contains the implementation of all core value types in the DATEX
//! type system, such as [boolean::Boolean], [integer::Integer], and
//! [text::Text].
pub mod boolean;
pub mod callable;
pub mod channel;
pub mod decimal;
pub mod endpoint;
pub mod error;
pub mod instant;
pub mod integer;
pub mod list;
pub mod map;
pub mod native;
pub mod range;
pub mod stream_sink;
pub mod stream_source;
pub mod text;
