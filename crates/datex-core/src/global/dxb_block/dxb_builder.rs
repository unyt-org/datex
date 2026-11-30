use datex_facades::{
    crypto::Crypto,
};

use super::{dxb_raw::RawDXBBlock};

use crate::global::protocol_structures::{
    block_header::BlockHeader,
    encrypted_header::EncryptedHeader,
    routing_header::{EncryptionType, RoutingHeader, SignatureType},
};

use crate::prelude::*;

use crate::crypto::CryptoImpl;
use crate::global::dxb_block::unaddressed_dxb_block::{UnaddressedDXBBlock, UnaddressedRoutingHeader};
use crate::global::protocol_structures::block_header::{BlockId, FlagsAndTimestamp};
use crate::global::protocol_structures::encrypted_header::{EncryptedFlags, UserAgent};
use crate::global::protocol_structures::routing_header::RoutingHeaderFlags;
use crate::global::protocol_structures::serializable::Serializable;
use crate::time::now_ms;
use crate::values::core_values::endpoint::Endpoint;

pub const SIGNATURE_SIZE: usize = 64;

#[derive(Debug)]
pub enum BlockBuilderError {
    SignatureError,
    MissingSignature,
    MissingBody,
}

#[derive(Debug, Default)]
pub struct EncryptionKeys {
    pub(crate) symmetric_encryption_key: [u8; 32],
    pub(crate) encryption_private_key: [u8; 32],
}

#[derive(Debug, Default)]
pub struct Keys {
    pub signature_private_key: Option<[u8; 32]>,
    pub encryption_keys: Option<EncryptionKeys>,
}


#[derive(Debug)]
pub struct DXBBuilder<'a> {
    keys: Keys,
    sender: Endpoint,
    block_id: BlockId,
    user_agent: Option<UserAgent>,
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
impl<'a> DXBBuilder<'a> {

    pub fn new(
        sender: Endpoint,
        block_id: BlockId,
    ) -> DXBBuilder<'a> {
        DXBBuilder {
            sender,
            block_id,
            keys: Keys::default(),
            user_agent: None,
            body: &[],
        }
    }

    pub fn with_signature(mut self, own_pri_sig_key: [u8; 32]) -> DXBBuilder<'a> {
        self.keys.signature_private_key = Some(own_pri_sig_key);
        self
    }

    pub fn with_encryption(mut self, own_pri_enc_key: [u8; 32]) -> DXBBuilder<'a> {
        self.keys.encryption_keys = Some(EncryptionKeys {
            symmetric_encryption_key: CryptoImpl::random_bytes(32).try_into().unwrap(),
            encryption_private_key: own_pri_enc_key,
        });
        self
    }

    pub fn with_raw_body(mut self, body: &'a [u8]) -> DXBBuilder<'a> {
        self.body = body;
        self
    }

    pub fn with_user_agent(mut self, user_agent: UserAgent) -> DXBBuilder<'a> {
        self.user_agent = Some(user_agent);
        self
    }

    /// Builds a new [UnaddressedDXBBlock] with the given parameters.
    pub async fn build(
        self,
    ) -> (UnaddressedDXBBlock, EncryptionKeys)
    {
        let now = now_ms();

        let iv = [0u8; 16];

        let mut encrypted_flags = EncryptedFlags::default();
        if let Some(user_agent) = self.user_agent {
            encrypted_flags.set_user_agent(user_agent);
        }

        let encrypted_header = EncryptedHeader {
            flags: encrypted_flags,
            on_behalf_of: None,
        };

        let mut encrypted_part = encrypted_header.to_bytes();
        encrypted_part.extend(self.body);

        let encrypted_part = if let Some(enc_key) = &self.keys.encryption_keys {
            // Encrypt body with data key
            CryptoImpl::aes_ctr_encrypt(
                &enc_key.symmetric_encryption_key, &iv, &encrypted_part,
            )
                .await
                .unwrap()
        }
        else {
            encrypted_part
        };

        let block_header = BlockHeader {
            block_id: self.block_id,
            flags_and_timestamp: FlagsAndTimestamp::new()
                .with_creation_timestamp(now),
            skip_after_block: None,
            lifetime: None,
            represented_by: None,
            iv: Some(iv),
        };

        let mut signed_part = block_header.to_bytes();
        signed_part.extend(encrypted_part);

        let final_bytes = if let Some(sig_key) = self.keys.signature_private_key {
            let mut buffer = Vec::with_capacity(signed_part.len() + SIGNATURE_SIZE);
            let signature = DXBBuilder::create_signature(signed_part.as_slice(), sig_key).await;
            buffer.extend(signature);
            buffer.extend(signed_part);
            buffer
        } else {
            signed_part
        };


        UnaddressedDXBBlock::new(
            UnaddressedRoutingHeader {
                distance: 0, // TODO: pass from builder
                ttl: 42,
                sender: self.sender,
                flags: RoutingHeaderFlags::new()
                    .with_signature_type(if self.keys.signature_private_key.is_some() {
                        SignatureType::Signed
                    } else {
                        SignatureType::None
                    })
                    .with_encryption_type(if self.keys.encryption_keys.is_some() {
                        EncryptionType::Encrypted
                    } else {
                        EncryptionType::None
                    })
                    .with_is_bounce_back(false) // TODO: pass from builder
            },
            final_bytes,
        )
    }


    /// Creates a signature for the given body using the provided private signature key.
    async fn create_signature(
        data: &'a [u8],
        pri_sig_key: [u8; 32],
    ) -> [u8; SIGNATURE_SIZE]
    {
        let hashed = CryptoImpl::hash_sha256(data)
            .await
            .unwrap();
        let signature =
            CryptoImpl::sig_ed25519(pri_sig_key.as_slice(), &hashed)
                .await
                .unwrap();
        signature
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "compiler")]
    use crate::{
        compiler::compile_block,
        global::protocol_structures::serializable::Serializable,
    };

    use crate::{
        global::dxb_block::dxb_common::DXBCommon,
        runtime::{CustomRuntimeInfo, RuntimeConfig, RuntimeRunner},
    };

    async fn get_runner() -> RuntimeRunner {
        RuntimeRunner::new(
            RuntimeConfig::default(),
            CustomRuntimeInfo::default(),
        )
        .await
    }

    #[tokio::test]
    #[cfg(feature = "compiler")]
    pub async fn builder_debug() {
        // checks for defaults
        let dxscript = r"1 + 2";
        let runner = get_runner().await;

        // the old way
        let _old_dxb_block =
            compile_block(dxscript, runner.runtime.clone()).unwrap();

        // new way
        // prep body and pub sig key
        let body = DXBBuilder::compile_body_from_script(
            dxscript,
            runner.runtime.clone(),
        )
        .unwrap();
        let pri_sig_key =
            runner.runtime.com_hub().key_manager.own_keys().pri_key;

        // use builder
        let parsed_dxb_block = DXBBuilder::new_from_defaults()
            .set_compiled_body(&body)
            .create_signature(pri_sig_key)
            .await
            .unwrap()
            .build(None, None, None)
            .await
            .unwrap();

        // extract from parsed block what RawBlock might be missing
        let raw_encrypted_header = parsed_dxb_block.encrypted_header.to_bytes();
        let signature = parsed_dxb_block.signature.clone().unwrap();
        let cry_key = parsed_dxb_block.keys.clone();
        // put eventually missing pieces together with body to from raw bytes
        let raw_bytes = [raw_encrypted_header, signature, body].concat();
        // create new raw dxb from raw bytes
        let raw_dxb_block_bytes = DXBBuilder::new_from_defaults()
            .build_raw(&raw_bytes)
            .to_bytes();

        assert!(cry_key.is_none());
        assert_eq!(raw_dxb_block_bytes, parsed_dxb_block.to_bytes());
    }

    #[tokio::test]
    #[cfg(feature = "compiler")]
    pub async fn builder_debug_crypt() {
        // senders perspective
        let dxscript = r"1 + 2";
        let runner = get_runner().await;

        // prep body and pub sig key
        let body = DXBBuilder::compile_body_from_script(
            dxscript,
            runner.runtime.clone(),
        )
        .unwrap();
        let pri_sig_key =
            runner.runtime.com_hub().key_manager.own_keys().pri_key;
        let pub_sig_key =
            runner.runtime.com_hub().key_manager.own_keys().pub_key;

        let (pub_key, pri_key) = CryptoImpl::gen_x25519().await.unwrap();
        let (peer_pub_key, peer_pri_key) =
            CryptoImpl::gen_x25519().await.unwrap();

        // use builder
        let parsed_dxb_block = DXBBuilder::new_encrypted()
            .set_compiled_body(&body)
            .gen_data_key()
            .build(Some(pri_sig_key), Some(pri_key), Some(peer_pub_key))
            .await
            .unwrap();

        // transform to bytes
        let parsed_dxb_block_bytes = parsed_dxb_block.to_bytes();

        // receivers perspective
        // peer receives block and reads from bytes
        let raw_dxb_from_parsed =
            match RawDXBBlock::from_bytes(&parsed_dxb_block_bytes).unwrap() {
                PartialBlock::ParsedDXB(_) => panic!("shouldn't happen"),
                PartialBlock::RawDXB(block) => block,
            };
        let raw_dxb_from_parsed_decrypted = raw_dxb_from_parsed
            .clone()
            .decrypt_and_validate(pub_sig_key, peer_pri_key, pub_key)
            .await
            .unwrap();

        assert_eq!(raw_dxb_from_parsed.to_bytes(), parsed_dxb_block_bytes);
        assert_eq!(raw_dxb_from_parsed_decrypted.body, body);
    }
}
