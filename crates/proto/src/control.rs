use std::fmt;

use prost::Message;

use crate::frame::{self, FrameError, HEADER_LEN, MessageKind};
use crate::msg::{
    Authenticate, ChannelRemove, ChannelState, CodecVersion, CryptSetup, PermissionDenied,
    PermissionQuery, Ping, QueryUsers, Reject, RequestBlob, ServerConfig, ServerSync, TextMessage,
    UserRemove, UserState, UserStats, Version, VoiceTarget,
};
use crate::voice::MAX_UDP;

#[derive(Debug, Clone, PartialEq)]
pub enum Control<'a> {
    Version(Version),
    // the tunnel carries the raw UDP voice packet, it is not protobuf
    UdpTunnel(&'a [u8]),
    Authenticate(Authenticate),
    Ping(Ping),
    Reject(Reject),
    ServerSync(ServerSync),
    ChannelRemove(ChannelRemove),
    ChannelState(ChannelState),
    UserRemove(UserRemove),
    UserState(UserState),
    TextMessage(TextMessage),
    PermissionDenied(PermissionDenied),
    QueryUsers(QueryUsers),
    CryptSetup(CryptSetup),
    VoiceTarget(VoiceTarget),
    PermissionQuery(PermissionQuery),
    CodecVersion(CodecVersion),
    UserStats(UserStats),
    RequestBlob(RequestBlob),
    ServerConfig(ServerConfig),
    Ignored(u16),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    Protobuf { kind: u16, reason: String },
    TunnelTooLarge { len: usize },
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::Protobuf { kind, reason } => {
                write!(f, "message kind {kind} is not valid protobuf: {reason}")
            }
            DecodeError::TunnelTooLarge { len } => {
                write!(f, "tunnelled voice packet of {len} bytes is over {MAX_UDP}")
            }
        }
    }
}

impl std::error::Error for DecodeError {}

fn pb<'a, M: Message + Default>(
    kind: u16,
    payload: &[u8],
    wrap: fn(M) -> Control<'a>,
) -> Result<Control<'a>, DecodeError> {
    M::decode(payload)
        .map(wrap)
        .map_err(|e| DecodeError::Protobuf {
            kind,
            reason: e.to_string(),
        })
}

pub fn decode(kind: u16, payload: &[u8]) -> Result<Control<'_>, DecodeError> {
    let Some(known) = MessageKind::from_u16(kind) else {
        return Ok(Control::Ignored(kind));
    };
    match known {
        MessageKind::Version => pb(kind, payload, Control::Version),
        MessageKind::UdpTunnel => {
            if payload.len() > MAX_UDP {
                return Err(DecodeError::TunnelTooLarge { len: payload.len() });
            }
            Ok(Control::UdpTunnel(payload))
        }
        MessageKind::Authenticate => pb(kind, payload, Control::Authenticate),
        MessageKind::Ping => pb(kind, payload, Control::Ping),
        MessageKind::Reject => pb(kind, payload, Control::Reject),
        MessageKind::ServerSync => pb(kind, payload, Control::ServerSync),
        MessageKind::ChannelRemove => pb(kind, payload, Control::ChannelRemove),
        MessageKind::ChannelState => pb(kind, payload, Control::ChannelState),
        MessageKind::UserRemove => pb(kind, payload, Control::UserRemove),
        MessageKind::UserState => pb(kind, payload, Control::UserState),
        MessageKind::TextMessage => pb(kind, payload, Control::TextMessage),
        MessageKind::PermissionDenied => pb(kind, payload, Control::PermissionDenied),
        MessageKind::QueryUsers => pb(kind, payload, Control::QueryUsers),
        MessageKind::CryptSetup => pb(kind, payload, Control::CryptSetup),
        MessageKind::VoiceTarget => pb(kind, payload, Control::VoiceTarget),
        MessageKind::PermissionQuery => pb(kind, payload, Control::PermissionQuery),
        MessageKind::CodecVersion => pb(kind, payload, Control::CodecVersion),
        MessageKind::UserStats => pb(kind, payload, Control::UserStats),
        MessageKind::RequestBlob => pb(kind, payload, Control::RequestBlob),
        MessageKind::ServerConfig => pb(kind, payload, Control::ServerConfig),
        MessageKind::BanList
        | MessageKind::Acl
        | MessageKind::ContextActionModify
        | MessageKind::ContextAction
        | MessageKind::UserList
        | MessageKind::SuggestConfig
        | MessageKind::PluginDataTransmission => Ok(Control::Ignored(kind)),
    }
}

pub trait Kind {
    const KIND: MessageKind;
}

macro_rules! kinds {
    ($($ty:ident),* $(,)?) => {
        $(impl Kind for $ty {
            const KIND: MessageKind = MessageKind::$ty;
        })*
    };
}

kinds!(
    Version,
    Authenticate,
    Ping,
    Reject,
    ServerSync,
    ChannelRemove,
    ChannelState,
    UserRemove,
    UserState,
    TextMessage,
    PermissionDenied,
    QueryUsers,
    CryptSetup,
    VoiceTarget,
    PermissionQuery,
    CodecVersion,
    UserStats,
    RequestBlob,
    ServerConfig,
);

pub fn encode<M: Message + Kind>(msg: &M, out: &mut Vec<u8>) -> Result<(), FrameError> {
    let len = msg.encoded_len();
    let header = frame::write_header(M::KIND, len)?;
    out.reserve(HEADER_LEN + len);
    out.extend_from_slice(&header);
    msg.encode_raw(out);
    Ok(())
}

pub fn encode_tunnel(packet: &[u8], out: &mut Vec<u8>) -> Result<(), FrameError> {
    let header = frame::write_header(MessageKind::UdpTunnel, packet.len())?;
    out.reserve(HEADER_LEN + packet.len());
    out.extend_from_slice(&header);
    out.extend_from_slice(packet);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::read_header;
    use crate::msg::VoiceTargetEntry;

    fn round_trip<M: Message + Kind + Default + Clone>(msg: &M) -> Vec<u8> {
        let mut out = Vec::new();
        encode(msg, &mut out).unwrap();
        let header = read_header(&out).unwrap();
        assert_eq!(header.kind(), Some(M::KIND));
        assert_eq!(header.len as usize, out.len() - HEADER_LEN);
        out
    }

    #[test]
    fn decodes_a_citizenfx_version_from_bytes() {
        let mut payload = vec![0x08, 0x80, 0x88, 0x04, 0x12, 9];
        payload.extend_from_slice(b"CitizenFX");
        let Control::Version(v) = decode(0, &payload).unwrap() else {
            panic!("not a version");
        };
        assert_eq!(v.version_v1, Some(0x0001_0400));
        assert_eq!(v.release.as_deref(), Some("CitizenFX"));
        assert_eq!(v.os, None);
    }

    #[test]
    fn user_state_round_trips() {
        let state = UserState {
            session: Some(184),
            name: Some("[7] Officer Kim".to_string()),
            channel_id: Some(214),
            self_mute: Some(false),
            listening_channel_add: vec![1, 2],
            ..Default::default()
        };
        let bytes = round_trip(&state);
        assert_eq!(
            decode(MessageKind::UserState.as_u16(), &bytes[HEADER_LEN..]),
            Ok(Control::UserState(state))
        );
    }

    #[test]
    fn voice_target_round_trips_and_stays_unpacked() {
        let target = VoiceTarget {
            id: Some(1),
            targets: vec![VoiceTargetEntry {
                session: vec![1, 2],
                ..Default::default()
            }],
        };
        let bytes = round_trip(&target);
        let payload = &bytes[HEADER_LEN..];
        // inner entry: tag 1 twice, one value each, like protobuf 2 writes it
        assert!(payload.windows(4).any(|w| w == [0x08, 1, 0x08, 2]));
        assert_eq!(
            decode(MessageKind::VoiceTarget.as_u16(), payload),
            Ok(Control::VoiceTarget(target))
        );
    }

    #[test]
    fn crypt_setup_and_authenticate_round_trip() {
        let crypt = CryptSetup {
            key: Some(vec![1; 16]),
            client_nonce: Some(vec![2; 16]),
            server_nonce: Some(vec![3; 16]),
        };
        let bytes = round_trip(&crypt);
        assert_eq!(
            decode(MessageKind::CryptSetup.as_u16(), &bytes[HEADER_LEN..]),
            Ok(Control::CryptSetup(crypt))
        );

        let auth = Authenticate {
            username: Some("[7] Officer Kim".to_string()),
            opus: Some(true),
            ..Default::default()
        };
        let bytes = round_trip(&auth);
        assert_eq!(
            decode(MessageKind::Authenticate.as_u16(), &bytes[HEADER_LEN..]),
            Ok(Control::Authenticate(auth))
        );
    }

    #[test]
    fn tunnel_is_raw_bytes() {
        let packet = [4 << 5, 1, 3, 9, 9, 9];
        let mut out = Vec::new();
        encode_tunnel(&packet, &mut out).unwrap();
        assert_eq!(&out[..HEADER_LEN], &[0, 1, 0, 0, 0, 6]);
        assert_eq!(
            decode(1, &out[HEADER_LEN..]),
            Ok(Control::UdpTunnel(&packet[..]))
        );
        assert_eq!(
            decode(1, &[0; MAX_UDP + 1]),
            Err(DecodeError::TunnelTooLarge { len: MAX_UDP + 1 })
        );
    }

    #[test]
    fn unused_and_unknown_kinds_are_ignored() {
        assert_eq!(
            decode(MessageKind::Acl.as_u16(), &[0xFF]),
            Ok(Control::Ignored(13))
        );
        assert_eq!(decode(200, &[1, 2, 3]), Ok(Control::Ignored(200)));
    }

    #[test]
    fn broken_protobuf_is_an_error() {
        let err = decode(MessageKind::UserState.as_u16(), &[0x0A, 0x05, 1]).unwrap_err();
        assert!(matches!(err, DecodeError::Protobuf { kind: 9, .. }));
    }

    #[test]
    fn random_payloads_never_panic() {
        let mut state = 0xD1B5_4A32_D192_ED03u64;
        let mut buf = [0u8; 96];
        for round in 0..20_000u32 {
            for b in buf.iter_mut() {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                *b = state as u8;
            }
            let kind = (round % 28) as u16;
            let len = (state % 97) as usize;
            let _ = decode(kind, &buf[..len]);
        }
    }
}
