use crate::global::dxb_block::{
    incoming_section::{IncomingBlockNumber, IncomingSectionIndex},
};
use crate::global::dxb_block::incoming_section::IncomingEndpointContextId;

/// An identifier that defines a globally unique block
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GlobalBlockId {
    pub endpoint_context_id: IncomingEndpointContextId,
    pub timestamp: u64,
    pub current_section_index: IncomingSectionIndex,
    pub current_block_number: IncomingBlockNumber,
}
