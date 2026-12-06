//! This module contains the implementation of the communication interfaces for
//! DATEX, such as [http], [serial], [tcp], [webrtc], and [websocket].
pub mod http;
pub mod http_common;
pub mod serial;
pub mod tcp;
pub mod webrtc;
pub mod websocket;
