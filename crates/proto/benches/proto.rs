use std::hint::black_box;

use clockup_proto::msg::{UserState, VoiceTarget, VoiceTargetEntry};
use clockup_proto::voice::{self, MAX_OUT, Packet};
use clockup_proto::{CryptState, MessageKind, control, frame, varint};
use criterion::{Criterion, criterion_group, criterion_main};

// every talker costs one decrypt plus one encrypt per listener, so this is the hot one
fn crypt_benches(c: &mut Criterion) {
    let key = [0x42; 16];
    let mut client = CryptState::new(key, [1; 16], [2; 16]);
    let mut server = CryptState::new(key, [2; 16], [1; 16]);
    let plain = [0x5Au8; 120];
    let mut sealed = [0u8; 124];
    let mut opened = [0u8; 124];

    c.bench_function("crypt/encrypt_120", |b| {
        b.iter(|| server.encrypt(black_box(&plain), &mut sealed))
    });

    c.bench_function("crypt/encrypt_then_decrypt_120", |b| {
        b.iter(|| {
            let n = client.encrypt(black_box(&plain), &mut sealed).unwrap_or(0);
            server.decrypt(black_box(&sealed[..n]), &mut opened)
        })
    });
}

fn control_benches(c: &mut Criterion) {
    let state = UserState {
        session: Some(184),
        name: Some("[7] Officer Kim".to_string()),
        channel_id: Some(214),
        ..Default::default()
    };
    let mut bytes = Vec::new();
    if control::encode(&state, &mut bytes).is_err() {
        return;
    }
    let payload = bytes[frame::HEADER_LEN..].to_vec();
    c.bench_function("control/decode_user_state", |b| {
        b.iter(|| control::decode(MessageKind::UserState.as_u16(), black_box(&payload)))
    });

    // pma-voice can put a whole radio channel in one target
    let target = VoiceTarget {
        id: Some(1),
        targets: vec![VoiceTargetEntry {
            session: (1..=300).collect(),
            ..Default::default()
        }],
    };
    let mut out = Vec::with_capacity(4096);
    c.bench_function("control/encode_voice_target_300", |b| {
        b.iter(|| {
            out.clear();
            control::encode(black_box(&target), &mut out)
        })
    });
}

// a 20 ms Opus frame at about 40 kbps plus position, the usual FiveM packet
fn typical_voice() -> Vec<u8> {
    let mut out = vec![4 << 5 | 1];
    let mut buf = [0u8; varint::MAX_LEN];
    let n = varint::encode(51_234, &mut buf);
    out.extend_from_slice(&buf[..n]);
    let n = varint::encode(100, &mut buf);
    out.extend_from_slice(&buf[..n]);
    out.extend_from_slice(&[0x5A; 100]);
    for v in [425.1f32, -979.3, 30.7] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out
}

fn benches(c: &mut Criterion) {
    let packet = typical_voice();

    c.bench_function("voice/parse_client", |b| {
        b.iter(|| voice::parse_client(black_box(&packet)))
    });

    let Ok(Packet::Voice(parsed)) = voice::parse_client(&packet) else {
        return;
    };
    let mut out = [0u8; MAX_OUT];
    c.bench_function("voice/write_server_voice", |b| {
        b.iter(|| voice::write_server_voice(black_box(&parsed), 0, black_box(184), &mut out))
    });

    c.bench_function("varint/decode_2_bytes", |b| {
        b.iter(|| varint::decode(black_box(&[0x80, 0xB8])))
    });

    let mut buf = [0u8; varint::MAX_LEN];
    c.bench_function("varint/encode_2_bytes", |b| {
        b.iter(|| varint::encode(black_box(184), &mut buf))
    });

    c.bench_function("frame/read_header", |b| {
        b.iter(|| frame::read_header(black_box(&[0, 9, 0, 0, 1, 44])))
    });
}

criterion_group!(proto, benches, control_benches, crypt_benches);
criterion_main!(proto);
