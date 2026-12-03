use crate::{
    global::{
        dxb_block::{
            global_block_id::GlobalBlockId,
            dxb_parsed::ParsedDXBBlock,
            dxb_common::DXBCommon,
            error::{DXBBlockParseError, DXBHeaderParsingError},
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
    utils::buffers::write_u16,
    values::core_values::endpoint::Endpoint,
};

use binrw::{
    BinRead, BinWrite,
    io::{Cursor, Read},
};
use core::{fmt::Display, pin::Pin};
use datex_facades::crypto::Crypto;

use crate::crypto::CryptoImpl;
use crate::global::dxb_block::dxb_builder::SIGNATURE_SIZE;
use crate::global::dxb_block::keys::{OwnPrivateEncryptionKey, OwnPublicSignatureKey, PeerPublicSignatureKey};
use crate::global::dxb_block::unaddressed_dxb_block::{UnaddressedDXBBlock, SIZE_BYTES, SIZE_BYTE_POSITION, UnaddressedRoutingHeader};
use crate::global::protocol_structures::routing_header::EndpointReceivers;
use crate::global::protocol_structures::serializable::Serializable;

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct RawDXBBlock {
    pub routing_header: RoutingHeader,
    pub block_header: BlockHeader,

    pub signature: Option<Vec<u8>>,

    #[serde(skip)]
    /// The raw bytes of the block, containing the optionally encrypted parts: [EncryptedHeader] and the body of the block.
    pub raw_bytes: Vec<u8>,
}

fn has_dxb_magic_number(dxb: &[u8]) -> bool {
    dxb.len() >= 2 && dxb[0] == 0x01 && dxb[1] == 0x64
}

impl RawDXBBlock {
    pub fn to_unaddressed_block(self) -> UnaddressedDXBBlock {
        // create a new UnaddressedRoutingHeader from the routing header, without the receivers list
        let routing_header = UnaddressedRoutingHeader {
            distance: self.routing_header.distance,
            ttl: self.routing_header.ttl,
            sender: self.routing_header.sender,
            flags: self.routing_header.flags,
        };

        // restore the full bytes of the block (signature + block header + raw bytes)
        let mut remaining_bytes = if let Some(mut signature) = self.signature {
            signature.extend(self.block_header.to_bytes());
            signature
        } else {
            self.block_header.to_bytes()
        };
        remaining_bytes.extend(self.raw_bytes);

        UnaddressedDXBBlock::new(routing_header, self.block_header, remaining_bytes)
    }

    pub fn to_unaddressed_block_and_receivers(self) -> (UnaddressedDXBBlock, Receivers) {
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
        self.decrypt_and_validate(
            &Endpoint::LOCAL,
            PeerPublicSignatureKey::default(),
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
    ) -> Result<ParsedDXBBlock, DXBBlockParseError>
    {
        let mut reader = Cursor::new(self.raw_bytes);
        let wrapped_cry_key =
            match self.routing_header.flags.encryption_type() {
                EncryptionType::Encrypted => {
                    match self.routing_header.receivers() {
                        Receivers::EndpointReceivers(EndpointReceivers::EndpointsWithKeys(endpoints_with_keys)) => {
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


        let signature = match self.routing_header.flags.signature_type() {
            SignatureType::Signed | SignatureType::CryptedSigned => {
                let mut signature = Vec::from([0u8; 64]);
                reader.read_exact(&mut signature).map_err(|e| {
                    DXBBlockParseError::IOError(format!(
                        "Failed to read encrypted signature: {}",
                        e
                    ))
                })?;
                Some(signature)
            }
            _ => None,
        };

        let mut signed_part = Vec::new();
        reader.read_to_end(&mut signed_part).map_err(|e| e.to_string())?;

        let hashed = CryptoImpl::hash_sha256(&signed_part)
            .await
            .map_err(|_| DXBBlockParseError::IllegalState)?;

        let valid = match signature.clone() {
            Some(sig) => CryptoImpl::ver_ed25519(
                peer_pub_sig_key.as_slice(),
                &sig,
                hashed.as_slice(),
            )
                .await
                .map_err(|_| DXBBlockParseError::IllegalState)?,
            None => {
                match self.routing_header.flags.signature_type() {
                    SignatureType::Signed
                    | SignatureType::CryptedSigned => {
                        return Err(DXBBlockParseError::IllegalState);
                    }
                    // if no signature, and no signature flag block is considered valid?
                    SignatureType::None => true,
                }
            }
        };

        if !valid {
            return Err(DXBBlockParseError::IllegalState);
        };

        let mut signed_part_reader = Cursor::new(signed_part);

        let block_header = BlockHeader::read(&mut signed_part_reader)?;

        let mut encrypted_part = Vec::new();
        signed_part_reader.read_to_end(&mut encrypted_part).map_err(|e| e.to_string())?;

        // decrypt
        let decrypted_part = match self.routing_header.flags.encryption_type() {
            EncryptionType::Encrypted => {
                match wrapped_cry_key {
                    None => return Err(DXBBlockParseError::IllegalState),
                    Some(wrapped_key) => {
                        let eph_pub_key = wrapped_key.eph_pub_key;
                        let wrapped_key = wrapped_key.wrapped_key;

                        let shared_sec = CryptoImpl::derive_x25519(
                            &own_pri_enc_key,
                            &eph_pub_key,
                        )
                            .await
                            .map_err(|_| DXBBlockParseError::IllegalState)?;
                        let kek = CryptoImpl::hkdf_sha256(&shared_sec, &[0u8; 16])
                            .await
                            .map_err(|_| DXBBlockParseError::IllegalState)?;

                        let data_key = CryptoImpl::key_unwrap_rfc3394(&kek, &wrapped_key)
                            .await
                            .map_err(|_| DXBBlockParseError::IllegalState)?;

                        CryptoImpl::aes_ctr_decrypt(&data_key, &[0u8; 16], &encrypted_part)
                            .await
                            .map_err(|_| DXBBlockParseError::IllegalState)?
                    }
                }
            }
            _ => encrypted_part,
        };

        let mut decrypted_part_reader = Cursor::new(&decrypted_part);

        let encrypted_header = EncryptedHeader::read(&mut decrypted_part_reader)?;
        let mut body = Vec::new();
        decrypted_part_reader.read_to_end(&mut body).map_err(|e| e.to_string())?;

        let block = ParsedDXBBlock {
            routing_header: self.routing_header,
            block_header,
            encrypted_header,
            body: decrypted_part,
        };

        Ok(block)
    }

    pub fn try_from_bytes(bytes: &[u8]) -> Result<RawDXBBlock, DXBBlockParseError> {
        let mut reader = Cursor::new(bytes);
        let routing_header = RoutingHeader::read(&mut reader)?;

        let is_signed = matches!(
            routing_header.flags.signature_type(),
            SignatureType::Signed | SignatureType::CryptedSigned
        );

        let mut raw_bytes = Vec::with_capacity(bytes.len() - reader.position() as usize);

        // skip signature bytes if present
        let signature = if is_signed {
            let mut sig = vec![0u8; SIGNATURE_SIZE];
            reader.read_exact(&mut sig).map_err(|e| e.to_string())?;
            Some(sig)
        } else {
            None
        };

        let block_header = BlockHeader::read(&mut reader)?;

        reader.read_to_end(&mut raw_bytes).map_err(|e| e.to_string())?;

        let block = RawDXBBlock {
            routing_header,
            block_header,
            signature,
            raw_bytes,
        };

        Ok(block)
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
        bytes
    }

    /// Get the body of the block. This only returns the body if the block is not encrypted. If the block is encrypted, it returns None.
    pub fn get_body(&self) -> Option<&[u8]> {
        if self.routing_header.flags.encryption_type() == EncryptionType::Encrypted {
            return None;
        }
        Some(&self.raw_bytes[self.body_offset()?..])
    }

    /// Sets the body of the block. This only works if the block is not encrypted or signed. If the block is encrypted or signed, it returns an error.
    pub fn set_body(&mut self, body: &[u8]) -> Result<(), ()> {
        if self.routing_header.flags.encryption_type() == EncryptionType::Encrypted {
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
        IncomingEndpointContextId::new(self.routing_header.sender.clone(), self.block_header.block_id.context_id)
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

    #[test]
    pub fn raw_dxb_from_to_bytes_roundtrip() {
        let original_dxb = RawDXBBlock::default();
        let bytes = original_dxb.to_bytes();
        let bytes_copy = RawDXBBlock::try_from_bytes(&bytes).unwrap().to_bytes();

        assert_eq!(bytes, bytes_copy)
    }
}
