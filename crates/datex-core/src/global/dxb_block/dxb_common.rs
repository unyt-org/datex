use crate::{
    global::{
        dxb_block::{
            incoming_section::IncomingEndpointContextId,
        },
        protocol_structures::{
            block_header::BlockType, routing_header::Receivers,
        },
    },
    values::core_values::endpoint::Endpoint,
};
use crate::global::dxb_block::global_block_id::GlobalBlockId;
use crate::prelude::*;

pub trait DXBCommon {
    fn sender(&self) -> &Endpoint;
    fn receivers(&self) -> Receivers;

    fn block_type(&self) -> BlockType;
    fn get_block_id(&self) -> GlobalBlockId;
    fn get_endpoint_context_id(&self) -> IncomingEndpointContextId;

    fn is_bounce_back(&self) -> bool;
    fn set_bounce_back(&mut self, bounce_back: bool);
}
