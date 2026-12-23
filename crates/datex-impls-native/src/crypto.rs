use datex_facades::crypto::{AsyncCryptoResult, Crypto};
use datex_facades::error::{
    BackendError, Ed25519SignError, Ed25519VerifyError, HkdfError, KeyUnwrapError, KeyWrapError, X25519DeriveError,
};

use aes::cipher::{KeyIvInit, StreamCipher};
use aes_kw::KekAes256;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use hkdf::Hkdf;
use rand::TryRng;
use rand::rngs::SysRng;
use sha2::{Digest, Sha256};
use uuid::Uuid;
use x25519_dalek::{PublicKey, StaticSecret};

type Aes256Ctr = ctr::Ctr128BE<aes::Aes256>;

#[derive(Debug, Clone, PartialEq)]
pub struct CryptoNative;

impl CryptoNative {
    fn random_32() -> [u8; 32] {
        let mut out = [0u8; 32];
        SysRng
            .try_fill_bytes(&mut out)
            .expect("CryptoNative random_bytes failed");
        out
    }
}

impl Crypto for CryptoNative {
    fn create_uuid() -> String {
        Uuid::new_v4().to_string()
    }

    fn random_bytes(length: usize) -> Vec<u8> {
        let mut out = vec![0u8; length];
        SysRng
            .try_fill_bytes(&mut out)
            .expect("CryptoNative random_bytes failed");
        out
    }

    fn hash_sha256<'a>(to_digest: &'a [u8]) -> AsyncCryptoResult<'a, [u8; 32], Self::Sha256Error> {
        Box::pin(async move { Ok(Sha256::digest(to_digest).into()) })
    }

    fn hkdf_sha256<'a>(ikm: &'a [u8], salt: &'a [u8]) -> AsyncCryptoResult<'a, [u8; 32], Self::HkdfError> {
        Box::pin(async move {
            let mut okm = [0u8; 32];
            Hkdf::<Sha256>::new(Some(salt), ikm)
                .expand(b"", &mut okm)
                .map_err(|_| HkdfError::Backend(BackendError::Unavailable("hkdf expand")))?;
            Ok(okm)
        })
    }

    // Returns (public, private); private is the 32-byte seed, same format as
    // OpenSSL raw_private_key
    fn gen_ed25519<'a>() -> AsyncCryptoResult<'a, ([u8; 32], [u8; 32]), Self::Ed25519GenError> {
        Box::pin(async move {
            let sk = SigningKey::from_bytes(&Self::random_32());
            Ok((sk.verifying_key().to_bytes(), sk.to_bytes()))
        })
    }

    fn sig_ed25519<'a>(pri_key: &'a [u8], data: &'a [u8]) -> AsyncCryptoResult<'a, [u8; 64], Self::Ed25519SignError> {
        Box::pin(async move {
            let seed: [u8; 32] = pri_key.try_into().map_err(|_| Ed25519SignError::InvalidPrivateKey)?;
            Ok(SigningKey::from_bytes(&seed).sign(data).to_bytes())
        })
    }

    fn ver_ed25519<'a>(
        pub_key: &'a [u8],
        sig: &'a [u8],
        data: &'a [u8],
    ) -> AsyncCryptoResult<'a, bool, Self::Ed25519VerifyError> {
        Box::pin(async move {
            let pk: [u8; 32] = pub_key.try_into().map_err(|_| Ed25519VerifyError::InvalidPublicKey)?;
            let vk = VerifyingKey::from_bytes(&pk).map_err(|_| Ed25519VerifyError::InvalidPublicKey)?;
            let sig: [u8; 64] = sig.try_into().map_err(|_| Ed25519VerifyError::InvalidSignature)?;
            Ok(vk.verify(data, &Signature::from_bytes(&sig)).is_ok())
        })
    }

    fn aes_ctr_encrypt<'a>(
        key: &'a [u8; 32],
        iv: &'a [u8; 16],
        plaintext: &'a [u8],
    ) -> AsyncCryptoResult<'a, Vec<u8>, Self::AesCtrError> {
        Box::pin(async move {
            let mut buf = plaintext.to_vec();
            Aes256Ctr::new(key.into(), iv.into()).apply_keystream(&mut buf);
            Ok(buf)
        })
    }

    fn aes_ctr_decrypt<'a>(
        key: &'a [u8; 32],
        iv: &'a [u8; 16],
        cipher_text: &'a [u8],
    ) -> AsyncCryptoResult<'a, Vec<u8>, Self::AesCtrError> {
        Self::aes_ctr_encrypt(key, iv, cipher_text)
    }

    fn key_wrap_rfc3394<'a>(
        kek_bytes: &'a [u8; 32],
        rb: &'a [u8; 32],
    ) -> AsyncCryptoResult<'a, [u8; 40], Self::KeyWrapError> {
        Box::pin(async move {
            let mut wrapped = [0u8; 40];
            KekAes256::new(kek_bytes.into())
                .wrap(rb, &mut wrapped)
                .map_err(|_| KeyWrapError::Backend(BackendError::Unavailable("aes-kw wrap")))?;
            Ok(wrapped)
        })
    }

    fn key_unwrap_rfc3394<'a>(
        kek_bytes: &'a [u8; 32],
        cipher: &'a [u8; 40],
    ) -> AsyncCryptoResult<'a, [u8; 32], Self::KeyUnwrapError> {
        Box::pin(async move {
            let mut unwrapped = [0u8; 32];
            KekAes256::new(kek_bytes.into())
                .unwrap(cipher, &mut unwrapped)
                .map_err(|_| KeyUnwrapError::IntegrityCheckFailed)?;
            Ok(unwrapped)
        })
    }

    fn gen_x25519<'a>() -> AsyncCryptoResult<'a, ([u8; 32], [u8; 32]), Self::X25519GenError> {
        Box::pin(async move {
            let sk = StaticSecret::from(Self::random_32());
            Ok((PublicKey::from(&sk).to_bytes(), sk.to_bytes()))
        })
    }

    fn derive_x25519<'a>(
        pri_key: &'a [u8; 32],
        peer_raw: &'a [u8; 32],
    ) -> AsyncCryptoResult<'a, [u8; 32], Self::X25519DeriveError> {
        Box::pin(async move {
            let shared = StaticSecret::from(*pri_key).diffie_hellman(&PublicKey::from(*peer_raw));
            if !shared.was_contributory() {
                return Err(X25519DeriveError::InvalidPeerPublicKey);
            }
            Ok(shared.to_bytes())
        })
    }
}
