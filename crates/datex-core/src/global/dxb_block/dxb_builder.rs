use datex_facades::crypto::Crypto;

use crate::global::protocol_structures::{
    block_header::BlockHeader,
    encrypted_header::EncryptedHeader,
    routing_header::{EncryptionType, SignatureType},
};

use crate::prelude::*;

use crate::{
    crypto::CryptoImpl,
    global::{
        dxb_block::{
            keys::{
                OwnPrivateSignatureKey, PeerPublicEncryptionKey,
                SymmetricEncryptionKey,
            },
            unaddressed_dxb_block::{
                UnaddressedDXBBlock, UnaddressedRoutingHeader,
            },
        },
        protocol_structures::{
            block_header::{BlockId, BlockType, FlagsAndTimestamp},
            encrypted_header::{EncryptedFlags, UserAgent},
            routing_header::{EndpointReceivers, RoutingHeaderFlags},
            serializable::Serializable,
        },
    },
    time::now_ms,
    values::core_values::endpoint::Endpoint,
};

pub const SIGNATURE_SIZE: usize = 64;

#[derive(Debug)]
pub enum BlockBuilderError {
    SignatureError,
    MissingSignature,
    MissingBody,
}

#[derive(Debug, Default)]
pub struct Keys {
    pub signature_private_key: Option<OwnPrivateSignatureKey>,
    pub symmetric_encryption_key: Option<SymmetricEncryptionKey>,
}

#[derive(Debug)]
pub struct DXBBlockBuilder<'a> {
    keys: Keys,
    sender: Endpoint,
    block_id: BlockId,
    user_agent: Option<UserAgent>,
    block_type: Option<BlockType>,
    ttl: Option<u8>,
    distance: Option<i8>,
    is_bounce_back: bool,
    is_end_of_context: bool,
    is_end_of_section: bool,
    is_debug_block: bool,
    has_only_data: bool,
    has_side_effects: bool,
    body: &'a [u8],
}

/// Structure of a DXB Block:
///
/// RoutingHeader
/// Signature
/// ----- Signed --------------------------
/// BlockHeader                           |
/// ----- Encrypted ----------------+     |
/// EncryptedHeader                 |     |
/// Body                            |     |
/// --------------------------------+-----|
impl<'a> DXBBlockBuilder<'a> {
    pub fn new(sender: Endpoint, block_id: BlockId) -> DXBBlockBuilder<'a> {
        DXBBlockBuilder {
            sender,
            block_id,
            keys: Keys::default(),
            user_agent: None,
            block_type: None,
            ttl: None,
            distance: None,
            is_bounce_back: false,
            is_end_of_context: false,
            is_end_of_section: false,
            is_debug_block: false,
            has_only_data: false,
            has_side_effects: false,
            body: &[],
        }
    }

    /// Sets the has_side_effects flag for the block. This indicates that the block has side effects and should not be replayed.
    pub fn with_has_side_effects(
        mut self,
        has_side_effects: bool,
    ) -> DXBBlockBuilder<'a> {
        self.has_side_effects = has_side_effects;
        self
    }

    /// Sets the signature private key for signing the block. If not set, the block will be unsigned.
    pub fn enable_signature(
        mut self,
        own_pri_sig_key: OwnPrivateSignatureKey,
    ) -> DXBBlockBuilder<'a> {
        self.keys.signature_private_key = Some(own_pri_sig_key);
        self
    }

    /// Creates a new symmetric encryption key and sets it for encrypting the block. If not set, the block will be unencrypted.
    pub fn enable_encryption(mut self) -> DXBBlockBuilder<'a> {
        self.keys.symmetric_encryption_key = Some(SymmetricEncryptionKey(
            CryptoImpl::random_bytes(32).try_into().unwrap(),
        ));
        self
    }

    /// Sets the body of the block.
    pub fn with_body(mut self, body: &'a [u8]) -> DXBBlockBuilder<'a> {
        self.body = body;
        self
    }

    /// Sets the user agent for the block. This is optional.
    pub fn with_user_agent(
        mut self,
        user_agent: UserAgent,
    ) -> DXBBlockBuilder<'a> {
        self.user_agent = Some(user_agent);
        self
    }

    /// Sets the block type for the block.
    pub fn with_block_type(
        mut self,
        block_type: BlockType,
    ) -> DXBBlockBuilder<'a> {
        self.block_type = Some(block_type);
        self
    }

    /// Sets the TTL (Time To Live) for the block.
    pub fn with_ttl(mut self, ttl: u8) -> DXBBlockBuilder<'a> {
        self.ttl = Some(ttl);
        self
    }

    /// Sets the distance for the block.
    pub fn with_distance(mut self, distance: i8) -> DXBBlockBuilder<'a> {
        self.distance = Some(distance);
        self
    }

    /// Sets the bounce back flag for the block.
    pub fn with_is_bounce_back(
        mut self,
        is_bounce_back: bool,
    ) -> DXBBlockBuilder<'a> {
        self.is_bounce_back = is_bounce_back;
        self
    }

    /// Sets the end of context flag for the block.
    pub fn with_is_end_of_context(
        mut self,
        is_end_of_context: bool,
    ) -> DXBBlockBuilder<'a> {
        self.is_end_of_context = is_end_of_context;
        self
    }

    /// Sets the end of section flag for the block.
    pub fn with_is_end_of_section(
        mut self,
        is_end_of_section: bool,
    ) -> DXBBlockBuilder<'a> {
        self.is_end_of_section = is_end_of_section;
        self
    }

    /// Sets the has only data flag for the block. This indicates that the block contains only data and no instructions.
    pub fn with_has_only_data(
        mut self,
        has_only_data: bool,
    ) -> DXBBlockBuilder<'a> {
        self.has_only_data = has_only_data;
        self
    }

    /// Sets the debug block flag for the block. This indicates that the block is a debug block.
    pub fn with_is_debug_block(
        mut self,
        is_debug_block: bool,
    ) -> DXBBlockBuilder<'a> {
        self.is_debug_block = is_debug_block;
        self
    }

    /// Builds the (potentially) encrypted part of the DXB block, which includes the encrypted header and the body.
    /// The returned bytes are not encrypted yet.
    fn build_maybe_encrypted_part(
        &self,
    ) -> (Vec<u8>, BlockHeader, Option<[u8; 16]>) {
        let mut encrypted_flags = EncryptedFlags::default();
        if let Some(user_agent) = &self.user_agent {
            encrypted_flags.set_user_agent(user_agent.clone());
        }

        let encrypted_header = EncryptedHeader {
            flags: encrypted_flags,
            on_behalf_of: None,
        };

        let mut encrypted_part = encrypted_header.to_bytes();
        encrypted_part.extend(self.body);

        let now = now_ms();
        let iv = if self.keys.symmetric_encryption_key.is_some() {
            Some(CryptoImpl::random_bytes(16).try_into().unwrap())
        } else {
            None
        };

        let block_header = BlockHeader {
            block_id: self.block_id.clone(),
            flags_and_timestamp: FlagsAndTimestamp::new()
                .with_block_type(self.block_type.unwrap_or_default())
                .with_creation_timestamp(now)
                .with_is_end_of_context(self.is_end_of_context)
                .with_is_end_of_section(self.is_end_of_section)
                .with_is_debug_block(self.is_debug_block)
                .with_has_iv(iv.is_some())
                .with_has_side_effects(self.has_side_effects)
                .with_has_only_data(self.has_only_data),
            skip_after_block: None,
            lifetime: None,
            represented_by: None,
            iv,
        };

        (encrypted_part, block_header, iv)
    }

    /// Builds the signed part of the DXB block, which includes the block header and the (potentially) encrypted part.
    /// The returned bytes are not signed yet.
    fn build_signed_part(
        &self,
        block_header: &BlockHeader,
        maybe_encrypted_part: Vec<u8>,
    ) -> (Vec<u8>, UnaddressedRoutingHeader) {
        let mut signed_part = block_header.to_bytes();
        signed_part.extend(maybe_encrypted_part);

        let routing_header = UnaddressedRoutingHeader::new(
            self.distance.unwrap_or(1),
            self.ttl.unwrap_or(42),
            self.sender.clone(),
            RoutingHeaderFlags::new()
                .with_signature_type(
                    if self.keys.signature_private_key.is_some() {
                        SignatureType::Signed
                    } else {
                        SignatureType::None
                    },
                )
                .with_encryption_type(
                    if self.keys.symmetric_encryption_key.is_some() {
                        EncryptionType::Encrypted
                    } else {
                        EncryptionType::None
                    },
                )
                .with_is_bounce_back(self.is_bounce_back),
        );

        (signed_part, routing_header)
    }

    /// Builds a new [UnaddressedDXBBlock] on the basis of the [DXBBlockBuilder] and returns the block along with the symmetric encryption key if it was generated.
    /// This function will perform encryption and signing if the corresponding keys are provided.
    /// If no keys are provided, the block will be unencrypted and unsigned.
    /// If a signature key is provided, the block will be signed.
    /// If an encryption key is provided, the block will be encrypted.
    pub async fn build(
        self,
    ) -> (UnaddressedDXBBlock, Option<SymmetricEncryptionKey>) {
        // build encrypted part
        let (maybe_encrypted_part, block_header, iv) =
            self.build_maybe_encrypted_part();

        // encrypt the encrypted part if a symmetric encryption key is provided
        let maybe_encrypted_part =
            if let Some(enc_key) = &self.keys.symmetric_encryption_key {
                // Encrypt body and encrypted header with data key
                CryptoImpl::aes_ctr_encrypt(
                    &enc_key.0,
                    &iv.expect("IV should be present"),
                    &maybe_encrypted_part,
                )
                .await
                .unwrap()
            } else {
                maybe_encrypted_part
            };

        // build signed part
        let (signed_part, routing_header) =
            self.build_signed_part(&block_header, maybe_encrypted_part);

        // create signature for the signed part if a private signature key is provided
        let final_bytes = if let Some(sig_key) = self.keys.signature_private_key
        {
            let mut buffer =
                Vec::with_capacity(signed_part.len() + SIGNATURE_SIZE);
            let signature = DXBBlockBuilder::create_signature(
                signed_part.as_slice(),
                sig_key,
            )
            .await;
            buffer.extend(signature);
            buffer.extend(signed_part);
            buffer
        } else {
            signed_part
        };

        (
            UnaddressedDXBBlock::new(routing_header, block_header, final_bytes),
            self.keys.symmetric_encryption_key,
        )
    }

    /// Builds a new [UnaddressedDXBBlock] with the given parameters and returns the endpoint receivers.
    /// When encryption is enabled, the endpoint receivers will be [EndpointReceivers::EndpointsWithKeys], otherwise they will be [EndpointReceivers::Endpoints].
    /// FIXME: pass peer encryption keys
    pub async fn build_for_receivers(
        self,
        receivers: &[Endpoint],
    ) -> (UnaddressedDXBBlock, EndpointReceivers) {
        let (unaddressed_block, symmetric_key) = self.build().await;

        let receivers = match symmetric_key {
            Some(symmetric_key) => {
                let endpoints_with_keys = receivers
                    .iter()
                    .map(|endpoint| {
                        (endpoint.clone(), PeerPublicEncryptionKey::default())
                    }) // FIXME: pass actual peer encryption key
                    .collect::<Vec<_>>();
                EndpointReceivers::new_with_derived_keys(
                    &endpoints_with_keys,
                    symmetric_key,
                )
                .await
            }
            None => EndpointReceivers::Endpoints(receivers.to_vec()),
        };

        (unaddressed_block, receivers)
    }

    /// Builds a new [UnaddressedDXBBlock] without encryption or signature.
    /// Since no cryptographic operations are performed, this function is synchronous in contrast to [DXBBlockBuilder::build].
    /// If a signature or encryption key is provided, this function will panic.
    pub fn build_unencrypted(self) -> UnaddressedDXBBlock {
        if self.keys.signature_private_key.is_some() {
            panic!("Cannot build unencrypted block with signature");
        }
        if self.keys.symmetric_encryption_key.is_some() {
            panic!("Cannot build unencrypted block with encryption");
        }

        let (maybe_encrypted_part, block_header, _iv) =
            self.build_maybe_encrypted_part();
        let (signed_part, routing_header) =
            self.build_signed_part(&block_header, maybe_encrypted_part);

        UnaddressedDXBBlock::new(routing_header, block_header, signed_part)
    }

    /// Creates a signature for the given body using the provided private signature key.
    async fn create_signature(
        data: &'a [u8],
        pri_sig_key: OwnPrivateSignatureKey,
    ) -> [u8; SIGNATURE_SIZE] {
        let hashed = CryptoImpl::hash_sha256(data).await.unwrap();

        CryptoImpl::sig_ed25519(pri_sig_key.as_slice(), &hashed)
            .await
            .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::global::protocol_structures::routing_header::{
        EncryptionType, SignatureType,
    };

    #[test]
    fn build_unencrypted_block() {
        let body = b"test body";

        let block =
            DXBBlockBuilder::new(Endpoint::default(), BlockId::default())
                .with_body(body)
                .build_unencrypted();

        assert_eq!(
            block.routing_header().flags().signature_type(),
            SignatureType::None
        );
        assert_eq!(
            block.routing_header().flags().encryption_type(),
            EncryptionType::None
        );
    }

    #[test]
    fn build_unencrypted_block_with_custom_ttl_and_distance() {
        let block =
            DXBBlockBuilder::new(Endpoint::default(), BlockId::default())
                .with_ttl(10)
                .with_distance(5)
                .build_unencrypted();

        assert_eq!(block.routing_header().ttl(), 10);
        assert_eq!(block.routing_header().distance(), 5);
    }

    #[test]
    fn build_unencrypted_block_with_bounce_back() {
        let block =
            DXBBlockBuilder::new(Endpoint::default(), BlockId::default())
                .with_is_bounce_back(true)
                .build_unencrypted();

        assert!(block.routing_header().flags().is_bounce_back());
    }

    #[test]
    fn build_unencrypted_block_with_flags() {
        let block =
            DXBBlockBuilder::new(Endpoint::default(), BlockId::default())
                .with_is_end_of_context(true)
                .with_is_end_of_section(true)
                .with_is_debug_block(true)
                .with_has_only_data(true)
                .build_unencrypted();

        assert!(block.block_header().flags_and_timestamp.is_end_of_context());
        assert!(block.block_header().flags_and_timestamp.is_end_of_section());
        assert!(block.block_header().flags_and_timestamp.is_debug_block());
        assert!(block.block_header().flags_and_timestamp.has_only_data());
    }

    #[test]
    #[should_panic(expected = "Cannot build unencrypted block with signature")]
    fn build_unencrypted_block_with_signature_panics() {
        DXBBlockBuilder::new(Endpoint::default(), BlockId::default())
            .enable_signature(OwnPrivateSignatureKey::default())
            .build_unencrypted();
    }

    #[test]
    #[should_panic(expected = "Cannot build unencrypted block with encryption")]
    fn build_unencrypted_block_with_encryption_panics() {
        DXBBlockBuilder::new(Endpoint::default(), BlockId::default())
            .enable_encryption()
            .build_unencrypted();
    }
}
