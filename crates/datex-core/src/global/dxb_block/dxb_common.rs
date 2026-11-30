use crate::{
    global::{
        dxb_block::{
            GlobalBlockId,
            error::{DXBBlockParseError, DxbHeaderParsingError},
            incoming_section::IncomingEndpointContextId,
        },
        protocol_structures::{
            block_header::BlockType, routing_header::Receivers,
        },
    },
    values::core_values::endpoint::Endpoint,
};

use crate::prelude::*;

pub trait DXBCommon {
    fn has_dxb_magic_number(dxb: &[u8]) -> bool {
        dxb.len() >= 2 && dxb[0] == 0x01 && dxb[1] == 0x64
    }

    /// Returns true if the block has a fixed number of receivers
    /// without wildcard instances, and no @@any receiver.
    fn has_exact_receiver_count(&self) -> bool {
        !self
            .receiver_endpoints()
            .iter()
            .any(|e| e.instance_is_broadcast() || e.is_any())
    }

    fn recalculate_struct(&mut self) -> &mut Self;

    fn adjust_block_length(bytes: Vec<u8>) -> Vec<u8>;

    fn sender(&self) -> &Endpoint;
    fn receivers(&self) -> Receivers;

    fn block_type(&self) -> BlockType;
    fn get_block_id(&self) -> GlobalBlockId;
    fn get_endpoint_context_id(&self) -> IncomingEndpointContextId;

    fn is_bounce_back(&self) -> bool;
    fn set_bounce_back(&mut self, bounce_back: bool);
}
