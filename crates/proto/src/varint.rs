// Mumble's own varint from PacketDataStream, not the protobuf one.
// Negative values only show up as the inverted forms (0xF8 and 0xFC prefixes).

pub const MAX_LEN: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarintError {
    Truncated,
    Invalid,
}

pub fn decode(bytes: &[u8]) -> Result<(u64, usize), VarintError> {
    let (&first, rest) = bytes.split_first().ok_or(VarintError::Truncated)?;
    if first & 0xF8 == 0xF8 {
        return decode_negative(first, rest);
    }
    decode_positive(first, rest)
}

fn decode_positive(first: u8, rest: &[u8]) -> Result<(u64, usize), VarintError> {
    let v = u64::from(first);
    let (value, extra) = if first & 0x80 == 0x00 {
        (v & 0x7F, 0)
    } else if first & 0xC0 == 0x80 {
        ((v & 0x3F) << 8 | be(rest, 1)?, 1)
    } else if first & 0xE0 == 0xC0 {
        ((v & 0x1F) << 16 | be(rest, 2)?, 2)
    } else if first & 0xF0 == 0xE0 {
        ((v & 0x0F) << 24 | be(rest, 3)?, 3)
    } else {
        match first & 0xFC {
            0xF0 => (be(rest, 4)?, 4),
            0xF4 => (be(rest, 8)?, 8),
            _ => return Err(VarintError::Invalid),
        }
    };
    Ok((value, 1 + extra))
}

fn decode_negative(first: u8, rest: &[u8]) -> Result<(u64, usize), VarintError> {
    if first & 0xFC == 0xFC {
        return Ok((!u64::from(first & 0x03), 1));
    }
    let (&inner, tail) = rest.split_first().ok_or(VarintError::Truncated)?;
    // the encoder never nests a negative inside a negative, so neither do we
    if inner & 0xF8 == 0xF8 {
        return Err(VarintError::Invalid);
    }
    let (value, used) = decode_positive(inner, tail)?;
    Ok((!value, 1 + used))
}

fn be(bytes: &[u8], n: usize) -> Result<u64, VarintError> {
    let chunk = bytes.get(..n).ok_or(VarintError::Truncated)?;
    Ok(chunk.iter().fold(0u64, |acc, b| acc << 8 | u64::from(*b)))
}

pub fn encode(value: u64, out: &mut [u8; MAX_LEN]) -> usize {
    let mut at = 0;
    let mut i = value;
    if i & 0x8000_0000_0000_0000 != 0 && !i < 0x1_0000_0000 {
        i = !i;
        if i <= 0x3 {
            out[0] = 0xFC | i as u8;
            return 1;
        }
        out[0] = 0xF8;
        at = 1;
    }
    let (prefix, width): (u8, usize) = if i < 0x80 {
        (0, 1)
    } else if i < 0x4000 {
        (0x80, 2)
    } else if i < 0x20_0000 {
        (0xC0, 3)
    } else if i < 0x1000_0000 {
        (0xE0, 4)
    } else if i < 0x1_0000_0000 {
        out[at] = 0xF0;
        put(&mut out[at + 1..], i, 4);
        return at + 5;
    } else {
        out[at] = 0xF4;
        put(&mut out[at + 1..], i, 8);
        return at + 9;
    };
    put(&mut out[at..], i, width);
    out[at] |= prefix;
    at + width
}

fn put(out: &mut [u8], value: u64, width: usize) {
    for (k, slot) in out.iter_mut().take(width).enumerate() {
        *slot = (value >> (8 * (width - 1 - k))) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enc(value: u64) -> Vec<u8> {
        let mut buf = [0u8; MAX_LEN];
        let n = encode(value, &mut buf);
        buf[..n].to_vec()
    }

    #[test]
    fn known_encodings_match_mumble() {
        assert_eq!(enc(0), [0x00]);
        assert_eq!(enc(0x7F), [0x7F]);
        assert_eq!(enc(0x80), [0x80, 0x80]);
        assert_eq!(enc(0x3FFF), [0xBF, 0xFF]);
        assert_eq!(enc(0x4000), [0xC0, 0x40, 0x00]);
        assert_eq!(enc(0x1F_FFFF), [0xDF, 0xFF, 0xFF]);
        assert_eq!(enc(0x20_0000), [0xE0, 0x20, 0x00, 0x00]);
        assert_eq!(enc(0x0FFF_FFFF), [0xEF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(enc(0x1000_0000), [0xF0, 0x10, 0x00, 0x00, 0x00]);
        assert_eq!(enc(0xFFFF_FFFF), [0xF0, 0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(enc(0x1_0000_0000), [0xF4, 0, 0, 0, 1, 0, 0, 0, 0]);
        assert_eq!(enc(!0), [0xFC]);
        assert_eq!(enc(!3), [0xFF]);
        assert_eq!(enc(!4), [0xF8, 0x04]);
    }

    #[test]
    fn round_trips_across_every_width() {
        let samples = [
            0u64,
            1,
            0x7F,
            0x80,
            0x3FFF,
            0x4000,
            0x1F_FFFF,
            0x20_0000,
            0x0FFF_FFFF,
            0x1000_0000,
            0xFFFF_FFFF,
            0x1_0000_0000,
            u64::MAX >> 1,
            !0,
            !3,
            !4,
            !0xFFFF,
            !0xFFFF_FFFE,
        ];
        for value in samples {
            let bytes = enc(value);
            assert_eq!(decode(&bytes), Ok((value, bytes.len())), "{value:#x}");
        }
    }

    #[test]
    fn decode_reads_only_its_own_bytes() {
        assert_eq!(decode(&[0x80, 0x80, 0xAA, 0xBB]), Ok((0x80, 2)));
    }

    #[test]
    fn truncated_input_is_an_error_not_a_panic() {
        for bytes in [
            &[][..],
            &[0x80],
            &[0xC0, 0x00],
            &[0xE0, 0, 0],
            &[0xF0, 0, 0, 0],
            &[0xF4, 0, 0, 0, 0, 0, 0, 0],
            &[0xF8],
            &[0xF8, 0x80],
        ] {
            assert_eq!(decode(bytes), Err(VarintError::Truncated), "{bytes:02x?}");
        }
    }

    #[test]
    fn nested_negative_is_invalid() {
        assert_eq!(decode(&[0xF8, 0xF8, 0x01]), Err(VarintError::Invalid));
        assert_eq!(decode(&[0xF8, 0xFC]), Err(VarintError::Invalid));
    }

    #[test]
    fn every_first_byte_is_handled() {
        let mut buf = [0u8; 12];
        for first in 0..=255u8 {
            buf[0] = first;
            let _ = decode(&buf);
        }
    }
}
