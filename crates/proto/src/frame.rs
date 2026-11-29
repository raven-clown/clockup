use std::fmt;

pub const HEADER_LEN: usize = 6;

// FiveM never sends big blobs like avatars, so a small cap keeps a bad client from holding memory
pub const MAX_PAYLOAD: u32 = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum MessageKind {
    Version = 0,
    UdpTunnel = 1,
    Authenticate = 2,
    Ping = 3,
    Reject = 4,
    ServerSync = 5,
    ChannelRemove = 6,
    ChannelState = 7,
    UserRemove = 8,
    UserState = 9,
    BanList = 10,
    TextMessage = 11,
    PermissionDenied = 12,
    Acl = 13,
    QueryUsers = 14,
    CryptSetup = 15,
    ContextActionModify = 16,
    ContextAction = 17,
    UserList = 18,
    VoiceTarget = 19,
    PermissionQuery = 20,
    CodecVersion = 21,
    UserStats = 22,
    RequestBlob = 23,
    ServerConfig = 24,
    SuggestConfig = 25,
    PluginDataTransmission = 26,
}

impl MessageKind {
    pub const ALL: [MessageKind; 27] = [
        MessageKind::Version,
        MessageKind::UdpTunnel,
        MessageKind::Authenticate,
        MessageKind::Ping,
        MessageKind::Reject,
        MessageKind::ServerSync,
        MessageKind::ChannelRemove,
        MessageKind::ChannelState,
        MessageKind::UserRemove,
        MessageKind::UserState,
        MessageKind::BanList,
        MessageKind::TextMessage,
        MessageKind::PermissionDenied,
        MessageKind::Acl,
        MessageKind::QueryUsers,
        MessageKind::CryptSetup,
        MessageKind::ContextActionModify,
        MessageKind::ContextAction,
        MessageKind::UserList,
        MessageKind::VoiceTarget,
        MessageKind::PermissionQuery,
        MessageKind::CodecVersion,
        MessageKind::UserStats,
        MessageKind::RequestBlob,
        MessageKind::ServerConfig,
        MessageKind::SuggestConfig,
        MessageKind::PluginDataTransmission,
    ];

    pub fn from_u16(value: u16) -> Option<MessageKind> {
        MessageKind::ALL.get(usize::from(value)).copied()
    }

    pub const fn as_u16(self) -> u16 {
        self as u16
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub kind: u16,
    pub len: u32,
}

impl Header {
    pub fn kind(self) -> Option<MessageKind> {
        MessageKind::from_u16(self.kind)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    Short { have: usize },
    TooLarge { len: u64 },
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Short { have } => {
                write!(f, "frame header needs {HEADER_LEN} bytes, got {have}")
            }
            FrameError::TooLarge { len } => {
                write!(
                    f,
                    "frame of {len} bytes is over the {MAX_PAYLOAD} byte limit"
                )
            }
        }
    }
}

impl std::error::Error for FrameError {}

pub fn read_header(bytes: &[u8]) -> Result<Header, FrameError> {
    let Some(head) = bytes.first_chunk::<HEADER_LEN>() else {
        return Err(FrameError::Short { have: bytes.len() });
    };
    let kind = u16::from_be_bytes([head[0], head[1]]);
    let len = u32::from_be_bytes([head[2], head[3], head[4], head[5]]);
    if len > MAX_PAYLOAD {
        return Err(FrameError::TooLarge {
            len: u64::from(len),
        });
    }
    Ok(Header { kind, len })
}

pub fn write_header(kind: MessageKind, len: usize) -> Result<[u8; HEADER_LEN], FrameError> {
    let len32 = match u32::try_from(len) {
        Ok(n) if n <= MAX_PAYLOAD => n,
        _ => return Err(FrameError::TooLarge { len: len as u64 }),
    };
    let mut out = [0u8; HEADER_LEN];
    out[..2].copy_from_slice(&kind.as_u16().to_be_bytes());
    out[2..].copy_from_slice(&len32.to_be_bytes());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_match_their_wire_numbers() {
        for (i, kind) in MessageKind::ALL.iter().enumerate() {
            assert_eq!(usize::from(kind.as_u16()), i);
            assert_eq!(MessageKind::from_u16(kind.as_u16()), Some(*kind));
        }
        assert_eq!(MessageKind::from_u16(27), None);
        assert_eq!(MessageKind::from_u16(u16::MAX), None);
    }

    #[test]
    fn header_round_trips() {
        let bytes = write_header(MessageKind::UserState, 300).unwrap();
        assert_eq!(bytes, [0, 9, 0, 0, 1, 44]);
        let header = read_header(&bytes).unwrap();
        assert_eq!(header.kind(), Some(MessageKind::UserState));
        assert_eq!(header.len, 300);
    }

    #[test]
    fn short_input_is_rejected() {
        assert_eq!(read_header(&[0, 1, 0]), Err(FrameError::Short { have: 3 }));
        assert_eq!(read_header(&[]), Err(FrameError::Short { have: 0 }));
    }

    #[test]
    fn oversized_frames_are_rejected_both_ways() {
        let too_big = (MAX_PAYLOAD + 1).to_be_bytes();
        let bytes = [0, 1, too_big[0], too_big[1], too_big[2], too_big[3]];
        assert!(matches!(
            read_header(&bytes),
            Err(FrameError::TooLarge { .. })
        ));
        assert!(write_header(MessageKind::Version, MAX_PAYLOAD as usize + 1).is_err());
        assert!(write_header(MessageKind::Version, MAX_PAYLOAD as usize).is_ok());
    }

    #[test]
    fn unknown_kinds_still_parse_so_they_can_be_skipped() {
        let header = read_header(&[0, 200, 0, 0, 0, 4]).unwrap();
        assert_eq!(header.kind, 200);
        assert_eq!(header.kind(), None);
    }
}
