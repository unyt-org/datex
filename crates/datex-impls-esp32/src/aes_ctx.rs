#![no_std]
extern crate alloc;
use crate::crypto::CryptoEsp32;
use alloc::{boxed::Box, vec::Vec};
use datex_facades::{
    crypto::{AsyncCryptoResult, Crypto},
    error::{AesCtrError, AesGcmError},
};
use esp_hal::aes::Aes;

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
