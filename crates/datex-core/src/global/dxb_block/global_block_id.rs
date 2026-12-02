use crate::global::dxb_block::{
    incoming_section::{IncomingBlockNumber, IncomingSectionIndex},
};
use crate::global::dxb_block::incoming_section::IncomingEndpointContextId;
use crate::global::protocol_structures::block_header::BlockHeader;
use crate::global::protocol_structures::routing_header::RoutingHeader;

/// An identifier that defines a globally unique block
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GlobalBlockId {
    pub endpoint_context_id: IncomingEndpointContextId,
    pub timestamp: u64,
    pub current_section_index: IncomingSectionIndex,
    pub current_block_number: IncomingBlockNumber,
}


impl GlobalBlockId {
    /// Creates a new [GlobalBlockId] from the given routing and block headers
    pub fn from_headers(
        routing_header: &RoutingHeader,
        block_header: &BlockHeader,
    ) -> Self {
        let endpoint_context_id = IncomingEndpointContextId::from_headers(routing_header, block_header);

        GlobalBlockId {
            endpoint_context_id,
            timestamp: block_header
                .flags_and_timestamp
                .creation_timestamp(),
            current_section_index: block_header.block_id.section_index,
            current_block_number: block_header.block_id.block_number,
        }
    }
}