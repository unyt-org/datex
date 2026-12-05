use crate::prelude::*;
use core::sync::atomic::{AtomicU32, Ordering};
use datex_facades::crypto::{AsyncCryptoResult, Crypto};

pub struct CryptoStub;

static UUID_COUNTER: AtomicU32 = AtomicU32::new(1);

fn generate_pseudo_uuid() -> String {
    let count = UUID_COUNTER.fetch_add(1, Ordering::Relaxed);

    // Encode counter into last segment, keeping UUID-like structure
    format!("00000000-0000-0000-0000-{count:012x}")
}

impl Crypto for CryptoStub {
    fn create_uuid() -> String {
        generate_pseudo_uuid()
    }

    /// Stub implementation of random byte generation always returns a vector of zeros.
    fn random_bytes(length: usize) -> Vec<u8> {
        vec![0u8; length]
    }

    // Stub implementation of SHA256 hashing always returns a fixed hash of zeros.
    fn hash_sha256<'a>(
        _to_digest: &'a [u8],
    ) -> AsyncCryptoResult<'a, [u8; 32], Self::Sha256Error> {
        Box::pin(async { Ok([0u8; 32]) })
    }

    fn hkdf_sha256<'a>(
        _ikm: &'a [u8],
        _salt: &'a [u8],
    ) -> AsyncCryptoResult<'a, [u8; 32], Self::HkdfError> {
        Box::pin(async { Ok([0u8; 32]) })
    }

    /// Stub implementation of Ed25519 key generation always generates a fixed key pair of zeros.
    fn gen_ed25519<'a>()
    -> AsyncCryptoResult<'a, ([u8; 32], [u8; 32]), Self::Ed25519GenError> {
        Box::pin(async { Ok(([0u8; 32], [0u8; 32])) })
    }

    /// Stub implementation of Ed25519 signing always returns a fixed signature of zeros.
    fn sig_ed25519<'a>(
        _pri_key: &'a [u8],
        _data: &'a [u8],
    ) -> AsyncCryptoResult<'a, [u8; 64], Self::Ed25519SignError> {
        Box::pin(async { Ok([0u8; 64]) })
    }

    /// Stub implementation of Ed25519 signature verification always returns true.
    fn ver_ed25519<'a>(
        _pub_key: &'a [u8],
        _sig: &'a [u8],
        _data: &'a [u8],
    ) -> AsyncCryptoResult<'a, bool, Self::Ed25519VerifyError> {
        Box::pin(async { Ok(true) })
    }

    fn aes_ctr_encrypt<'a>(
        _key: &'a [u8; 32],
        _iv: &'a [u8; 16],
        plaintext: &'a [u8],
    ) -> AsyncCryptoResult<'a, Vec<u8>, Self::AesCtrError> {
        Box::pin(async { Ok(plaintext.to_vec()) })
    }

    fn aes_ctr_decrypt<'a>(
        _key: &'a [u8; 32],
        _iv: &'a [u8; 16],
        cipher: &'a [u8],
    ) -> AsyncCryptoResult<'a, Vec<u8>, Self::AesCtrError> {
        Box::pin(async { Ok(cipher.to_vec()) })
    }

    fn key_wrap_rfc3394<'a>(
        _kek: &'a [u8; 32],
        _key_to_wrap: &'a [u8; 32],
    ) -> AsyncCryptoResult<'a, [u8; 40], Self::KeyWrapError> {
        Box::pin(async { Ok([0u8; 40]) })
    }

    fn key_unwrap_rfc3394<'a>(
        _kek: &'a [u8; 32],
        _wrapped: &'a [u8; 40],
    ) -> AsyncCryptoResult<'a, [u8; 32], Self::KeyUnwrapError> {
        Box::pin(async { Ok([0u8; 32]) })
    }

    fn gen_x25519<'a>()
    -> AsyncCryptoResult<'a, ([u8; 32], [u8; 32]), Self::X25519GenError> {
        Box::pin(async { Ok(([0u8; 32], [0u8; 32])) })
    }

    fn derive_x25519<'a>(
        _pri_key: &'a [u8; 32],
        _peer_pub: &'a [u8; 32],
    ) -> AsyncCryptoResult<'a, [u8; 32], Self::X25519DeriveError> {
        Box::pin(async { Ok([0u8; 32]) })
    }
}
