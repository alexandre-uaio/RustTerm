//! Reads raw RGB frames from standard input and writes an H.264 MP4 video,
//! the format Instagram and TikTok expect.
//!
//!   python make_promo.py ... | promo-encode <width> <height> <fps> <out.mp4>

use std::io::{BufWriter, Read};

use mp4::{AvcConfig, MediaConfig, Mp4Config, Mp4Sample, Mp4Writer, TrackConfig, TrackType};
use openh264::encoder::{BitRate, Encoder, EncoderConfig, FrameRate, IntraFramePeriod, RateControlMode};
use openh264::formats::{RgbSliceU8, YUVBuffer};
use openh264::OpenH264API;

fn strip_start_code(nal: &[u8]) -> &[u8] {
    if nal.starts_with(&[0, 0, 0, 1]) {
        &nal[4..]
    } else if nal.starts_with(&[0, 0, 1]) {
        &nal[3..]
    } else {
        nal
    }
}

/// `promo-encode --check video.mp4 <out_prefix> <frame> [frame...]`
/// decodes the video back and saves the chosen frames as PPM pictures,
/// to confirm the file is valid and see what it shows.
fn check(path: &str, prefix: &str, wanted: &[u32]) {
    use openh264::decoder::Decoder;
    use openh264::formats::YUVSource;
    let f = std::fs::File::open(path).expect("open video");
    let size = f.metadata().unwrap().len();
    let mut mp4 = mp4::Mp4Reader::read_header(std::io::BufReader::new(f), size).expect("valid mp4");
    let (track_id, sps, pps, count, ts, dur) = {
        let (id, t) = mp4.tracks().iter().next().expect("a track");
        (*id, t.sequence_parameter_set().unwrap().to_vec(), t.picture_parameter_set().unwrap().to_vec(), t.sample_count(), t.timescale(), t.duration())
    };
    println!("{}: {} frames, {}x{}, {:.2} s", path, count, mp4.tracks()[&track_id].width(), mp4.tracks()[&track_id].height(), dur.as_secs_f32());
    let _ = ts;
    let mut dec = Decoder::new().expect("decoder");
    let mut annexb = vec![0, 0, 0, 1];
    annexb.extend_from_slice(&sps);
    annexb.extend_from_slice(&[0, 0, 0, 1]);
    annexb.extend_from_slice(&pps);
    let _ = dec.decode(&annexb);
    for i in 1..=count {
        let s = mp4.read_sample(track_id, i).unwrap().unwrap();
        let mut pkt = vec![];
        let mut b = &s.bytes[..];
        while b.len() > 4 {
            let n = u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize;
            pkt.extend_from_slice(&[0, 0, 0, 1]);
            pkt.extend_from_slice(&b[4..4 + n]);
            b = &b[4 + n..];
        }
        if let Ok(Some(yuv)) = dec.decode(&pkt) {
            if wanted.contains(&(i - 1)) {
                let (w, h) = yuv.dimensions();
                let mut rgb = vec![0u8; w * h * 3];
                yuv.write_rgb8(&mut rgb);
                let mut out = format!("P6\n{} {}\n255\n", w, h).into_bytes();
                out.extend_from_slice(&rgb);
                std::fs::write(format!("{}_{:04}.ppm", prefix, i - 1), out).unwrap();
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|s| s.as_str()) == Some("--check") && args.len() >= 4 {
        let wanted: Vec<u32> = args[4..].iter().filter_map(|s| s.parse().ok()).collect();
        check(&args[2], &args[3], &wanted);
        return;
    }
    if args.len() < 5 {
        eprintln!("usage: promo-encode <width> <height> <fps> <out.mp4> [bitrate_mbps] < frames.rgb");
        std::process::exit(2);
    }
    let w: usize = args[1].parse().expect("width");
    let h: usize = args[2].parse().expect("height");
    let fps: u32 = args[3].parse().expect("fps");
    let out = &args[4];
    let mbps: f32 = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(12.0);

    let config = EncoderConfig::new()
        .bitrate(BitRate::from_bps((mbps * 1_000_000.0) as u32))
        .max_frame_rate(FrameRate::from_hz(fps as f32))
        .rate_control_mode(RateControlMode::Bitrate)
        .skip_frames(false)
        .intra_frame_period(IntraFramePeriod::from_num_frames(fps * 2));
    let mut encoder = Encoder::with_api_config(OpenH264API::from_source(), config).expect("H.264 encoder");

    let mut stdin = std::io::stdin().lock();
    let mut frame = vec![0u8; w * h * 3];
    let mut samples: Vec<(Vec<u8>, bool)> = vec![];
    let (mut sps, mut pps) = (None::<Vec<u8>>, None::<Vec<u8>>);
    let mut n = 0u32;
    while stdin.read_exact(&mut frame).is_ok() {
        let yuv = YUVBuffer::from_rgb_source(RgbSliceU8::new(&frame, (w, h)));
        let bits = encoder.encode(&yuv).expect("encode");
        let mut avcc = vec![];
        let mut sync = false;
        for l in 0..bits.num_layers() {
            let layer = bits.layer(l).unwrap();
            for i in 0..layer.nal_count() {
                let nal = strip_start_code(layer.nal_unit(i).unwrap());
                if nal.is_empty() {
                    continue;
                }
                match nal[0] & 0x1f {
                    7 => sps = Some(nal.to_vec()),
                    8 => pps = Some(nal.to_vec()),
                    t => {
                        if t == 5 {
                            sync = true;
                        }
                        avcc.extend_from_slice(&(nal.len() as u32).to_be_bytes());
                        avcc.extend_from_slice(nal);
                    }
                }
            }
        }
        if !avcc.is_empty() {
            samples.push((avcc, sync));
        }
        n += 1;
    }
    let (Some(sps), Some(pps)) = (sps, pps) else {
        eprintln!("no frames received");
        std::process::exit(1);
    };

    let file = BufWriter::new(std::fs::File::create(out).expect("create output"));
    let cfg = Mp4Config {
        major_brand: "isom".parse().unwrap(),
        minor_version: 512,
        compatible_brands: ["isom", "iso2", "avc1", "mp41"].iter().map(|b| b.parse().unwrap()).collect(),
        timescale: 1000,
    };
    let mut mp4 = Mp4Writer::write_start(file, &cfg).expect("mp4 start");
    mp4.add_track(&TrackConfig {
        track_type: TrackType::Video,
        timescale: fps,
        language: "und".into(),
        media_conf: MediaConfig::AvcConfig(AvcConfig { width: w as u16, height: h as u16, seq_param_set: sps, pic_param_set: pps }),
    })
    .expect("mp4 track");
    for (i, (bytes, sync)) in samples.into_iter().enumerate() {
        let sample = Mp4Sample { start_time: i as u64, duration: 1, rendering_offset: 0, is_sync: sync, bytes: bytes.into() };
        mp4.write_sample(1, &sample).expect("mp4 sample");
    }
    mp4.write_end().expect("mp4 end");
    eprintln!("{}: {} frames, {:.1} s", out, n, n as f32 / fps as f32);
}
