use binrw::BinWrite;
use futures_util::io::Cursor;
use datex_facades::crypto::Crypto;
use crate::crypto::CryptoImpl;
use crate::global::dxb_block::dxb_builder::{BlockBuilderError, EncryptionKeys};
use crate::global::dxb_block::dxb_raw::RawDXBBlock;
use crate::global::protocol_structures::routing_header::{RoutingHeaderFlags, Receivers, RoutingHeader};
use crate::global::protocol_structures::serializable::Serializable;
use crate::utils::buffers::write_u16;
use crate::values::core_values::endpoint::Endpoint;

const SIZE_BYTE_POSITION: usize = 3; // magic number (2 bytes) + version (1 byte)
const SIZE_BYTES: usize = 2;

#[derive(Debug)]
pub struct UnaddressedRoutingHeader {
    pub distance: i8,
    pub ttl: u8,
    pub sender: Endpoint,
    pub flags: RoutingHeaderFlags,
}

#[derive(Debug)]
pub struct UnaddressedDXBBlock {
    routing_header: UnaddressedRoutingHeader,
    raw_bytes: Vec<u8>,
}

impl UnaddressedDXBBlock {
    pub fn new(
        routing_header: UnaddressedRoutingHeader,
        raw_bytes: Vec<u8>,
    ) -> Self {
        Self {
            routing_header,
            raw_bytes,
        }
    }

    pub async fn build_addressed_block(
        &self,
        receivers: Receivers,
    ) -> Vec<u8> {
        let routing_header = RoutingHeader::new(
            self.routing_header.ttl,
            self.routing_header.flags,
            self.routing_header.sender.clone(),
            receivers,
        );

        // write routing header and raw bytes to a single byte vector
        let mut bytes = routing_header.to_bytes();
        bytes.extend_from_slice(&self.raw_bytes);

        // update the size field in the final bytes
        let size = bytes.len() as u32;
        write_u16(&mut bytes, &mut SIZE_BYTE_POSITION.clone(), size as u16);

        bytes
    }
    async fn derive_kek_and_wrap_data_key(
        &self,
        own_pri_cry_key: &[u8; 32],
        peer_pub_cry_key: &[u8; 32],
        symmetric_encryption_key: &[u8; 32],
    ) -> Result<[u8; 40], BlockBuilderError> {
        // derive kek
        let shared_sec =
            CryptoImpl::derive_x25519(&own_pri_cry_key, peer_pub_cry_key)
                .await
                .expect("Failed to derive shared secret");
        let kek = CryptoImpl::hkdf_sha256(&shared_sec, &[0u8; 16])
            .await
            .expect("Failed to hash shared secret");

        // wrap key
        let wrapped_key = CryptoImpl::key_wrap_rfc3394(&kek, symmetric_encryption_key)
            .await
            .expect("Failed to wrap data key");

        Ok(wrapped_key)
    }
}