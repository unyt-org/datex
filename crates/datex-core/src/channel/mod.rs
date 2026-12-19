//! This module defines [mpsc] for communication between different components of
//! the DATEX system. Channels are used for sending messages, events, or data
//! between different parts of the system.
pub mod mpsc;
pub mod oneshot;
