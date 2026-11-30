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

#[cfg(test)]
mod tests {
    use super::*;
    use core::str::FromStr;

    use crate::{
        global::{
            dxb_block::ParsedDXBBlock,
            protocol_structures::{
                encrypted_header::{self, EncryptedHeader},
                routing_header::{RoutingHeader, SignatureType},
            },
        },
        prelude::*,
        values::core_values::endpoint::Endpoint,
    };

    #[test]
    pub fn parsed_dxb_from_to_bytes_roundtrip() {
        let mut original_dxb = ParsedDXBBlock::default();
        original_dxb.signature = Some(Vec::from([0u8; 64]));
        let bytes = original_dxb.to_bytes();
        let bytes_copy = ParsedDXBBlock::from_bytes(&bytes).unwrap().to_bytes();

        assert_eq!(bytes, bytes_copy)
    }

    #[test]
    pub fn recalculate_parsed_dxb() {
        let mut routing_header = RoutingHeader::default()
            .with_sender(Endpoint::from_str("@test").unwrap())
            .to_owned();
        routing_header
            .flags
            .set_signature_type(SignatureType::None);
        routing_header.set_size(420);
        let mut block = ParsedDXBBlock {
            body: vec![0x01, 0x02, 0x03],
            encrypted_header: EncryptedHeader {
                flags: encrypted_header::EncryptedFlags::default()
                    .with_user_agent(encrypted_header::UserAgent::Unused11),
                ..Default::default()
            },
            routing_header,
            ..ParsedDXBBlock::default()
        };

        {
            // invalid block size
            let block_bytes = block.to_bytes();
            let block2 = match ParsedDXBBlock::from_bytes(&block_bytes).unwrap()
            {
                PartialBlock::ParsedDXB(block) => block,
                PartialBlock::RawDXB(_) => unreachable!("This shouldn't happen."),
            };

            assert_ne!(block, block2);
        }

        {
            // valid block size
            block.recalculate_struct();
            let block_bytes = block.to_bytes();
            let block3 = match ParsedDXBBlock::from_bytes(&block_bytes).unwrap()
            {
                PartialBlock::ParsedDXB(block) => block,
                PartialBlock::RawDXB(_) => unreachable!("This shouldn't happen."),
            };

            assert_eq!(block, block3);
        }
    }
}
