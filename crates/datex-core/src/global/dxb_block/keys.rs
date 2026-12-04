use crate::{
    crypto::CryptoImpl,
    global::protocol_structures::routing_header::WrappedSymmetricKey,
};
use binrw::{BinRead, BinWrite};
use core::ops::Deref;
use datex_facades::crypto::Crypto;

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, BinRead, BinWrite)]
pub struct OwnPrivateSignatureKey(pub [u8; 32]);
impl Deref for OwnPrivateSignatureKey {
    type Target = [u8; 32];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, BinRead, BinWrite)]
pub struct OwnPublicSignatureKey(pub [u8; 32]);
impl Deref for OwnPublicSignatureKey {
    type Target = [u8; 32];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl OwnPublicSignatureKey {
    pub fn as_peer_public_signature_key(&self) -> PeerPublicSignatureKey {
        PeerPublicSignatureKey(self.0)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, BinRead, BinWrite)]
pub struct OwnPrivateEncryptionKey(pub [u8; 32]);
impl Deref for OwnPrivateEncryptionKey {
    type Target = [u8; 32];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, BinRead, BinWrite)]
pub struct PeerPublicSignatureKey(pub [u8; 32]);
impl Deref for PeerPublicSignatureKey {
    type Target = [u8; 32];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct SymmetricEncryptionKey(pub [u8; 32]);
impl Deref for SymmetricEncryptionKey {
    type Target = [u8; 32];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl SymmetricEncryptionKey {
    // TODO: move to Receivers
    /// Derives a Key Encryption Key (KEK) using the provided peer's public key and wraps the symmetric encryption key.
    /// Returns a [WrappedSymmetricKey] containing the wrapped key and the ephemeral public key used for the derivation.
    pub(crate) async fn derive_wrapped_symmetric_key(
        &self,
        peer_pub_enc_key: &PeerPublicEncryptionKey,
    ) -> WrappedSymmetricKey {
        let (eph_priv_key, eph_pub_key) =
            CryptoImpl::gen_x25519().await.unwrap();

        // derive kek
        let shared_sec =
            CryptoImpl::derive_x25519(&eph_priv_key, peer_pub_enc_key)
                .await
                .expect("Failed to derive shared secret");
        let kek = CryptoImpl::hkdf_sha256(&shared_sec, &[0u8; 16])
            .await
            .expect("Failed to hash shared secret");

        // wrap key
        let wrapped_key = CryptoImpl::key_wrap_rfc3394(&kek, self)
            .await
            .expect("Failed to wrap data key");

        WrappedSymmetricKey {
            wrapped_key,
            eph_pub_key,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct PeerPublicEncryptionKey(pub [u8; 32]);
impl Deref for PeerPublicEncryptionKey {
    type Target = [u8; 32];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
