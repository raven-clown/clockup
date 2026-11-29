// OCB2-AES128 as Mumble's CryptStateOCB2 does it, including the XEX* counter
// measures from https://eprint.iacr.org/2019/311. Clients only talk to us if
// this matches them bit for bit, so it follows that code closely.

use std::fmt;

use aes::Aes128;
use aes::cipher::{Array, BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};

pub const KEY_LEN: usize = 16;
pub const BLOCK: usize = 16;
pub const OVERHEAD: usize = 4;

type Block = [u8; BLOCK];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CryptStats {
    pub good: u32,
    pub late: u32,
    pub lost: u32,
    pub resync: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CryptError {
    Short,
    BufferTooSmall,
    Repeat,
    OutOfWindow,
    BadTag,
}

impl fmt::Display for CryptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            CryptError::Short => "packet is shorter than the crypt header",
            CryptError::BufferTooSmall => "output buffer is too small",
            CryptError::Repeat => "packet was already seen",
            CryptError::OutOfWindow => "packet nonce is too far from the expected one",
            CryptError::BadTag => "packet failed authentication",
        })
    }
}

impl std::error::Error for CryptError {}

pub struct CryptState {
    cipher: Aes128,
    key: Block,
    encrypt_iv: Block,
    decrypt_iv: Block,
    history: [u8; 256],
    pub stats: CryptStats,
}

impl fmt::Debug for CryptState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CryptState")
            .field("key", &"hidden")
            .field("stats", &self.stats)
            .finish_non_exhaustive()
    }
}

impl CryptState {
    pub fn new(key: Block, encrypt_iv: Block, decrypt_iv: Block) -> Self {
        Self {
            cipher: Aes128::new(&Array::from(key)),
            key,
            encrypt_iv,
            decrypt_iv,
            history: [0; 256],
            stats: CryptStats::default(),
        }
    }

    pub fn key(&self) -> Block {
        self.key
    }

    pub fn encrypt_iv(&self) -> Block {
        self.encrypt_iv
    }

    pub fn decrypt_iv(&self) -> Block {
        self.decrypt_iv
    }

    pub fn set_decrypt_iv(&mut self, iv: Block) {
        self.decrypt_iv = iv;
        self.stats.resync = self.stats.resync.saturating_add(1);
    }

    pub fn encrypt(&mut self, plain: &[u8], out: &mut [u8]) -> Result<usize, CryptError> {
        let total = plain.len() + OVERHEAD;
        let out = out.get_mut(..total).ok_or(CryptError::BufferTooSmall)?;
        carry_from(&mut self.encrypt_iv, 0);
        let nonce = self.encrypt_iv;
        let tag = self.ocb_encrypt(plain, &mut out[OVERHEAD..], &nonce);
        out[0] = nonce[0];
        out[1..OVERHEAD].copy_from_slice(&tag[..3]);
        Ok(total)
    }

    pub fn decrypt(&mut self, packet: &[u8], out: &mut [u8]) -> Result<usize, CryptError> {
        if packet.len() < OVERHEAD {
            return Err(CryptError::Short);
        }
        let plain_len = packet.len() - OVERHEAD;
        let out = out.get_mut(..plain_len).ok_or(CryptError::BufferTooSmall)?;

        let saved = self.decrypt_iv;
        let ivbyte = packet[0];
        let current = self.decrypt_iv[0];
        let mut restore = false;
        let mut late = false;
        let mut lost: i32 = 0;

        if current.wrapping_add(1) == ivbyte {
            self.decrypt_iv[0] = ivbyte;
            if ivbyte < current {
                carry_from(&mut self.decrypt_iv, 1);
            }
        } else {
            let mut diff = i32::from(ivbyte) - i32::from(current);
            if diff > 128 {
                diff -= 256;
            } else if diff < -128 {
                diff += 256;
            }

            let recent = (-29..0).contains(&diff);
            if ivbyte < current && recent {
                late = true;
                lost = -1;
                self.decrypt_iv[0] = ivbyte;
                restore = true;
            } else if ivbyte > current && recent {
                late = true;
                lost = -1;
                self.decrypt_iv[0] = ivbyte;
                borrow_from(&mut self.decrypt_iv, 1);
                restore = true;
            } else if ivbyte > current && diff > 0 {
                lost = i32::from(ivbyte) - i32::from(current) - 1;
                self.decrypt_iv[0] = ivbyte;
            } else if ivbyte < current && diff > 0 {
                lost = 256 - i32::from(current) + i32::from(ivbyte) - 1;
                self.decrypt_iv[0] = ivbyte;
                carry_from(&mut self.decrypt_iv, 1);
            } else {
                return Err(CryptError::OutOfWindow);
            }

            if self.history[usize::from(self.decrypt_iv[0])] == self.decrypt_iv[1] {
                self.decrypt_iv = saved;
                return Err(CryptError::Repeat);
            }
        }

        let nonce = self.decrypt_iv;
        let (tag, clean) = self.ocb_decrypt(&packet[OVERHEAD..], out, &nonce);
        if !clean || tag[..3] != packet[1..OVERHEAD] {
            self.decrypt_iv = saved;
            return Err(CryptError::BadTag);
        }

        self.history[usize::from(self.decrypt_iv[0])] = self.decrypt_iv[1];
        if restore {
            self.decrypt_iv = saved;
        }

        self.stats.good = self.stats.good.saturating_add(1);
        if late {
            self.stats.late = self.stats.late.saturating_add(1);
        }
        self.stats.lost = if lost >= 0 {
            self.stats.lost.saturating_add(lost.unsigned_abs())
        } else {
            self.stats.lost.saturating_sub(lost.unsigned_abs())
        };
        Ok(plain_len)
    }

    fn aes_encrypt(&self, block: Block) -> Block {
        let mut b = Array::from(block);
        self.cipher.encrypt_block(&mut b);
        b.into()
    }

    fn aes_decrypt(&self, block: Block) -> Block {
        let mut b = Array::from(block);
        self.cipher.decrypt_block(&mut b);
        b.into()
    }

    fn ocb_encrypt(&self, plain: &[u8], out: &mut [u8], nonce: &Block) -> Block {
        let mut delta = u128::from_be_bytes(self.aes_encrypt(*nonce));
        let mut checksum = 0u128;
        let mut at = 0;
        let mut left = plain.len();

        while left > BLOCK {
            let chunk = block_at(plain, at);
            // the attack needs the second to last block to be all zero but the last byte,
            // and digital silence makes those, so flip a bit instead of refusing
            let flip = left - BLOCK <= BLOCK && chunk[..BLOCK - 1].iter().all(|b| *b == 0);
            let p = u128::from_be_bytes(chunk);
            delta = s2(delta);
            let mut t = delta ^ p;
            if flip {
                t ^= FIRST_BYTE_LOW_BIT;
            }
            let c = u128::from_be_bytes(self.aes_encrypt(t.to_be_bytes())) ^ delta;
            out[at..at + BLOCK].copy_from_slice(&c.to_be_bytes());
            checksum ^= p;
            if flip {
                checksum ^= FIRST_BYTE_LOW_BIT;
            }
            left -= BLOCK;
            at += BLOCK;
        }

        delta = s2(delta);
        let pad = self.aes_encrypt((delta ^ bit_len(left)).to_be_bytes());
        let mut last = pad;
        last[..left].copy_from_slice(&plain[at..at + left]);
        checksum ^= u128::from_be_bytes(last);
        for ((o, l), p) in out[at..at + left].iter_mut().zip(&last).zip(&pad) {
            *o = l ^ p;
        }

        delta = s3(delta);
        self.aes_encrypt((delta ^ checksum).to_be_bytes())
    }

    fn ocb_decrypt(&self, crypted: &[u8], out: &mut [u8], nonce: &Block) -> (Block, bool) {
        let mut delta = u128::from_be_bytes(self.aes_encrypt(*nonce));
        let mut checksum = 0u128;
        let mut at = 0;
        let mut left = crypted.len();

        while left > BLOCK {
            delta = s2(delta);
            let c = u128::from_be_bytes(block_at(crypted, at));
            let p = u128::from_be_bytes(self.aes_decrypt((delta ^ c).to_be_bytes())) ^ delta;
            out[at..at + BLOCK].copy_from_slice(&p.to_be_bytes());
            checksum ^= p;
            left -= BLOCK;
            at += BLOCK;
        }

        delta = s2(delta);
        let pad = self.aes_encrypt((delta ^ bit_len(left)).to_be_bytes());
        let mut last = [0u8; BLOCK];
        last[..left].copy_from_slice(&crypted[at..at + left]);
        for (b, p) in last.iter_mut().zip(pad) {
            *b ^= p;
        }
        checksum ^= u128::from_be_bytes(last);
        out[at..at + left].copy_from_slice(&last[..left]);

        // an attack makes the last block decrypt to delta with only the length byte different
        let clean = last[..BLOCK - 1] != delta.to_be_bytes()[..BLOCK - 1];

        delta = s3(delta);
        (self.aes_encrypt((delta ^ checksum).to_be_bytes()), clean)
    }
}

const FIRST_BYTE_LOW_BIT: u128 = 1 << 120;

fn s2(x: u128) -> u128 {
    (x << 1) ^ if x >> 127 == 1 { 0x87 } else { 0 }
}

fn s3(x: u128) -> u128 {
    x ^ s2(x)
}

fn bit_len(len: usize) -> u128 {
    (len as u128) * 8
}

fn block_at(bytes: &[u8], at: usize) -> Block {
    let mut b = [0u8; BLOCK];
    b.copy_from_slice(&bytes[at..at + BLOCK]);
    b
}

fn carry_from(iv: &mut Block, start: usize) {
    for byte in iv.iter_mut().skip(start) {
        *byte = byte.wrapping_add(1);
        if *byte != 0 {
            break;
        }
    }
}

fn borrow_from(iv: &mut Block, start: usize) {
    for byte in iv.iter_mut().skip(start) {
        let was = *byte;
        *byte = was.wrapping_sub(1);
        if was != 0 {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEQ: Block = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E,
        0x0F,
    ];

    fn pair() -> (CryptState, CryptState) {
        let key = [0x42; 16];
        let server_iv = [0x10; 16];
        let client_iv = [0xF0; 16];
        (
            CryptState::new(key, server_iv, client_iv),
            CryptState::new(key, client_iv, server_iv),
        )
    }

    fn seal(cs: &mut CryptState, plain: &[u8]) -> Vec<u8> {
        let mut out = vec![0u8; plain.len() + OVERHEAD];
        let n = cs.encrypt(plain, &mut out).unwrap();
        out.truncate(n);
        out
    }

    fn open(cs: &mut CryptState, packet: &[u8]) -> Result<Vec<u8>, CryptError> {
        let mut out = vec![0u8; packet.len()];
        let n = cs.decrypt(packet, &mut out)?;
        out.truncate(n);
        Ok(out)
    }

    #[test]
    fn matches_the_ocb2_test_vectors_mumble_uses() {
        let cs = CryptState::new(SEQ, SEQ, SEQ);

        let tag = cs.ocb_encrypt(&[], &mut [], &SEQ);
        assert_eq!(
            tag,
            [
                0xBF, 0x31, 0x08, 0x13, 0x07, 0x73, 0xAD, 0x5E, 0xC7, 0x0E, 0xC6, 0x9E, 0x78, 0x75,
                0xA7, 0xB0
            ]
        );

        let source: Vec<u8> = (0..40).collect();
        let mut crypted = [0u8; 40];
        let tag = cs.ocb_encrypt(&source, &mut crypted, &SEQ);
        assert_eq!(
            crypted,
            [
                0xF7, 0x5D, 0x6B, 0xC8, 0xB4, 0xDC, 0x8D, 0x66, 0xB8, 0x36, 0xA2, 0xB0, 0x8B, 0x32,
                0xA6, 0x36, 0x9F, 0x1C, 0xD3, 0xC5, 0x22, 0x8D, 0x79, 0xFD, 0x6C, 0x26, 0x7F, 0x5F,
                0x6A, 0xA7, 0xB2, 0x31, 0xC7, 0xDF, 0xB9, 0xD5, 0x99, 0x51, 0xAE, 0x9C
            ]
        );
        assert_eq!(
            tag,
            [
                0x9D, 0xB0, 0xCD, 0xF8, 0x80, 0xF7, 0x3E, 0x3E, 0x10, 0xD4, 0xEB, 0x32, 0x17, 0xB2,
                0x22, 0x50
            ]
        );

        let mut plain = [0u8; 40];
        let (tag2, clean) = cs.ocb_decrypt(&crypted, &mut plain, &SEQ);
        assert!(clean);
        assert_eq!(tag2, tag);
        assert_eq!(plain.to_vec(), source);
    }

    #[test]
    fn client_and_server_round_trip_every_length() {
        let (mut server, mut client) = pair();
        for len in 0..=200usize {
            let plain: Vec<u8> = (0..len).map(|i| (i * 7 + len) as u8).collect();
            let up = seal(&mut client, &plain);
            assert_eq!(open(&mut server, &up).unwrap(), plain, "up {len}");
            let down = seal(&mut server, &plain);
            assert_eq!(open(&mut client, &down).unwrap(), plain, "down {len}");
        }
        assert_eq!(server.stats.good, 201);
        assert_eq!(server.stats.lost, 0);
    }

    #[test]
    fn nonce_wraps_cleanly_over_many_packets() {
        let (mut server, mut client) = pair();
        for i in 0..1000u32 {
            let packet = seal(&mut client, &i.to_be_bytes());
            assert_eq!(open(&mut server, &packet).unwrap(), i.to_be_bytes());
        }
        assert_eq!(server.stats.good, 1000);
    }

    #[test]
    fn replays_are_rejected() {
        let (mut server, mut client) = pair();
        let a = seal(&mut client, b"one");
        let b = seal(&mut client, b"two");
        let c = seal(&mut client, b"three");
        open(&mut server, &a).unwrap();
        open(&mut server, &c).unwrap();
        open(&mut server, &b).unwrap();
        assert!(open(&mut server, &a).is_err());
        assert!(open(&mut server, &b).is_err());
        assert!(open(&mut server, &c).is_err());
    }

    #[test]
    fn counts_lost_and_late_packets() {
        let (mut server, mut client) = pair();
        let packets: Vec<Vec<u8>> = (0..6u8).map(|i| seal(&mut client, &[i])).collect();
        open(&mut server, &packets[0]).unwrap();
        open(&mut server, &packets[3]).unwrap();
        assert_eq!(server.stats.lost, 2);
        open(&mut server, &packets[1]).unwrap();
        assert_eq!(server.stats.late, 1);
        assert_eq!(server.stats.lost, 1);
        open(&mut server, &packets[4]).unwrap();
        open(&mut server, &packets[5]).unwrap();
        assert_eq!(server.stats.good, 5);
    }

    #[test]
    fn late_packets_across_a_wrap_still_decrypt() {
        let (mut server, mut client) = pair();
        let packets: Vec<Vec<u8>> = (0..600u32)
            .map(|i| seal(&mut client, &i.to_be_bytes()))
            .collect();
        for (i, p) in packets.iter().enumerate() {
            if i % 50 == 49 {
                continue;
            }
            open(&mut server, p).unwrap();
            if i % 50 == 0 && i > 0 {
                open(&mut server, &packets[i - 1]).unwrap();
            }
        }
        assert!(server.stats.late > 0);
    }

    #[test]
    fn tampering_fails_and_keeps_the_stream_alive() {
        let (mut server, mut client) = pair();
        let mut bad = seal(&mut client, b"hello voice");
        let last = bad.len() - 1;
        bad[last] ^= 0x01;
        assert_eq!(open(&mut server, &bad), Err(CryptError::BadTag));
        let good = seal(&mut client, b"next");
        assert_eq!(open(&mut server, &good).unwrap(), b"next");
    }

    #[test]
    fn silence_shaped_blocks_get_a_bit_flipped_not_refused() {
        let (mut server, mut client) = pair();
        let mut plain = vec![0u8; 32];
        plain[15] = 0x20;
        let packet = seal(&mut client, &plain);
        let back = open(&mut server, &packet).unwrap();
        assert_eq!(back[0], 1);
        assert_eq!(&back[1..], &plain[1..]);
    }

    #[test]
    fn far_off_nonces_and_short_packets_are_errors() {
        let (mut server, mut client) = pair();
        let mut packet = seal(&mut client, b"x");
        packet[0] = packet[0].wrapping_add(128);
        assert!(open(&mut server, &packet).is_err());
        assert_eq!(open(&mut server, &[1, 2, 3]), Err(CryptError::Short));
        let mut tiny = [0u8; 2];
        assert_eq!(
            client.encrypt(b"abc", &mut tiny),
            Err(CryptError::BufferTooSmall)
        );
    }

    #[test]
    fn resync_swaps_the_decrypt_nonce() {
        let (mut server, _) = pair();
        server.set_decrypt_iv([9; 16]);
        assert_eq!(server.decrypt_iv(), [9; 16]);
        assert_eq!(server.stats.resync, 1);
    }

    #[test]
    fn debug_never_shows_the_key() {
        let (server, _) = pair();
        let text = format!("{server:?}");
        assert!(text.contains("hidden"));
        assert!(!text.contains("66"));
    }
}
