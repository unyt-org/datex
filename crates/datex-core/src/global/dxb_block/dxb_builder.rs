use datex_facades::{
    crypto::Crypto,
    error::{BackendError, RandomBytesError, X25519DeriveError},
};

use super::{
    DXB, dxb_parsed::ParsedDXBBlock, dxb_raw::RawDXBBlock, dxb_trait::DxB,
};

use crate::global::protocol_structures::{
    block_header::BlockHeader,
    encrypted_header::EncryptedHeader,
    routing_header::{EncryptionType, RoutingHeader, SignatureType},
};

use crate::prelude::*;
use core::pin::Pin;

#[cfg(feature = "compiler")]
use crate::{
    compiler::{
        CompileOptions, compile_script, error::SimpleOrDetailedCompilerError,
    },
    runtime::Runtime,
};

use crate::crypto::CryptoImpl;

#[derive(Debug)]
pub enum BlockBuilderError {
    SignatureError,
    MissingSignature,
    MissingBody,
    Placeholder,
}

pub struct Keys {
    data_key: [u8; 32],
}

impl Keys {
    fn new() -> Result<Self, RandomBytesError> {
        let data_key: [u8; 32] =
            CryptoImpl::random_bytes(32).try_into().map_err(|_| {
                RandomBytesError::Backend(BackendError::Unavailable(
                    "Random Bytes didn't return exact number of bytes needed",
                ))
            })?;
        Ok(Keys { data_key })
    }

    async fn derive_kek_and_wrap_data_key(
        &self,
        own_pri_cry_key: [u8; 32],
        peer_pub_cry_key: [u8; 32],
    ) -> Result<[u8; 40], BlockBuilderError> {
        // derive kek
        let shared_sec =
            CryptoImpl::derive_x25519(&own_pri_cry_key, &peer_pub_cry_key)
                .await
                .map_err(|_| BlockBuilderError::Placeholder)?;
        let kek = CryptoImpl::hkdf_sha256(&shared_sec, &[0u8; 16])
            .await
            .map_err(|_| BlockBuilderError::Placeholder)?;

        // wrap key
        let wrapped_key = CryptoImpl::key_wrap_rfc3394(&kek, &self.data_key)
            .await
            .map_err(|_| BlockBuilderError::Placeholder)?;

        Ok(wrapped_key)
    }
}

pub struct DXBBuilder {
    // always assumed
    pub routing_header: RoutingHeader,
    pub block_header: BlockHeader,

    pub keys: Option<Keys>,

    // ParsedDXB
    pub encrypted_header: Option<EncryptedHeader>,
    pub signature: Option<Vec<u8>>,
    pub body: Option<Vec<u8>>,

    // RawDXB
    pub raw_bytes: Option<Vec<u8>>,
}

pub trait DXBBuilderTrait {
    fn new_from_defaults() -> DXBBuilder;
    fn new_encrypted() -> DXBBuilder;

    fn build(&self) -> DXB;
    fn build_raw(&self, raw_bytes: &[u8]) -> RawDXBBlock;

    fn gen_data_key(self) -> DXBBuilder;
    fn build_parsed(
        self,
        own_pri_sig_key: Option<[u8; 32]>,
        own_pri_cry_key: Option<[u8; 32]>,
        peer_pub_cry_key: Option<[u8; 32]>,
    ) -> Pin<Box<dyn Future<Output = Result<ParsedDXBBlock, BlockBuilderError>>>>;

    fn set_compiled_body(self, body: &[u8]) -> DXBBuilder;

    fn create_signature(
        self,
        pri_sig_key: [u8; 32],
    ) -> Pin<Box<dyn Future<Output = Result<DXBBuilder, BlockBuilderError>>>>;

    #[cfg(feature = "compiler")]
    fn compile_body_from_script(
        datex_script: &str,
        runtime: Runtime,
    ) -> Result<Vec<u8>, SimpleOrDetailedCompilerError>;

    #[cfg(feature = "compiler")]
    fn set_and_compile_body_from_script(
        self,
        dxscript: &str,
        runtime: Runtime,
    ) -> Result<DXBBuilder, BlockBuilderError>;
}

impl DXBBuilderTrait for DXBBuilder {
    fn new_from_defaults() -> DXBBuilder {
        let routing_header = RoutingHeader::default();
        let block_header = BlockHeader::default();

        DXBBuilder {
            routing_header,
            block_header,

            keys: None,

            encrypted_header: None,
            signature: None,
            body: None,

            raw_bytes: None,
        }
    }

    fn new_encrypted() -> DXBBuilder {
        let mut routing_header = RoutingHeader::default();
        routing_header
            .flags
            .set_encryption_type(EncryptionType::Encrypted);
        let block_header = BlockHeader::default();

        DXBBuilder {
            routing_header,
            block_header,

            keys: None,

            encrypted_header: None,
            signature: None,
            body: None,

            raw_bytes: None,
        }
    }

    fn build(&self) -> DXB {
        unimplemented!();
    }

    fn build_raw(&self, body: &[u8]) -> RawDXBBlock {
        RawDXBBlock {
            routing_header: self.routing_header.clone(),
            block_header: self.block_header.clone(),
            raw_bytes: body.to_vec(),
        }
    }

    fn gen_data_key(mut self) -> DXBBuilder {
        self.keys = Some(Keys::new().unwrap());
        self
    }

    fn build_parsed(
        self,
        own_pri_sig_key: Option<[u8; 32]>,
        own_pri_cry_key: Option<[u8; 32]>,
        peer_pub_cry_key: Option<[u8; 32]>,
    ) -> Pin<Box<dyn Future<Output = Result<ParsedDXBBlock, BlockBuilderError>>>>
    {
        Box::pin(async move {
            match self.routing_header.flags.encryption_type() {
                // if encryption is set, recreate the signature on the ciphertext.
                EncryptionType::Encrypted => {
                    // error in case variables are missing
                    if self.keys.is_none() {
                        return Err(BlockBuilderError::Placeholder);
                    }
                    if own_pri_cry_key.is_none()
                        | peer_pub_cry_key.is_none()
                        | own_pri_sig_key.is_none()
                    {
                        return Err(BlockBuilderError::Placeholder);
                    }

                    // derive key encryption key and wrap data key
                    let keys = self.keys.unwrap();
                    let data_key = keys.data_key;
                    let wrapped_key = keys
                        .derive_kek_and_wrap_data_key(
                            own_pri_cry_key.unwrap(),
                            peer_pub_cry_key.unwrap(),
                        )
                        .await?;

                    if let Some(body) = self.body {
                        // Encrypt body with data key
                        let encrypted_body = CryptoImpl::aes_ctr_encrypt(
                            &data_key, &[0u8; 16], &body,
                        )
                        .await
                        .map_err(|_| BlockBuilderError::Placeholder)?;

                        // recrate signature
                        let hashed_encrypted_body =
                            CryptoImpl::hash_sha256(&encrypted_body)
                                .await
                                .map_err(|_| BlockBuilderError::Placeholder)?;

                        let signature = CryptoImpl::sig_ed25519(
                            own_pri_sig_key.unwrap().as_slice(),
                            hashed_encrypted_body.as_slice(),
                        )
                        .await
                        .map_err(|_| BlockBuilderError::Placeholder)?;

                        return Ok(ParsedDXBBlock {
                            routing_header: self.routing_header.clone(),
                            block_header: self.block_header.clone(),
                            keys: Some(wrapped_key.to_vec()),
                            encrypted_header: self
                                .encrypted_header
                                .unwrap_or_default()
                                .clone(),
                            signature: Some(signature.to_vec()),
                            body: encrypted_body,
                        });
                    } else {
                        return Err(BlockBuilderError::MissingBody);
                    }
                }
                // if encryption is not set, assume signature was created in prior build step.
                EncryptionType::None => {
                    let signature =
                        match self.routing_header.flags.signature_type() {
                            SignatureType::Signed
                            | SignatureType::CryptedSigned => {
                                if self.signature.is_none() {
                                    return Err(
                                        BlockBuilderError::MissingSignature,
                                    );
                                }
                                self.signature
                            }
                            SignatureType::Unsigned => None,
                        };

                    if let Some(body) = self.body {
                        return Ok(ParsedDXBBlock {
                            routing_header: self.routing_header.clone(),
                            block_header: self.block_header.clone(),
                            keys: None,
                            encrypted_header: self
                                .encrypted_header
                                .unwrap_or_default()
                                .clone(),
                            signature,
                            body: body.clone(),
                        });
                    } else {
                        return Err(BlockBuilderError::MissingBody);
                    }
                }
            };
        })
    }

    fn set_compiled_body(mut self, body: &[u8]) -> DXBBuilder {
        self.body = Some(body.to_vec());
        self
    }

    fn create_signature(
        mut self,
        pri_sig_key: [u8; 32],
    ) -> Pin<Box<dyn Future<Output = Result<DXBBuilder, BlockBuilderError>>>>
    {
        Box::pin(async move {
            let body = match self.body.clone() {
                Some(body) => body,
                None => return Err(BlockBuilderError::MissingBody),
            };
            let hashed = CryptoImpl::hash_sha256(&body)
                .await
                .map_err(|_| BlockBuilderError::SignatureError)?;
            let signature =
                CryptoImpl::sig_ed25519(pri_sig_key.as_slice(), &hashed)
                    .await
                    .map_err(|_| BlockBuilderError::SignatureError)?;
            self.signature = Some(signature.to_vec());
            Ok(self)
        })
    }

    // usage:
    // let body = builder::compile_body_from_script(dxscript)
    // builder.set_compiled_body(body)
    #[cfg(feature = "compiler")]
    fn compile_body_from_script(
        datex_script: &str,
        runtime: Runtime,
    ) -> Result<Vec<u8>, SimpleOrDetailedCompilerError> {
        let (body, _) =
            compile_script(datex_script, CompileOptions::default(), runtime)?;

        Ok(body)
    }

    // usage:
    // builder.set_and_compile_body_from_script(dxscript)
    #[cfg(feature = "compiler")]
    fn set_and_compile_body_from_script(
        mut self,
        dxscript: &str,
        runtime: Runtime,
    ) -> Result<DXBBuilder, BlockBuilderError> {
        let compiled_body = Self::compile_body_from_script(dxscript, runtime)
            .map_err(|_| BlockBuilderError::Placeholder)?;
        self.body = Some(compiled_body);
        Ok(self)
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

    use crate::runtime::{CustomRuntimeInfo, RuntimeConfig, RuntimeRunner};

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
            .build_parsed(None, None, None)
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
            .build_parsed(Some(pri_sig_key), Some(pri_key), Some(peer_pub_key))
            .await
            .unwrap();

        // transform to bytes
        let parsed_dxb_block_bytes = parsed_dxb_block.to_bytes();

        // receivers perspective
        // peer receives block and reads from bytes
        let raw_dxb_from_parsed =
            match RawDXBBlock::from_bytes(&parsed_dxb_block_bytes).unwrap() {
                DXB::ParsedDXB(_) => panic!("shouldn't happen"),
                DXB::RawDXB(block) => block,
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
