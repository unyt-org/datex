#![no_std]
extern crate alloc;

use crate::crypto::CryptoEsp32;
use alloc::boxed::Box;
use alloc::vec::Vec;
use datex_facades::crypto::{AsyncCryptoResult, Crypto};
use datex_facades::error::{AesCtrError, AesGcmError};
use esp_hal::aes::Aes;

/*
Glossary

CTR: Counter Mode
ctr: counter
pt: plaintext
ct: ciphertext
enc: encrypt/encryption
dec: decrypt/decryption
op: operation
iv: initial vector
GF: Finite Field (akronym stands for GaloisField)
GF(x^y): Finite field with x^y elements
lsb: least significant bit
gen: generate
aad: additionally authenticated data
*/

pub struct AesContext<'a, 'ctx> {
    aes: &'a mut Aes<'ctx>,
}

impl<'a, 'ctx> AesContext<'a, 'ctx> {
    pub fn take_over(aes: &'a mut Aes<'ctx>) -> Self {
        Self { aes }
    }

    pub fn aes_ctr<'s>(
        &'s mut self,
        key: &'a [u8; 32],
        iv: &'a [u8; 16],
        plaintext: &'a [u8],
    ) -> AsyncCryptoResult<'s, Vec<u8>, <CryptoEsp32 as Crypto>::AesCtrError> {
        // CTR does not enc the pt directly,
        // insted it encs successive ctr blocks to gen a keystream,
        // which is then XORed with the input.
        // Since XOR is its own iverse, the same op is used for enc and dec.
        Box::pin(async move {
            let mut msg = plaintext.to_vec();

            // Initial ctr block is derived from iv.
            // Subsequent blocks increment this ctr.
            let mut counter_block = *iv;
            for chunk in msg.chunks_mut(16) {
                let mut keystream = counter_block;
                // aes-256 block encryption
                self.aes.encrypt(&mut keystream, *key);

                // XOR keystream with pt
                for (byte, mask) in chunk.iter_mut().zip(keystream.iter()) {
                    *byte ^= mask;
                }

                // Ctr64LE increments bytes 0..8 as little-endian u64.
                let mut carry = 1u8;
                for byte in &mut counter_block[..8] {
                    let (next, overflow) = byte.overflowing_add(carry);
                    *byte = next;
                    carry = u8::from(overflow);

                    // stop propagating carry
                    if carry == 0 {
                        break;
                    }
                }
            }

            Ok(msg)
        })
    }

    // polynomial multiplication of two elements in GF(2^128)
    // using reduction polynomial: p(x) = x^128 + x^7 + x^2 + x + 1
    fn ghash_mul(x: &mut [u8; 16], h: &[u8; 16]) {
        let mut z = [0u8; 16];
        // representation of the second operand
        let mut v = *h;

        // process from most significant to last significant
        // each set bit contributes current val of v to the product
        for bit in 0..128 {
            // extract current bit
            // if it is set, add v to product
            // bitwise XOR is equivalent to addition in GF(2^128)
            if (x[bit / 8] & (0x80 >> (bit % 8))) != 0 {
                for i in 0..16 {
                    z[i] ^= v[i];
                }
            }

            // multiply v by x in in GF(2^128)
            // corresponds to shifting 128bit value to the right
            let lsb = v[15] & 1;
            for i in (0..16).rev() {
                v[i] >>= 1;

                // propagate the bit shifted
                if i > 0 {
                    v[i] |= (v[i - 1] & 1) << 7;
                }
            }

            // usage of reduction polynomial is determined by lsb
            // if previous lsb was set reduction is necessary
            // the reductions polynomial representation in this particular bit
            // ordering is the constant 0xe1 in most significant byte
            if lsb != 0 {
                v[0] ^= 0xe1;
            }
        }
        // replace first operand with resulting product
        *x = z;
    }

    // incorporates a seq of bytes into current ghash state
    // if the final block is incomplete, it is padded with trailing zeroes
    fn ghash_update(state: &mut [u8; 16], h: &[u8; 16], data: &[u8]) {
        for chunk in data.chunks(16) {
            let mut block = [0u8; 16];
            block[..chunk.len()].copy_from_slice(chunk);

            // add input block to previous state
            // bitwise XOR is equivalent to addition in GF(2^128)
            for i in 0..16 {
                state[i] ^= block[i];
            }

            // multiply updated state by ghash subkey
            Self::ghash_mul(state, h);
        }
    }

    pub fn aes_gcm_enc<'s>(
        &'s mut self,
        key: &'a [u8; 32],
        nonce: &'a [u8; 12],
        aad: &'a [u8],
        plaintext: &'a [u8],
    ) -> AsyncCryptoResult<'s, (Vec<u8>, [u8; 16]), <CryptoEsp32 as Crypto>::AesGcmError> {
        Box::pin(async move {
            // derive ghash subkey: h = aes_k(0^128)
            // this subkey is used for all ghash multiplications used during
            // this GCM op
            let mut h = [0u8; 16];
            self.aes.encrypt(&mut h, *key);

            // iv = nonce || 0x00000001
            // construct initial counter block j0 (iv)
            // for 96bit nonce gcm defines: j0 = nonce || 0^31 || 1
            // nonce occupies first 12 bytes
            // and final four bytes contain big-endian int 1
            let mut iv = [0u8; 16];
            iv[..12].copy_from_slice(nonce);
            iv[15] = 1;

            // CTR encryption starts at inc32(j0)
            let mut counter = iv;
            // copy pt to modify in place
            let mut ct = plaintext.to_vec();

            for chunk in ct.chunks_mut(16) {
                // increment rightmost 32 bits of ctr
                // note that unlike Ctr64LE (above) GCM interprets these four
                // bytes as big-endian
                let n = u32::from_be_bytes([counter[12], counter[13], counter[14], counter[15]]).wrapping_add(1);

                counter[12..16].copy_from_slice(&n.to_be_bytes());

                // gen keystrem block: s_i = aes_k(inc32(j0))
                let mut keystream = counter;
                self.aes.encrypt(&mut keystream, *key);

                // enc by XORing the pt with keystream
                // same op is used for dec
                for (byte, mask) in chunk.iter_mut().zip(keystream.iter()) {
                    *byte ^= mask;
                }
            }

            // calc ghash authentication val defined as:
            // (aad || pad || ct || pad || lengths)
            let mut s = [0u8; 16];
            Self::ghash_update(&mut s, &h, aad);
            Self::ghash_update(&mut s, &h, &ct);

            // encode lengths of aad and ct in big-endian bits
            // L = [aad.len()_u64 || ct.len()_u64]
            let mut lengths = [0u8; 16];
            let aad_bitlen = (aad.len() as u64) * 8;
            let ct_bitlen = (ct.len() as u64) * 8;
            lengths[..8].copy_from_slice(&aad_bitlen.to_be_bytes());
            lengths[8..].copy_from_slice(&ct_bitlen.to_be_bytes());

            // incorporate length block into ghash state
            for i in 0..16 {
                s[i] ^= lengths[i];
            }
            Self::ghash_mul(&mut s, &h);

            // tag = aes_k(iv) xor ghash(aad, ct)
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
    ) -> AsyncCryptoResult<'s, Vec<u8>, <CryptoEsp32 as Crypto>::AesGcmError> {
        Box::pin(async move {
            // identical setup to enc
            let mut h = [0u8; 16];
            self.aes.encrypt(&mut h, *key);

            // original counter block is required to calc expected auth tag
            let mut iv = [0u8; 16];
            iv[..12].copy_from_slice(nonce);
            iv[15] = 1;

            let mut s = [0u8; 16];

            Self::ghash_update(&mut s, &h, aad);
            Self::ghash_update(&mut s, &h, ct);

            // identical setup to enc
            let mut lengths = [0u8; 16];

            let aad_bitlen = (aad.len() as u64) * 8;
            let ct_bitlen = (ct.len() as u64) * 8;
            lengths[..8].copy_from_slice(&aad_bitlen.to_be_bytes());
            lengths[8..].copy_from_slice(&ct_bitlen.to_be_bytes());

            // incorporate lengths into ghash
            for i in 0..16 {
                s[i] ^= lengths[i];
            }
            Self::ghash_mul(&mut s, &h);

            // reconstruct expected auth tag
            let mut actual_tag = iv;
            self.aes.encrypt(&mut actual_tag, *key);

            for i in 0..16 {
                actual_tag[i] ^= s[i];
            }

            // attempt const time comparison
            let mut diff = 0u8;
            for i in 0..16 {
                // XOR to identify difference, then
                // OR to accumulate differences into single byte
                // if no differences: diff == 0
                diff |= actual_tag[i] ^ tag[i];
            }

            // reject unauthenticated ct before decryption
            if diff != 0 {
                return Err(AesGcmError::AuthenticationFailed);
            }

            // symmetric to enc
            let mut pt = ct.to_vec();
            let mut counter = iv;

            for chunk in pt.chunks_mut(16) {
                let n = u32::from_be_bytes([counter[12], counter[13], counter[14], counter[15]]).wrapping_add(1);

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
