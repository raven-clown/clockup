use std::fmt;

use crate::varint;

pub const MAX_UDP: usize = 1024;
pub const MAX_OUT: usize = MAX_UDP + varint::MAX_LEN;

const TYPE_PING: u8 = 1;
const TYPE_OPUS: u8 = 4;
const OPUS_SIZE_MASK: u64 = 0x1FFF;
const OPUS_LAST_FRAME: u64 = 0x2000;
const POSITION_LEN: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Packet<'a> {
    Ping { timestamp: u64 },
    Voice(ClientVoice<'a>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClientVoice<'a> {
    pub target: u8,
    pub sequence: u64,
    pub frame: &'a [u8],
    pub last: bool,
    pub position: Option<[f32; 3]>,
    body: &'a [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceError {
    Empty,
    TooLarge { len: usize },
    Truncated,
    BadVarint,
    Unsupported { kind: u8 },
}

impl fmt::Display for VoiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VoiceError::Empty => f.write_str("empty UDP packet"),
            VoiceError::TooLarge { len } => {
                write!(f, "UDP packet of {len} bytes is over {MAX_UDP}")
            }
            VoiceError::Truncated => f.write_str("UDP packet ends early"),
            VoiceError::BadVarint => f.write_str("UDP packet has a bad varint"),
            VoiceError::Unsupported { kind } => {
                write!(f, "UDP packet type {kind} is not Opus or ping")
            }
        }
    }
}

impl std::error::Error for VoiceError {}

impl From<varint::VarintError> for VoiceError {
    fn from(e: varint::VarintError) -> Self {
        match e {
            varint::VarintError::Truncated => VoiceError::Truncated,
            varint::VarintError::Invalid => VoiceError::BadVarint,
        }
    }
}

pub fn parse_client(packet: &[u8]) -> Result<Packet<'_>, VoiceError> {
    if packet.len() > MAX_UDP {
        return Err(VoiceError::TooLarge { len: packet.len() });
    }
    let (&header, body) = packet.split_first().ok_or(VoiceError::Empty)?;
    match header >> 5 {
        TYPE_PING => {
            let (timestamp, _) = varint::decode(body)?;
            Ok(Packet::Ping { timestamp })
        }
        TYPE_OPUS => parse_opus(header & 0x1F, body).map(Packet::Voice),
        kind => Err(VoiceError::Unsupported { kind }),
    }
}

fn parse_opus(target: u8, body: &[u8]) -> Result<ClientVoice<'_>, VoiceError> {
    let (sequence, used) = varint::decode(body)?;
    let rest = &body[used..];
    let (opus_header, used) = varint::decode(rest)?;
    let rest = &rest[used..];

    let size = (opus_header & OPUS_SIZE_MASK) as usize;
    let frame = rest.get(..size).ok_or(VoiceError::Truncated)?;
    let tail = &rest[size..];

    Ok(ClientVoice {
        target,
        sequence,
        frame,
        last: opus_header & OPUS_LAST_FRAME != 0,
        position: read_position(tail),
        body,
    })
}

fn read_position(tail: &[u8]) -> Option<[f32; 3]> {
    let bytes = tail.first_chunk::<POSITION_LEN>()?;
    let at = |i: usize| f32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    Some([at(0), at(4), at(8)])
}

// the server copy is the client body with the sender's session put in front,
// so nothing after the header gets decoded again on the way out
pub fn write_server_voice(
    voice: &ClientVoice<'_>,
    flag: u8,
    session: u32,
    out: &mut [u8; MAX_OUT],
) -> usize {
    out[0] = TYPE_OPUS << 5 | (flag & 0x1F);
    let mut session_bytes = [0u8; varint::MAX_LEN];
    let used = varint::encode(u64::from(session), &mut session_bytes);
    out[1..1 + used].copy_from_slice(&session_bytes[..used]);
    let start = 1 + used;
    let end = start + voice.body.len();
    out[start..end].copy_from_slice(voice.body);
    end
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opus_packet(
        target: u8,
        seq: u64,
        frame: &[u8],
        last: bool,
        pos: Option<[f32; 3]>,
    ) -> Vec<u8> {
        let mut out = vec![TYPE_OPUS << 5 | target];
        let mut buf = [0u8; varint::MAX_LEN];
        let n = varint::encode(seq, &mut buf);
        out.extend_from_slice(&buf[..n]);
        let header = frame.len() as u64 | if last { OPUS_LAST_FRAME } else { 0 };
        let n = varint::encode(header, &mut buf);
        out.extend_from_slice(&buf[..n]);
        out.extend_from_slice(frame);
        if let Some(p) = pos {
            for v in p {
                out.extend_from_slice(&v.to_be_bytes());
            }
        }
        out
    }

    #[test]
    fn parses_opus_with_position() {
        let frame = [7u8; 60];
        let packet = opus_packet(1, 300, &frame, false, Some([425.1, -979.3, 30.7]));
        let Packet::Voice(v) = parse_client(&packet).unwrap() else {
            panic!("not voice");
        };
        assert_eq!(v.target, 1);
        assert_eq!(v.sequence, 300);
        assert_eq!(v.frame, &frame[..]);
        assert!(!v.last);
        assert_eq!(v.position, Some([425.1, -979.3, 30.7]));
    }

    #[test]
    fn parses_last_frame_without_position() {
        let packet = opus_packet(0, 1, &[], true, None);
        let Packet::Voice(v) = parse_client(&packet).unwrap() else {
            panic!("not voice");
        };
        assert!(v.last);
        assert!(v.frame.is_empty());
        assert_eq!(v.position, None);
    }

    #[test]
    fn partial_position_is_ignored() {
        let mut packet = opus_packet(0, 1, &[1, 2, 3], false, None);
        packet.extend_from_slice(&[0, 0, 0]);
        let Packet::Voice(v) = parse_client(&packet).unwrap() else {
            panic!("not voice");
        };
        assert_eq!(v.position, None);
    }

    #[test]
    fn ping_returns_its_timestamp() {
        let mut packet = vec![TYPE_PING << 5];
        let mut buf = [0u8; varint::MAX_LEN];
        let n = varint::encode(123_456_789, &mut buf);
        packet.extend_from_slice(&buf[..n]);
        assert_eq!(
            parse_client(&packet),
            Ok(Packet::Ping {
                timestamp: 123_456_789
            })
        );
    }

    #[test]
    fn bad_packets_are_errors_not_panics() {
        assert_eq!(parse_client(&[]), Err(VoiceError::Empty));
        assert_eq!(
            parse_client(&[0; MAX_UDP + 1]),
            Err(VoiceError::TooLarge { len: MAX_UDP + 1 })
        );
        assert_eq!(
            parse_client(&[2 << 5, 0]),
            Err(VoiceError::Unsupported { kind: 2 })
        );
        assert_eq!(parse_client(&[TYPE_OPUS << 5]), Err(VoiceError::Truncated));
        assert_eq!(
            parse_client(&[TYPE_OPUS << 5, 0, 10, 1, 2]),
            Err(VoiceError::Truncated)
        );
        assert_eq!(parse_client(&[TYPE_PING << 5]), Err(VoiceError::Truncated));
    }

    #[test]
    fn random_input_never_panics() {
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut buf = [0u8; 64];
        for _ in 0..20_000 {
            for b in buf.iter_mut() {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                *b = state as u8;
            }
            let len = (state % 65) as usize;
            let _ = parse_client(&buf[..len]);
        }
    }

    #[test]
    fn server_copy_puts_session_in_front_of_the_client_body() {
        let packet = opus_packet(1, 42, &[9; 20], false, Some([1.0, 2.0, 3.0]));
        let Packet::Voice(v) = parse_client(&packet).unwrap() else {
            panic!("not voice");
        };
        let mut out = [0u8; MAX_OUT];
        let n = write_server_voice(&v, 2, 184, &mut out);
        assert_eq!(out[0], TYPE_OPUS << 5 | 2);
        assert_eq!(varint::decode(&out[1..n]), Ok((184, 2)));
        assert_eq!(&out[3..n], &packet[1..]);
    }

    #[test]
    fn server_copy_fits_the_largest_client_packet() {
        let frame = vec![0u8; MAX_UDP - 1 - 1 - 2 - POSITION_LEN];
        let packet = opus_packet(0, 1, &frame, false, Some([0.0; 3]));
        assert_eq!(packet.len(), MAX_UDP);
        let Packet::Voice(v) = parse_client(&packet).unwrap() else {
            panic!("not voice");
        };
        let mut out = [0u8; MAX_OUT];
        let n = write_server_voice(&v, 0, u32::MAX, &mut out);
        assert_eq!(n, MAX_UDP + 5);
    }
}
