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
    with_has_only_data: bool,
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
            with_has_only_data: false,
            body: &[],
        }
    }

    pub fn with_signature(
        mut self,
        own_pri_sig_key: OwnPrivateSignatureKey,
    ) -> DXBBlockBuilder<'a> {
        self.keys.signature_private_key = Some(own_pri_sig_key);
        self
    }

    pub fn with_encryption(mut self) -> DXBBlockBuilder<'a> {
        self.keys.symmetric_encryption_key = Some(SymmetricEncryptionKey(
            CryptoImpl::random_bytes(32).try_into().unwrap(),
        ));
        self
    }

    pub fn with_body(mut self, body: &'a [u8]) -> DXBBlockBuilder<'a> {
        self.body = body;
        self
    }

    pub fn with_user_agent(
        mut self,
        user_agent: UserAgent,
    ) -> DXBBlockBuilder<'a> {
        self.user_agent = Some(user_agent);
        self
    }

    pub fn with_block_type(
        mut self,
        block_type: BlockType,
    ) -> DXBBlockBuilder<'a> {
        self.block_type = Some(block_type);
        self
    }

    pub fn with_ttl(mut self, ttl: u8) -> DXBBlockBuilder<'a> {
        self.ttl = Some(ttl);
        self
    }

    pub fn with_distance(mut self, distance: i8) -> DXBBlockBuilder<'a> {
        self.distance = Some(distance);
        self
    }

    pub fn with_is_bounce_back(
        mut self,
        is_bounce_back: bool,
    ) -> DXBBlockBuilder<'a> {
        self.is_bounce_back = is_bounce_back;
        self
    }

    pub fn with_is_end_of_context(
        mut self,
        is_end_of_context: bool,
    ) -> DXBBlockBuilder<'a> {
        self.is_end_of_context = is_end_of_context;
        self
    }

    pub fn with_is_end_of_section(
        mut self,
        is_end_of_section: bool,
    ) -> DXBBlockBuilder<'a> {
        self.is_end_of_section = is_end_of_section;
        self
    }

    pub fn with_has_only_data(
        mut self,
        has_only_data: bool,
    ) -> DXBBlockBuilder<'a> {
        self.with_has_only_data = has_only_data;
        self
    }

    pub fn with_is_debug_block(
        mut self,
        is_debug_block: bool,
    ) -> DXBBlockBuilder<'a> {
        self.is_debug_block = is_debug_block;
        self
    }

    /// Builds the (potentially) encrypted part of the DXB block, which includes the encrypted header and the body.
    /// The returned bytes are not encrypted yet.
    fn build_maybe_encrypted_part(&self) -> (Vec<u8>, BlockHeader, [u8; 16]) {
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
        let iv = [0u8; 16];

        let block_header = BlockHeader {
            block_id: self.block_id.clone(),
            flags_and_timestamp: FlagsAndTimestamp::new()
                .with_block_type(self.block_type.unwrap_or_default())
                .with_creation_timestamp(now)
                .with_is_end_of_context(self.is_end_of_context)
                .with_is_end_of_section(self.is_end_of_section)
                .with_is_debug_block(self.is_debug_block)
                .with_has_iv(true)
                .with_has_only_data(self.with_has_only_data),
            skip_after_block: None,
            lifetime: None,
            represented_by: None,
            iv: Some(iv),
        };

        (encrypted_part, block_header, iv)
    }

    fn build_signed_part(
        &self,
        block_header: &BlockHeader,
        maybe_encrypted_part: Vec<u8>,
    ) -> (Vec<u8>, UnaddressedRoutingHeader) {
        let mut signed_part = block_header.to_bytes();
        signed_part.extend(maybe_encrypted_part);

        let routing_header = UnaddressedRoutingHeader {
            distance: self.distance.unwrap_or(1),
            ttl: self.ttl.unwrap_or(42),
            sender: self.sender.clone(),
            flags: RoutingHeaderFlags::new()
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
        };

        (signed_part, routing_header)
    }

    /// Builds a new [UnaddressedDXBBlock] with the given parameters.
    pub async fn build(
        self,
    ) -> (UnaddressedDXBBlock, Option<SymmetricEncryptionKey>) {
        // build encrypted part
        let (maybe_encrypted_part, block_header, iv) =
            self.build_maybe_encrypted_part();

        // encrypt the encrypted part if a symmetric encryption key is provided
        let maybe_encrypted_part = if let Some(enc_key) =
            &self.keys.symmetric_encryption_key
        {
            // Encrypt body with data key
            CryptoImpl::aes_ctr_encrypt(&enc_key.0, &iv, &maybe_encrypted_part)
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
    use crate::runtime::{CustomRuntimeInfo, RuntimeConfig, RuntimeRunner};

    async fn get_runner() -> RuntimeRunner {
        RuntimeRunner::new(
            RuntimeConfig::default(),
            CustomRuntimeInfo::default(),
        )
        .await
    }
}
