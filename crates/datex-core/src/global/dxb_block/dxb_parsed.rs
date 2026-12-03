use crate::{
    global::{
        dxb_block::{
        },
        protocol_structures::{
            block_header::{BlockHeader, BlockType},
            encrypted_header::EncryptedHeader,
            routing_header::{
                EncryptionType, Receivers, RoutingHeader, SignatureType,
            },
        },
    },
    prelude::*,
    utils::buffers::write_u16,
    values::core_values::endpoint::Endpoint,
};

use binrw::{
    BinRead, BinWrite,
    io::{Cursor, Read},
};
use core::fmt::Display;

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct ParsedDXBBlock {
    pub routing_header: RoutingHeader,
    pub block_header: BlockHeader,
    pub encrypted_header: EncryptedHeader,
    pub body: Vec<u8>,
}

impl ParsedDXBBlock {
    pub(crate) fn sender(&self) -> &Endpoint {
        &self.routing_header.sender
    }

    pub(crate) fn block_type(&self) -> BlockType {
        self.block_header.flags_and_timestamp.block_type()
    }
}


impl PartialEq for ParsedDXBBlock {
    fn eq(&self, other: &Self) -> bool {
        self.routing_header == other.routing_header
            && self.block_header == other.block_header
            && self.encrypted_header == other.encrypted_header
            && self.body == other.body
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