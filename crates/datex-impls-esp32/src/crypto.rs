use alloc::{boxed::Box, format, string::String, vec, vec::Vec};
use datex_facades::{
    crypto::{AsyncCryptoResult, Crypto, CryptoVault},
    error::*,
};

use aes::cipher::{KeyIvInit, StreamCipher};
use aes_kw::KekAes256;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use esp_hal::{aes::Aes, sha::Sha256Context};
use hkdf::Hkdf;
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey, StaticSecret};

#[cfg(feature = "pqc")]
use ml_dsa::{
    Generate, Keypair, MlDsa44, Signer as ml_dsa_signer,
    SigningKey as PqcSigningKey, Verifier as ml_dsa_verifier,
};
#[cfg(feature = "pqc")]
use ml_kem::{
    FromSeed, MlKem512, TryKeyInit,
    kem::{Decapsulate, Encapsulate, Kem, KeyExport},
};

mod hal {
    use esp_hal::{peripherals::SHA, rng::Rng, sha::ShaBackend};
    use spin::{Mutex, MutexGuard, Once, Spin};
    use static_cell::StaticCell;

    static RNG: StaticCell<Mutex<Rng>> = StaticCell::new();
    static INIT: Once<&'static Mutex<Rng>> = Once::new();

    pub fn rng() -> MutexGuard<'static, Rng, Spin> {
        let m = INIT.call_once(|| RNG.init(Mutex::new(Rng::new())));

        m.lock()
    }

    /// SHA must not be executed concurrently multiple times
    pub static SHA_LOCK: embassy_sync::mutex::Mutex<
        embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex,
        (),
    > = embassy_sync::mutex::Mutex::new(());

    static SHA_BACKEND: StaticCell<ShaBackend<'static>> = StaticCell::new();
    static SHA_INIT: Once<()> = Once::new();

    /// Starts the hardware SHA backend on first use.
    pub fn ensure_sha() {
        SHA_INIT.call_once(|| {
            // SAFETY: this crate is the only user of the SHA peripheral;
            // the firmware must not use `peripherals.SHA` elsewhere.
            let sha = unsafe { SHA::steal() };
            let backend = SHA_BACKEND.init(ShaBackend::new(sha));
            // The guard must never drop, or processing stops and hashes hang.
            core::mem::forget(backend.start());
        });
    }
}

pub use hal::rng;

#[cfg(feature = "pqc")]
#[cfg(any(target_arch = "xtensa", target_arch = "riscv32"))]
#[unsafe(no_mangle)]
unsafe extern "Rust" fn __getrandom_v03_custom(
    dest: *mut u8,
    len: usize,
) -> Result<(), getrandom::Error> {
    unsafe { esp_hal::rng::Rng::new().read_into_raw(dest, len) };
    Ok(())
}

/// Cache recently used VerifyingKeys
fn cached_verifying_key(key_bytes: &[u8; 32]) -> Option<VerifyingKey> {
    const CAPACITY: usize = 8;
    static CACHE: spin::Mutex<Vec<([u8; 32], VerifyingKey)>> =
        spin::Mutex::new(Vec::new());

    let mut cache = CACHE.lock();
    if let Some(pos) = cache.iter().position(|(k, _)| k == key_bytes) {
        let entry = cache.remove(pos);
        let key = entry.1;
        cache.push(entry);
        return Some(key);
    }
    let key = VerifyingKey::from_bytes(key_bytes).ok()?;
    if cache.len() >= CAPACITY {
        cache.remove(0);
    }
    cache.push((*key_bytes, key));
    Some(key)
}

pub fn now_ms() -> u64 {
    let rtc = esp_hal::rtc_cntl::Rtc::new(unsafe {
        esp_hal::peripherals::Peripherals::steal()
            .LPWR
            .clone_unchecked()
    });
    rtc.current_time_us() / 1000
}

pub struct AesContext<'a, 'ctx> {
    aes: &'a mut Aes<'ctx>,
}

// could become a trait some day...
impl<'a, 'ctx> AesContext<'a, 'ctx> {
    pub fn take_over(aes: &'a mut Aes<'ctx>) -> Self {
        Self { aes }
    }
    pub fn aes_ctr<'s>(
        &'s mut self,
        key: &'a [u8; 32],
        iv: &'a [u8; 16],
        plaintext: &'a [u8],
    ) -> AsyncCryptoResult<'s, Vec<u8>, <CryptoEsp32 as Crypto>::AesCtrError>
    {
        Box::pin(async move {
            let mut msg = plaintext.to_vec();
            let mut counter_block = *iv;
            for chunk in msg.chunks_mut(16) {
                let mut keystream = counter_block;
                // aes-256 block encryption
                self.aes.encrypt(&mut keystream, *key);

                // XOR keystream with plaintext
                for (byte, mask) in chunk.iter_mut().zip(keystream.iter()) {
                    *byte ^= mask;
                }

                // Ctr64LE increments bytes 0..8 as little-endian u64
                let mut carry = 1u8;
                for byte in &mut counter_block[..8] {
                    let (next, overflow) = byte.overflowing_add(carry);
                    *byte = next;
                    carry = u8::from(overflow);

                    if carry == 0 {
                        break;
                    }
                }
            }

            Ok(msg)
        })
    }

    // multiplication in GF(2^128)
    // using reduction polynomial: x^128 + x^7 + x^2 + x + 1
    fn ghash_mul(x: &mut [u8; 16], h: &[u8; 16]) {
        let mut z = [0u8; 16];
        let mut v = *h;

        // process from most significant to last significant
        for bit in 0..128 {
            if (x[bit / 8] & (0x80 >> (bit % 8))) != 0 {
                for i in 0..16 {
                    z[i] ^= v[i];
                }
            }

            // multiply v by x in in GF(2^128)
            let lsb = v[15] & 1;
            for i in (0..16).rev() {
                v[i] >>= 1;
                if i > 0 {
                    v[i] |= (v[i - 1] & 1) << 7;
                }
            }
            if lsb != 0 {
                v[0] ^= 0xe1;
            }
        }
        *x = z;
    }

    fn ghash_update(state: &mut [u8; 16], h: &[u8; 16], data: &[u8]) {
        for chunk in data.chunks(16) {
            let mut block = [0u8; 16];
            block[..chunk.len()].copy_from_slice(chunk);

            for i in 0..16 {
                state[i] ^= block[i];
            }

            Self::ghash_mul(state, h);
        }
    }

    pub fn aes_gcm_enc<'s>(
        &'s mut self,
        key: &'a [u8; 32],
        nonce: &'a [u8; 12],
        aad: &'a [u8],
        plaintext: &'a [u8],
    ) -> AsyncCryptoResult<
        's,
        (Vec<u8>, [u8; 16]),
        <CryptoEsp32 as Crypto>::AesGcmError,
    > {
        Box::pin(async move {
            // ghash subkey: h = aes_k(0^128)
            let mut h = [0u8; 16];
            self.aes.encrypt(&mut h, *key);

            // iv = nonce || 0x00000001
            let mut iv = [0u8; 16];
            iv[..12].copy_from_slice(nonce);
            iv[15] = 1;

            // CTR encryption starts at inc32(j0)
            let mut counter = iv;
            let mut ct = plaintext.to_vec();

            for chunk in ct.chunks_mut(16) {
                let n = u32::from_be_bytes([
                    counter[12],
                    counter[13],
                    counter[14],
                    counter[15],
                ])
                .wrapping_add(1);

                counter[12..16].copy_from_slice(&n.to_be_bytes());

                let mut keystream = counter;
                self.aes.encrypt(&mut keystream, *key);

                for (byte, mask) in chunk.iter_mut().zip(keystream.iter()) {
                    *byte ^= mask;
                }
            }

            // ghash(a || pad || c || pad || lengths)
            let mut s = [0u8; 16];
            Self::ghash_update(&mut s, &h, aad);
            Self::ghash_update(&mut s, &h, &ct);

            // lenths: aad length and ciphertext lengths in bits
            let mut lengths = [0u8; 16];
            let aad_bitlen = (aad.len() as u64) * 8;
            let ct_bitlen = (ct.len() as u64) * 8;
            lengths[..8].copy_from_slice(&aad_bitlen.to_be_bytes());
            lengths[8..].copy_from_slice(&ct_bitlen.to_be_bytes());

            for i in 0..16 {
                s[i] ^= lengths[i];
            }

            Self::ghash_mul(&mut s, &h);
            // tag = aes_k(iv) xor ghash
            let mut tag = iv;
            self.aes.encrypt(&mut tag, *key);

            for i in 0..16 {
                tag[i] ^= s[i];
            }

            Ok((ct, tag))
        })
    }

    pub fn aes_gcm_dec<'s>(
        &'s mut self,
        key: &'a [u8; 32],
        nonce: &'a [u8; 12],
        aad: &'a [u8],
        ct: &'a [u8],
        tag: &'a [u8],
    ) -> AsyncCryptoResult<'s, Vec<u8>, <CryptoEsp32 as Crypto>::AesGcmError>
    {
        Box::pin(async move {
            let mut h = [0u8; 16];
            self.aes.encrypt(&mut h, *key);

            let mut iv = [0u8; 16];
            iv[..12].copy_from_slice(nonce);
            iv[15] = 1;

            let mut s = [0u8; 16];

            Self::ghash_update(&mut s, &h, aad);
            Self::ghash_update(&mut s, &h, ct);

            let mut lengths = [0u8; 16];

            let aad_bitlen = (aad.len() as u64) * 8;
            let ct_bitlen = (ct.len() as u64) * 8;
            lengths[..8].copy_from_slice(&aad_bitlen.to_be_bytes());
            lengths[8..].copy_from_slice(&ct_bitlen.to_be_bytes());

            for i in 0..16 {
                s[i] ^= lengths[i];
            }
            Self::ghash_mul(&mut s, &h);

            let mut actual_tag = iv;
            self.aes.encrypt(&mut actual_tag, *key);

            for i in 0..16 {
                actual_tag[i] ^= s[i];
            }

            // attempt const time comparison
            let mut diff = 0u8;
            for i in 0..16 {
                diff |= actual_tag[i] ^ tag[i];
            }

            if diff != 0 {
                return Err(AesGcmError::AuthenticationFailed);
            }

            let mut pt = ct.to_vec();
            let mut counter = iv;

            for chunk in pt.chunks_mut(16) {
                let n = u32::from_be_bytes([
                    counter[12],
                    counter[13],
                    counter[14],
                    counter[15],
                ])
                .wrapping_add(1);

                counter[12..16].copy_from_slice(&n.to_be_bytes());

                let mut keystream = counter;
                self.aes.encrypt(&mut keystream, *key);

                for (byte, mask) in chunk.iter_mut().zip(keystream.iter()) {
                    *byte ^= mask;
                }
            }
            Ok(pt)
        })
    }
}

#[derive(Debug, Clone)]
pub struct CryptoEsp32;
impl Crypto for CryptoEsp32 {
    fn create_uuid() -> String {
        // TODO #705: use uuid crate?
        let mut bytes = [0u8; 16];
        rng().read(&mut bytes);

        // set version to 4 -- random
        bytes[6] = (bytes[6] & 0x0F) | 0x40;
        // set variant to RFC 4122
        bytes[8] = (bytes[8] & 0x3F) | 0x80;
        format!(
            "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
            u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            u16::from_be_bytes([bytes[4], bytes[5]]),
            u16::from_be_bytes([bytes[6], bytes[7]]),
            u16::from_be_bytes([bytes[8], bytes[9]]),
            u64::from_be_bytes([
                bytes[10], bytes[11], bytes[12], bytes[13], bytes[14],
                bytes[15], 0, 0
            ]) >> 16
        )
    }

    fn random_bytes(length: usize) -> Vec<u8> {
        let mut bytes = vec![0u8; length];
        rng().read(&mut bytes);
        bytes
    }

    /// Generates a sha256 hash of the given data asynchronously.
    /// Note: The SHA peripheral of the ESP32 must be initialized and kept alive for this function to work.
    fn hash_sha256<'a>(
        to_digest: &'a [u8],
    ) -> AsyncCryptoResult<'a, [u8; 32], Self::Sha256Error> {
        Box::pin(async move {
            hal::ensure_sha();
            let _guard = hal::SHA_LOCK.lock().await;

            let mut ctx = Sha256Context::new();
            let mut out = [0u8; 32];

            ctx.update(to_digest).wait().await;
            Sha256Context::finalize(&mut ctx, &mut out).wait().await;
            Ok(out)
        })
    }

    fn hkdf_sha256<'a>(
        ikm: &'a [u8],
        _salt: &'a [u8],
    ) -> AsyncCryptoResult<'a, [u8; 32], Self::HkdfError> {
        Box::pin(async move {
            let mut okm = [0u8; 32];
            let ctx = Hkdf::<Sha256>::new(None, ikm);
            ctx.expand(b"", &mut okm).map_err(|_| {
                HkdfError::Backend(BackendError::Unavailable("hkdf ctx"))
            })?;
            Ok(okm)
        })
    }

    fn gen_ed25519<'a>()
    -> AsyncCryptoResult<'a, ([u8; 32], [u8; 32]), Self::Ed25519GenError> {
        Box::pin(async move {
            let key: [u8; 32] =
                Self::random_bytes(32).try_into().map_err(|_| {
                    Ed25519GenError::Backend(BackendError::Unavailable(
                        "ed25519 key gen rng",
                    ))
                })?;
            let pri_key = SigningKey::from_bytes(&key);
            let pub_key = pri_key.verifying_key().to_bytes();
            Ok((pub_key, pri_key.to_bytes()))
        })
    }

    fn sig_ed25519<'a>(
        pri_key: &'a [u8],
        data: &'a [u8],
    ) -> AsyncCryptoResult<'a, [u8; 64], Self::Ed25519SignError> {
        Box::pin(async move {
            let prepped_key: [u8; 32] =
                pri_key.to_vec().try_into().map_err(|_| {
                    Ed25519SignError::Backend(BackendError::Unavailable(
                        "ed25519 private key format",
                    ))
                })?;

            Ok(SigningKey::from_bytes(&prepped_key).sign(data).to_bytes())
        })
    }

    fn ver_ed25519<'a>(
        pub_key: &'a [u8],
        sig: &'a [u8],
        data: &'a [u8],
    ) -> AsyncCryptoResult<'a, bool, Self::Ed25519VerifyError> {
        Box::pin(async move {
            let sign: [u8; 64] = sig
                .try_into()
                .map_err(|_| Ed25519VerifyError::InvalidSignature)?;
            let prepped_key: [u8; 32] = pub_key
                .to_vec()
                .try_into()
                .map_err(|_| Ed25519VerifyError::InvalidPublicKey)?;
            let ver = cached_verifying_key(&prepped_key).ok_or(
                Ed25519VerifyError::Backend(BackendError::Unavailable(
                    "ed 25519 verify",
                )),
            )?;
            Ok(ver.verify(data, &Signature::from_bytes(&sign)).is_ok())
        })
    }

    fn aes_ctr_encrypt<'a>(
        key: &'a [u8; 32],
        iv: &'a [u8; 16],
        plaintext: &'a [u8],
    ) -> AsyncCryptoResult<'a, Vec<u8>, Self::AesCtrError> {
        Box::pin(async move {
            type Aes128Ctr64LE = ctr::Ctr64LE<aes::Aes256>;
            let mut msg = plaintext.to_vec();
            let mut cipher = Aes128Ctr64LE::new(key.into(), iv.into());
            cipher.apply_keystream(msg.as_mut_slice());
            Ok(msg)
        })
    }

    fn aes_ctr_decrypt<'a>(
        key: &'a [u8; 32],
        iv: &'a [u8; 16],
        cipher: &'a [u8],
    ) -> AsyncCryptoResult<'a, Vec<u8>, Self::AesCtrError> {
        Self::aes_ctr_encrypt(key, iv, cipher)
    }

    fn key_wrap_rfc3394<'a>(
        kek: &'a [u8; 32],
        key_to_wrap: &'a [u8; 32],
    ) -> AsyncCryptoResult<'a, [u8; 40], Self::KeyWrapError> {
        Box::pin(async move {
            let x = KekAes256::new(kek.into());
            let mut buf = [0u8; 40];
            x.wrap(key_to_wrap.as_slice(), &mut buf).map_err(|_| {
                KeyWrapError::Backend(BackendError::Unavailable("aes-kw"))
            })?;
            Ok(buf)
        })
    }

    fn key_unwrap_rfc3394<'a>(
        kek: &'a [u8; 32],
        wrapped: &'a [u8; 40],
    ) -> AsyncCryptoResult<'a, [u8; 32], Self::KeyUnwrapError> {
        Box::pin(async move {
            let x = KekAes256::new(kek.into());
            let mut buf = [0u8; 32];
            let _ = x.unwrap(wrapped.as_slice(), &mut buf).map_err(|_| {
                KeyUnwrapError::Backend(BackendError::Unavailable("aes-kw"))
            });
            Ok(buf)
        })
    }

    fn gen_x25519<'a>()
    -> AsyncCryptoResult<'a, ([u8; 32], [u8; 32]), Self::X25519GenError> {
        Box::pin(async move {
            let key: [u8; 32] =
                Self::random_bytes(32).try_into().map_err(|_| {
                    X25519GenError::Backend(BackendError::Unavailable(
                        "x25519 key gen rng",
                    ))
                })?;
            let pri_key = StaticSecret::from(key);
            let pub_key = PublicKey::from(&pri_key).to_bytes();
            Ok((pub_key, pri_key.to_bytes()))
        })
    }

    fn derive_x25519<'a>(
        pri_key: &'a [u8; 32],
        peer_pub: &'a [u8; 32],
    ) -> AsyncCryptoResult<'a, [u8; 32], Self::X25519DeriveError> {
        Box::pin(async move {
            let x: [u8; 32] = pri_key.to_vec().try_into().map_err(|_| {
                X25519DeriveError::Backend(BackendError::Unavailable(
                    "x25519 private key (shared secret derivation)",
                ))
            })?;
            let y: [u8; 32] = peer_pub.to_vec().try_into().map_err(|_| {
                X25519DeriveError::Backend(BackendError::Unavailable(
                    "x25519 public key (shared secret derivation)",
                ))
            })?;
            let private_key = StaticSecret::from(x);
            let public_key = PublicKey::from(y);
            Ok(private_key.diffie_hellman(&public_key).to_bytes())
        })
    }
}

// note: dev only
#[cfg(feature = "pqc")]
impl CryptoEsp32 {
    /// generates seed for ml-kem, as well as
    /// decapsulation key (private key)
    /// encapsulation key (public key)
    pub fn gen_mlkem() -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let (dk, ek) = MlKem512::generate_keypair();
        let decap_key = dk.to_bytes().to_vec();
        let seed = dk.to_seed().unwrap().to_vec();
        let encap_key = ek.to_bytes().to_vec();
        (seed.to_vec(), decap_key, encap_key)
    }

    /// set ml-kem seed
    pub fn import_mlkem_keypair_from_seed(
        vault: &mut CryptoVault,
        seed: Vec<u8>,
    ) {
        /*
        // note: verify seed is actually working
        let kem_seed = ml_kem::array::Array::from_iter(seed);
        let (dk, ek) = MlKem512::from_seed(&kem_seed);
        let encap_key = ek.to_bytes().to_vec();
        */
        vault.kem_seed = seed;
    }

    /// derives decap and encap keys for ml-kem
    pub fn export_mlkem_keypair_from_seed(
        vault: &CryptoVault,
    ) -> (Vec<u8>, Vec<u8>) {
        let kem_seed = ml_kem::array::Array::from_iter(vault.kem_seed.clone());
        let (dk, ek) = MlKem512::from_seed(&kem_seed);
        let decap_key = dk.to_bytes().to_vec();
        let encap_key = ek.to_bytes().to_vec();
        (decap_key, encap_key)
    }

    /// generates new random encryption key (shared_secret),
    /// and it's corresponding encapsulated key (ciphertext)
    /// (FIPS 203)
    pub fn enc_mlkem(peer_pub: Vec<u8>) -> (Vec<u8>, Vec<u8>) {
        let ek = ml_kem::ml_kem_512::EncapsulationKey::new_from_slice(
            peer_pub.as_slice(),
        )
        .unwrap();
        let (ciphertext, shared_secret) = ek.encapsulate();
        (ciphertext.to_vec(), shared_secret.to_vec())
    }

    /// decapsulates ml-kem key
    pub fn dec_mlkem(vault: &CryptoVault, ct: Vec<u8>) -> Vec<u8> {
        let (dk, _) = MlKem512::from_seed(&ml_kem::array::Array::from_iter(
            vault.kem_seed.clone(),
        ));
        dk.decapsulate(&ml_kem::array::Array::from_iter(ct))
            .to_vec()
    }

    /// generates seed, signature key and verification key for ml-dsa
    pub fn gen_mldsa() -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let sig_seed = PqcSigningKey::<MlDsa44>::generate().to_seed().to_vec();
        // TODO: remove clone...
        let sk = PqcSigningKey::<MlDsa44>::from_seed(
            &ml_dsa::common::array::Array::from_iter(sig_seed.clone()),
        );
        let sig_key = sk.to_bytes().to_vec();
        let ver_key = sk.verifying_key().encode().to_vec();
        (sig_seed, sig_key, ver_key)
    }

    /// sets ml-dsa seed
    pub fn import_mldsa_keypair_from_seed(
        vault: &mut CryptoVault,
        seed: Vec<u8>,
    ) {
        /*
        // note: verify seed is working
        let sk = SigningKey::<MlDsa44>::from_seed(
            &ml_dsa::common::array::Array::from_iter(seed.clone()),
        );
        let ver_key = sk.verifying_key().encode().to_vec();
        */
        vault.dsa_seed = seed;
    }

    /// derives signature and verification key for ml-dsa
    pub fn export_mldsa_keypair_from_seed(
        vault: &CryptoVault,
    ) -> (Vec<u8>, Vec<u8>) {
        let sk = PqcSigningKey::<MlDsa44>::from_seed(
            &ml_dsa::common::array::Array::from_iter(vault.dsa_seed.clone()),
        );
        let sig_key = sk.to_bytes().to_vec();
        let ver_key = sk.verifying_key().encode().to_vec();
        (sig_key, ver_key)
    }

    /// creates ml-dsa signature
    pub fn sig_mldsa(vault: &CryptoVault, data: &[u8]) -> Vec<u8> {
        let sk = PqcSigningKey::<MlDsa44>::from_seed(
            &ml_dsa::common::array::Array::from_iter(vault.dsa_seed.clone()),
        );
        let sig = sk.sign(data).encode();
        sig.to_vec()
    }

    /// verifies ml-dsa signature
    pub fn ver_mldsa(sig: Vec<u8>, ver_key: Vec<u8>, data: &[u8]) -> bool {
        let ver_key = ml_dsa::VerifyingKey::<MlDsa44>::decode(
            &ml_dsa::common::array::Array::from_iter(ver_key),
        );
        let ver = ver_key.verify(
            data,
            &ml_dsa::Signature::decode(
                &ml_dsa::common::array::Array::from_iter(sig),
            )
            .unwrap(),
        );
        ver.is_ok()
    }
}
