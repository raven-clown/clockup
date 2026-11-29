use std::hint::black_box;

use clockup_proto::voice::{self, MAX_OUT, Packet};
use clockup_proto::{frame, varint};
use criterion::{Criterion, criterion_group, criterion_main};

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

criterion_group!(proto, benches);
criterion_main!(proto);
