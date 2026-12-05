use crate::{
    global::{
        dxb_block::dxb_builder::SIGNATURE_SIZE,
        protocol_structures::{
            block_header::{BlockHeader, BlockId},
            encrypted_header::EncryptedHeader,
            routing_header::{
                EncryptionType, Receivers, RoutingHeader, RoutingHeaderFlags,
                SignatureType,
            },
            serializable::Serializable,
        },
    },
    prelude::*,
    utils::buffers::write_u16,
    values::core_values::endpoint::Endpoint,
};
use binrw::{BinRead, io::Cursor};

pub const SIZE_BYTE_POSITION: usize = 3; // magic number (2 bytes) + version (1 byte)
pub const SIZE_BYTES: usize = 2;

/// Updates the size field in the given byte slice to match the actual length of the slice.
/// Assumes the bytes represent a valid full DXB block, with the size field located at the [SIZE_BYTE_POSITION] offset.
pub fn update_dxb_block_size(bytes: &mut [u8]) {
    let size = bytes.len() as u32;
    write_u16(bytes, &mut SIZE_BYTE_POSITION.clone(), size as u16);
}

#[derive(Debug, Clone)]
pub struct UnaddressedRoutingHeader {
    distance: i8,
    ttl: u8,
    sender: Endpoint,
    flags: RoutingHeaderFlags,
}
impl UnaddressedRoutingHeader {
    pub fn new(
        distance: i8,
        ttl: u8,
        sender: Endpoint,
        flags: RoutingHeaderFlags,
    ) -> Self {
        Self {
            distance,
            ttl,
            sender,
            flags,
        }
    }
    pub fn distance(&self) -> i8 {
        self.distance
    }
    pub fn ttl(&self) -> u8 {
        self.ttl
    }
    pub fn sender(&self) -> &Endpoint {
        &self.sender
    }
    pub fn flags(&self) -> &RoutingHeaderFlags {
        &self.flags
    }
}

/// An immutable, assembled DXB block with an unaddressed routing header.
/// Can be built into a final DXB block with an addressed routing header using the [UnaddressedDXBBlock::build_addressed_block] method.
#[derive(Debug, Clone)]
pub struct UnaddressedDXBBlock {
    /// The unaddressed routing header of the block, which contains the sender and other routing information.
    routing_header: UnaddressedRoutingHeader,
    /// The remaining raw bytes of the block, containing the signature, block header, encrypted header and body
    raw_bytes: Vec<u8>,

    /// The [BlockHeader] of the block, only kept as meta information, this is already contained inside the raw bytes.
    block_header: BlockHeader,
}

impl UnaddressedDXBBlock {
    pub fn new(
        routing_header: UnaddressedRoutingHeader,
        block_header: BlockHeader,
        raw_bytes: Vec<u8>,
    ) -> Self {
        Self {
            routing_header,
            block_header,
            raw_bytes,
        }
    }

    pub fn block_id(&self) -> &BlockId {
        &self.block_header.block_id
    }
    pub fn block_header(&self) -> &BlockHeader {
        &self.block_header
    }

    pub fn routing_header(&self) -> &UnaddressedRoutingHeader {
        &self.routing_header
    }

    /// Updates the [RoutingHeaderFlags::is_bounce_back] flag in the routing header of the block.
    pub fn set_bounce_back(&mut self, bounce_back: bool) {
        self.routing_header.flags.set_is_bounce_back(bounce_back);
    }

    pub fn is_bounce_back(&self) -> bool {
        self.routing_header.flags.is_bounce_back()
    }

    /// Get the body of the block. This only returns the body if the block is not encrypted. If the block is encrypted, it returns None.
    pub fn get_body(&self) -> Option<&[u8]> {
        if self.routing_header.flags.encryption_type()
            == EncryptionType::Encrypted
        {
            return None;
        }
        Some(&self.raw_bytes[self.body_offset()?..])
    }

    /// Sets the body of the block. This only works if the block is not encrypted or signed. If the block is encrypted or signed, it returns an error.
    pub fn set_body(&mut self, body: &[u8]) -> Result<(), ()> {
        if self.routing_header.flags.encryption_type()
            == EncryptionType::Encrypted
        {
            return Err(());
        }
        if self.routing_header.flags.signature_type() != SignatureType::None {
            return Err(());
        }
        let start = self.body_offset().ok_or(())?;
        self.raw_bytes.truncate(start);
        self.raw_bytes.extend_from_slice(body);
        Ok(())
    }

    /// Byte offset where the body starts in raw_bytes, or None if it can't be parsed.
    /// This method shall only be used on unencrypted blocks.
    fn body_offset(&self) -> Option<usize> {
        let sig_len = if self.routing_header.flags.signature_type()
            == SignatureType::Signed
        {
            SIGNATURE_SIZE
        } else {
            0
        };
        let mut reader = Cursor::new(&self.raw_bytes);
        reader.set_position(sig_len as u64);
        BlockHeader::read(&mut reader).ok()?;
        EncryptedHeader::read(&mut reader).ok()?;
        Some(reader.position() as usize)
    }

    pub fn build_addressed_block(
        &self,
        receivers: impl Into<Receivers>,
        distance_change: u8,
        is_bounce_back: bool,
    ) -> Vec<u8> {
        let mut flags = self.routing_header.flags;
        if is_bounce_back {
            flags.set_is_bounce_back(true);
        }

        let routing_header = RoutingHeader::new(
            self.routing_header.ttl,
            flags,
            self.routing_header.distance - distance_change as i8,
            self.routing_header.sender.clone(),
            receivers.into(),
        );

        // write routing header and raw bytes to a single byte vector
        let mut bytes = routing_header.to_bytes();
        bytes.extend_from_slice(&self.raw_bytes);

        // update the size field in the final bytes
        update_dxb_block_size(&mut bytes);

        bytes
    }
}
