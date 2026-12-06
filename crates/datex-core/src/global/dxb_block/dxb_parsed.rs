use crate::global::protocol_structures::block_header::{BlockHeader, BlockId, BlockType};
use crate::global::protocol_structures::encrypted_header::EncryptedHeader;
use crate::global::protocol_structures::routing_header::RoutingHeader;
use crate::prelude::*;
use crate::values::core_values::endpoint::Endpoint;

use core::fmt::Display;

#[derive(PartialEq, serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct ParsedDXBBlock {
    routing_header: RoutingHeader,
    block_header: BlockHeader,
    encrypted_header: EncryptedHeader,
    body: Vec<u8>,
}

impl ParsedDXBBlock {
    pub fn new(
        routing_header: RoutingHeader,
        block_header: BlockHeader,
        encrypted_header: EncryptedHeader,
        body: Vec<u8>,
    ) -> Self {
        ParsedDXBBlock {
            routing_header,
            block_header,
            encrypted_header,
            body,
        }
    }
    pub fn block_id(&self) -> &BlockId {
        &self.block_header.block_id
    }
    pub fn routing_header(&self) -> &RoutingHeader {
        &self.routing_header
    }
    pub fn block_header(&self) -> &BlockHeader {
        &self.block_header
    }
    pub fn encrypted_header(&self) -> &EncryptedHeader {
        &self.encrypted_header
    }
    pub fn body(&self) -> &[u8] {
        &self.body
    }
    pub fn with_body(mut self, body: Vec<u8>) -> Self {
        self.body = body;
        self
    }

    pub fn sender(&self) -> &Endpoint {
        &self.routing_header.sender
    }

    pub fn block_type(&self) -> BlockType {
        self.block_header.flags_and_timestamp.block_type()
    }
    pub fn into_body(self) -> Vec<u8> {
        self.body
    }
}

impl Display for ParsedDXBBlock {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        let block_type = self.block_header.flags_and_timestamp.block_type();
        let sender = &self.routing_header.sender;
        let receivers = self.routing_header.receivers();
        core::write!(f, "[{block_type}] {sender} -> {receivers}")?;

        Ok(())
    }
}
