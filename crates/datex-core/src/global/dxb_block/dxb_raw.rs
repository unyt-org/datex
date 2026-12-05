use crate::{
    global::{
        dxb_block::{
            dxb_parsed::ParsedDXBBlock,
            error::{DXBBlockParseError, DXBHeaderParsingError},
            global_block_id::GlobalBlockId,
            incoming_section::IncomingEndpointContextId,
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
    values::core_values::endpoint::Endpoint,
};

use binrw::{
    BinRead,
    io::{Cursor, Read},
};
use core::fmt::Display;
use datex_facades::crypto::Crypto;

use crate::{
    crypto::CryptoImpl,
    global::{
        dxb_block::{
            dxb_builder::SIGNATURE_SIZE,
            keys::{OwnPrivateEncryptionKey, PeerPublicSignatureKey},
            unaddressed_dxb_block::{
                SIZE_BYTE_POSITION, SIZE_BYTES, UnaddressedDXBBlock,
                UnaddressedRoutingHeader, update_dxb_block_size,
            },
        },
        protocol_structures::{
            routing_header::EndpointReceivers, serializable::Serializable,
        },
    },
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawDXBBlock {
    pub routing_header: RoutingHeader,
    pub block_header: BlockHeader,

    pub signature: Option<Vec<u8>>,

    /// The raw bytes of the block, containing the optionally encrypted parts: [EncryptedHeader] and the body of the block.
    pub raw_bytes: Vec<u8>,
}

fn has_dxb_magic_number(dxb: &[u8]) -> bool {
    dxb.len() >= 2 && dxb[0] == 0x01 && dxb[1] == 0x64
}

impl RawDXBBlock {
    pub fn to_unaddressed_block(self) -> UnaddressedDXBBlock {
        // create a new UnaddressedRoutingHeader from the routing header, without the receivers list
        let routing_header = UnaddressedRoutingHeader::new(
            self.routing_header.distance,
            self.routing_header.ttl,
            self.routing_header.sender,
            self.routing_header.flags,
        );

        // restore the full bytes of the block (signature + block header + raw bytes)
        let mut remaining_bytes = if let Some(mut signature) = self.signature {
            signature.extend(self.block_header.to_bytes());
            signature
        } else {
            self.block_header.to_bytes()
        };
        remaining_bytes.extend(self.raw_bytes);

        UnaddressedDXBBlock::new(
            routing_header,
            self.block_header,
            remaining_bytes,
        )
    }

    pub fn to_unaddressed_block_and_receivers(
        self,
    ) -> (UnaddressedDXBBlock, Receivers) {
        let receivers = self.routing_header.receivers();
        (self.to_unaddressed_block(), receivers)
    }

    pub(crate) fn extract_dxb_block_length(
        dxb: &[u8],
    ) -> Result<u16, DXBHeaderParsingError> {
        if dxb.len() < SIZE_BYTE_POSITION + SIZE_BYTES {
            return Err(DXBHeaderParsingError::InsufficientLength);
        }

        // make sure magic number is correct
        if !has_dxb_magic_number(dxb) {
            return Err(DXBHeaderParsingError::InvalidMagicNumber);
        }

        // block size is u16 at SIZE_BYTE_POSITION
        let block_size_bytes =
            &dxb[SIZE_BYTE_POSITION..SIZE_BYTE_POSITION + SIZE_BYTES];
        Ok(u16::from_le_bytes(block_size_bytes.try_into().unwrap()))
    }

    /// Returns a [ParsedDXBBlock] from the given [RawDXBBlock] without performing any decryption or validation.
    /// Assumes the block is not signed or encrypted, and will panic if it is. This is only for testing purposes.
    /// TODO: should not be publicly accessible, but needed for integration tests
    pub async fn to_parsed_block_unchecked(self) -> ParsedDXBBlock {
        self.decrypt_and_validate_inner(
            &Endpoint::LOCAL,
            None,
            OwnPrivateEncryptionKey::default(),
        )
        .await
        .unwrap()
    }

    pub async fn decrypt_and_validate(
        self,
        receiver_endpoint: &Endpoint,
        peer_pub_sig_key: PeerPublicSignatureKey,
        own_pri_enc_key: OwnPrivateEncryptionKey,
    ) -> Result<ParsedDXBBlock, DXBBlockParseError> {
        self.decrypt_and_validate_inner(
            receiver_endpoint,
            Some(peer_pub_sig_key),
            own_pri_enc_key,
        )
        .await
    }

    /// Decrypts and validates the block, returning a [ParsedDXBBlock] if successful.
    /// This method is used internally and might let signed blocks pass if the peer public signature key is not provided.
    /// Use [Self::decrypt_and_validate] for proper validation.
    async fn decrypt_and_validate_inner(
        self,
        receiver_endpoint: &Endpoint,
        peer_pub_sig_key: Option<PeerPublicSignatureKey>,
        own_pri_enc_key: OwnPrivateEncryptionKey,
    ) -> Result<ParsedDXBBlock, DXBBlockParseError> {
        let wrapped_cry_key = match self.routing_header.flags.encryption_type()
        {
            EncryptionType::Encrypted => {
                match self.routing_header.receivers() {
                    Receivers::EndpointReceivers(
                        EndpointReceivers::EndpointsWithKeys(
                            endpoints_with_keys,
                        ),
                    ) => {
                        let key = endpoints_with_keys
                            .into_iter()
                            .find(|e| &e.endpoint == receiver_endpoint) // TODO: match instances
                            .map(|e| e.key);
                        if key.is_none() {
                            return Err(DXBBlockParseError::IllegalState);
                        }
                        key
                    }
                    _ => return Err(DXBBlockParseError::IllegalState),
                }
            }
            EncryptionType::None => None,
        };

        // verify signature over the signed part: block header + (encrypted) part
        let valid = match (&self.signature, &peer_pub_sig_key) {
            // unchecked: signature present but verification skipped
            (_, None) => true,
            (Some(sig), Some(key)) => {
                let mut signed_part = self.block_header.to_bytes();
                signed_part.extend_from_slice(&self.raw_bytes);
                let hashed = CryptoImpl::hash_sha256(&signed_part)
                    .await
                    .map_err(|_| DXBBlockParseError::IllegalState)?;
                CryptoImpl::ver_ed25519(key.as_slice(), sig, hashed.as_slice())
                    .await
                    .map_err(|_| DXBBlockParseError::IllegalState)?
            }
            (None, Some(_)) => match self.routing_header.flags.signature_type()
            {
                SignatureType::Signed => {
                    return Err(DXBBlockParseError::IllegalState);
                }
                SignatureType::None => true,
            },
        };

        if !valid {
            return Err(DXBBlockParseError::IllegalState);
        };

        // raw_bytes is the (encrypted) part: encrypted header + body
        let decrypted_part = match self.routing_header.flags.encryption_type() {
            EncryptionType::Encrypted => {
                let wrapped_key =
                    wrapped_cry_key.ok_or(DXBBlockParseError::IllegalState)?;

                let shared_sec = CryptoImpl::derive_x25519(
                    &own_pri_enc_key,
                    &wrapped_key.eph_pub_key,
                )
                .await
                .map_err(|_| DXBBlockParseError::IllegalState)?;
                let kek = CryptoImpl::hkdf_sha256(&shared_sec, &[0u8; 16])
                    .await
                    .map_err(|_| DXBBlockParseError::IllegalState)?;
                let data_key = CryptoImpl::key_unwrap_rfc3394(
                    &kek,
                    &wrapped_key.wrapped_key,
                )
                .await
                .map_err(|_| DXBBlockParseError::IllegalState)?;

                // We must have an IV in the block header if the block is encrypted, otherwise it's an illegal state
                let iv = self
                    .block_header
                    .iv
                    .unwrap()
                    .map_err(|_| DXBBlockParseError::IllegalState)?;

                CryptoImpl::aes_ctr_decrypt(&data_key, &iv, &self.raw_bytes)
                    .await
                    .map_err(|_| DXBBlockParseError::IllegalState)?
            }
            EncryptionType::None => self.raw_bytes,
        };

        let mut decrypted_part_reader = Cursor::new(&decrypted_part);
        let encrypted_header =
            EncryptedHeader::read(&mut decrypted_part_reader)?;
        let mut body = Vec::new();
        decrypted_part_reader
            .read_to_end(&mut body)
            .map_err(|e| e.to_string())?;

        let block = ParsedDXBBlock::new(
            self.routing_header,
            self.block_header,
            encrypted_header,
            body,
        );

        Ok(block)
    }

    /// Parses the routing header, optional signature and block header from the
    /// start of the provided buffer and returns them together with the offset where the
    /// raw bytes (encrypted header + body) start.
    fn parse_headers(
        bytes: &[u8],
    ) -> Result<
        (RoutingHeader, Option<Vec<u8>>, BlockHeader, usize),
        DXBBlockParseError,
    > {
        let mut reader = Cursor::new(bytes);
        let routing_header = RoutingHeader::read(&mut reader)?;

        let is_signed = matches!(
            routing_header.flags.signature_type(),
            SignatureType::Signed
        );

        // skip signature bytes if present
        let signature = if is_signed {
            let mut sig = vec![0u8; SIGNATURE_SIZE];
            reader.read_exact(&mut sig).map_err(|e| e.to_string())?;
            Some(sig)
        } else {
            None
        };

        let block_header = BlockHeader::read(&mut reader)?;

        Ok((
            routing_header,
            signature,
            block_header,
            reader.position() as usize,
        ))
    }

    /// Tries to parse a [RawDXBBlock] from  a u8 slice
    pub fn try_from_bytes(
        bytes: &[u8],
    ) -> Result<RawDXBBlock, DXBBlockParseError> {
        let (routing_header, signature, block_header, raw_bytes_offset) =
            Self::parse_headers(bytes)?;

        Ok(RawDXBBlock {
            routing_header,
            block_header,
            signature,
            raw_bytes: bytes[raw_bytes_offset..].to_vec(),
        })
    }

    /// Tries to parse a [RawDXBBlock] from  a [Vec<u8>]
    /// In contrast to [Self::try_from_bytes], this prevents extra allocations.
    /// The headers are removed from the front of the vector, the raw bytes are kept in place
    pub fn try_from_vec(
        mut bytes: Vec<u8>,
    ) -> Result<RawDXBBlock, DXBBlockParseError> {
        let (routing_header, signature, block_header, raw_bytes_offset) =
            Self::parse_headers(&bytes)?;

        bytes.drain(..raw_bytes_offset);

        Ok(RawDXBBlock {
            routing_header,
            block_header,
            signature,
            raw_bytes: bytes,
        })
    }

    /// Converts the [RawDXBBlock] back into its original DXB representation, including the routing header, signature (if present), block header, and raw bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(self.routing_header.to_bytes());
        if let Some(signature) = &self.signature {
            bytes.extend(signature);
        }
        bytes.extend(self.block_header.to_bytes());
        bytes.extend(&self.raw_bytes);

        update_dxb_block_size(&mut bytes);
        bytes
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
    fn body_offset(&self) -> Option<usize> {
        let mut reader = Cursor::new(&self.raw_bytes);
        EncryptedHeader::read(&mut reader).ok()?;
        Some(reader.position() as usize)
    }

    pub fn set_bounce_back(&mut self, bounce_back: bool) {
        self.routing_header.flags.set_is_bounce_back(bounce_back);
    }

    pub fn is_bounce_back(&self) -> bool {
        self.routing_header.flags.is_bounce_back()
    }

    pub fn sender(&self) -> &Endpoint {
        &self.routing_header.sender
    }

    pub fn block_type(&self) -> BlockType {
        self.block_header.flags_and_timestamp.block_type()
    }

    pub fn endpoint_context_id(&self) -> IncomingEndpointContextId {
        IncomingEndpointContextId::new(
            self.routing_header.sender.clone(),
            self.block_header.block_id.context_id,
        )
    }

    pub fn block_id(&self) -> GlobalBlockId {
        GlobalBlockId::new(
            self.routing_header.sender.clone(),
            &self.block_header,
        )
    }

    pub fn clone_with_new_receivers(&self, new_receivers: Receivers) -> Self {
        let mut new_routing_header = self.routing_header.clone();
        new_routing_header.set_receivers(new_receivers);
        Self {
            routing_header: new_routing_header,
            block_header: self.block_header.clone(),
            signature: self.signature.clone(),
            raw_bytes: self.raw_bytes.clone(),
        }
    }
}

impl Display for RawDXBBlock {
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
    use crate::global::{
        dxb_block::dxb_builder::DXBBlockBuilder,
        protocol_structures::block_header::BlockId,
    };

    #[test]
    pub fn raw_dxb_from_to_bytes_roundtrip() {
        let block = DXBBlockBuilder::new(Endpoint::LOCAL, BlockId::default())
            .with_body(b"Hello, world!")
            .build_unencrypted()
            .build_addressed_block(
                EndpointReceivers::Endpoints(vec![Endpoint::new("@example")]),
                0,
                false,
            );

        let original_dxb = RawDXBBlock::try_from_bytes(&block).unwrap();
        let bytes = original_dxb.to_bytes();
        let bytes_copy =
            RawDXBBlock::try_from_bytes(&bytes).unwrap().to_bytes();

        assert_eq!(bytes, bytes_copy)
    }
}
