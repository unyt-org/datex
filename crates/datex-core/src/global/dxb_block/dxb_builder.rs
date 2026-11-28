use datex_facades::crypto::Crypto;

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

pub struct DXBBuilder {
    // always assumed
    pub routing_header: RoutingHeader,
    pub block_header: BlockHeader,

    // ParsedDXB
    pub encrypted_header: Option<EncryptedHeader>,
    pub signature: Option<Vec<u8>>,
    pub body: Option<Vec<u8>>,

    // RawDXB
    pub raw_bytes: Option<Vec<u8>>,
}

pub trait DXBBuilderTrait {
    fn new_from_defaults() -> DXBBuilder;

    fn build(&self) -> DXB;
    fn build_raw(&self, raw_bytes: &[u8]) -> RawDXBBlock;
    fn build_parsed(
        self,
    ) -> Pin<Box<dyn Future<Output = Result<ParsedDXBBlock, BlockBuilderError>>>>;

    fn set_compiled_body(self, body: &[u8]) -> DXBBuilder;

    fn create_signature(
        self,
        pub_sig_key: [u8; 32],
    ) -> Pin<Box<dyn Future<Output = Result<DXBBuilder, BlockBuilderError>>>>;

    fn encrypt(
        self,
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

    fn build_parsed(
        self,
    ) -> Pin<Box<dyn Future<Output = Result<ParsedDXBBlock, BlockBuilderError>>>>
    {
        Box::pin(async move {
            if self.body.is_none() {
                return Err(BlockBuilderError::MissingBody);
            }
            if self.signature.is_none() {
                return Err(BlockBuilderError::MissingSignature);
            }

            let maybe_encrypted_self =
                match self.routing_header.flags.encryption_type() {
                    EncryptionType::Encrypted => self.encrypt().await.unwrap(),
                    EncryptionType::None => self,
                };

            if let Some(body) = maybe_encrypted_self.body {
                Ok(ParsedDXBBlock {
                    routing_header: maybe_encrypted_self.routing_header.clone(),
                    block_header: maybe_encrypted_self.block_header.clone(),
                    encrypted_header: maybe_encrypted_self
                        .encrypted_header
                        .unwrap_or_default()
                        .clone(),
                    signature: maybe_encrypted_self.signature.clone(),
                    body: body.clone(),
                })
            } else {
                Err(BlockBuilderError::MissingBody)
            }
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

    fn encrypt(
        self,
    ) -> Pin<Box<dyn Future<Output = Result<DXBBuilder, BlockBuilderError>>>>
    {
        unimplemented!();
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
            .build_parsed()
            .await
            .unwrap();

        // extract from parsed block what RawBlock might be missing
        let raw_encrypted_header = parsed_dxb_block.encrypted_header.to_bytes();
        let signature = parsed_dxb_block.signature.clone().unwrap();
        // put eventually missing pieces together with body to from raw bytes
        let raw_bytes = [raw_encrypted_header, signature, body].concat();
        // create new raw dxb from raw bytes
        let raw_dxb_block_bytes = DXBBuilder::new_from_defaults()
            .build_raw(&raw_bytes)
            .to_bytes();

        assert_eq!(raw_dxb_block_bytes, parsed_dxb_block.to_bytes());
    }
}
