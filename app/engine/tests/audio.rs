//! Transcriber's sound reader (TR-U11, `src/audio.rs`).
//! Always: kinds, WAV both ways, Opus written and read back, cut-short files, junk never crashes.
//! With AUDIO_CASES=<dir> (made by `scripts/audio_cases.py`, reference libopus through ffmpeg on the
//! build server): every case decoded here and compared sample by sample with the reference library.
use superapp_engine::audio::{self, AudioError, Kind};
use superapp_engine::rng::Rng;

fn opus_file(x: &[f32], rate: i32, ch: usize, ms20: bool) -> Vec<u8> {
    use opus_pure::{Application, OggOpusWriter, OpusEncoder, OpusHead, MAX_PACKET_BYTES};
    let frame = (rate / if ms20 { 50 } else { 100 }) as usize;
    let mut enc = OpusEncoder::new(rate, ch, Application::Voip).unwrap();
    let head = OpusHead::for_encoder(&enc, rate as u32);
    let mut w = OggOpusWriter::new(Vec::new(), head).unwrap();
    let mut pkt = vec![0u8; MAX_PACKET_BYTES];
    let mut block = vec![0.0f32; frame * ch];
    for c in x.chunks(frame * ch) {
        block[..c.len()].copy_from_slice(c);
        block[c.len()..].fill(0.0);
        let n = enc.encode(&block, frame, &mut pkt).unwrap();
        w.write_packet(&pkt[..n]).unwrap();
    }
    w.finish().unwrap()
}

fn tone(n: usize, rate: f32, f: f32) -> Vec<f32> {
    (0..n).map(|i| 0.4 * (2.0 * std::f32::consts::PI * f * i as f32 / rate).sin()).collect()
}

fn energy_db(x: &[f32]) -> f32 {
    10.0 * (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32 + 1e-12).log10()
}

#[test]
fn kinds_from_the_first_bytes_not_the_name() {
    assert_eq!(audio::kind(&audio::wav16(&[0.0; 10])), Kind::Wav);
    let o = opus_file(&tone(16000, 16000.0, 440.0), 16000, 1, true);
    assert_eq!(audio::kind(&o), Kind::OggOpus);
    assert_eq!(audio::kind(b"ID3\x04mp3..."), Kind::Other);
    assert_eq!(audio::kind(b"\0\0\0\x20ftypM4A "), Kind::Other);
    assert_eq!(audio::kind(b"OggS\0\x02 Vorbis no opus head"), Kind::Other);
    assert_eq!(audio::decode(b"\0\0\0\x20ftypM4A ").unwrap_err(), AudioError::NeedsSystemReader);
}

#[test]
fn wav_both_kinds_any_rate_stereo() {
    let x = tone(48000, 48000.0, 300.0);
    // 16-bit stereo at 48 kHz → 16 kHz mono, same sound
    let mut b = audio::wav16(&x);
    b[22] = 2; // stereo: every value shows up twice below
    let v: Vec<u8> = x.iter().flat_map(|s| { let k = ((s * 32767.0) as i16).to_le_bytes(); [k[0], k[1], k[0], k[1]] }).collect();
    b.truncate(44);
    b[24..28].copy_from_slice(&48000u32.to_le_bytes());
    b[40..44].copy_from_slice(&(v.len() as u32).to_le_bytes());
    b.extend_from_slice(&v);
    let d = audio::decode(&b).unwrap();
    assert!(!d.cut_short);
    assert!((d.samples.len() as i64 - 16000).abs() <= 2, "{}", d.samples.len());
    assert!((energy_db(&d.samples) - energy_db(&x)).abs() < 0.2);
    // 32-bit float, same numbers as the 16-bit one within rounding
    let mut f = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x03\0\x01\0\x80\x3e\0\0\0\xfa\0\0\x04\0\x20\0data".to_vec();
    let y = &x[..16000];
    f.extend_from_slice(&((y.len() * 4) as u32).to_le_bytes());
    for s in y { f.extend_from_slice(&s.to_le_bytes()); }
    let g = audio::decode(&f).unwrap().samples;
    assert_eq!(g.len(), 16000);
    assert!(g.iter().zip(y).all(|(a, b)| (a - b).abs() < 1e-6));
    // 24-bit: said, never guessed
    f[34] = 24; f[20] = 1;
    assert_eq!(audio::decode(&f).unwrap_err(), AudioError::WavKindNotRead);
}

#[test]
fn opus_written_and_read_back_whatsapp_shape() {
    // WhatsApp voice notes: 16 kHz, one channel, 20 ms packets
    let x = tone(16000 * 3, 16000.0, 523.0);
    let o = opus_file(&x, 16000, 1, true);
    let d = audio::decode(&o).unwrap();
    assert!(!d.cut_short);
    // whole 20 ms packets, less the encoder's delay (pre-skip, given at 48 kHz) taken off the front
    let pre = opus_pure::OggOpusReader::new(std::io::Cursor::new(&o)).unwrap().head().pre_skip as usize / 3;
    assert_eq!(d.samples.len(), x.len().div_ceil(320) * 320 - pre);
    assert!((energy_db(&d.samples[1600..]) - energy_db(&x[1600..])).abs() < 1.5);
    // stereo at 48 kHz, 10 ms packets → one channel at 16 kHz
    let s: Vec<f32> = tone(48000, 48000.0, 700.0).into_iter().flat_map(|v| [v, v]).collect();
    let d2 = audio::decode(&opus_file(&s, 48000, 2, false)).unwrap();
    assert!((d2.samples.len() as i64 - 16000).abs() <= 160);
}

#[test]
fn a_cut_short_voice_note_keeps_what_is_there_and_says_so() {
    let x = tone(16000 * 4, 16000.0, 300.0);
    let o = opus_file(&x, 16000, 1, true);
    let full = audio::decode(&o).unwrap().samples.len();
    let mut r = Rng::new(7);
    for _ in 0..300 {
        let k = r.range(60, o.len() as u64 - 1) as usize;
        match audio::decode(&o[..k]) {
            Ok(d) => {
                assert!(d.cut_short || d.samples.is_empty(), "cut at {k} of {} not noticed", o.len());
                assert!(d.samples.len() <= full);
            }
            Err(e) => assert!(matches!(e, AudioError::Broken(_)), "{e:?}"),
        }
    }
}

#[test]
fn junk_never_crashes() {
    let mut r = Rng::new(11);
    let good = opus_file(&tone(8000, 16000.0, 200.0), 16000, 1, true);
    for i in 0..3000 {
        let mut b: Vec<u8> = if i % 2 == 0 { good.clone() } else { audio::wav16(&tone(2000, 16000.0, 100.0)) };
        for _ in 0..r.range(1, 12) {
            let k = r.range(0, b.len() as u64 - 1) as usize;
            b[k] = r.range(0, 255) as u8;
        }
        if r.chance(30) { let k = r.range(0, b.len() as u64) as usize; b.truncate(k); }
        let _ = audio::decode(&b); // an answer or a clear error, never a crash or a hang
    }
}

// ---------- against the reference library (AUDIO_CASES) ----------
fn read_f32(p: &std::path::Path) -> Vec<f32> {
    std::fs::read(p).unwrap().chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect()
}

/// Same sound: how far apart, as signal-to-difference in dB (higher = closer; 60 dB = differences
/// a thousand times quieter than the sound).
fn snr(a: &[f32], b: &[f32]) -> f64 {
    let n = a.len().min(b.len());
    let s: f64 = a[..n].iter().map(|v| (*v as f64).powi(2)).sum();
    let d: f64 = a[..n].iter().zip(&b[..n]).map(|(x, y)| ((*x - *y) as f64).powi(2)).sum();
    if d == 0.0 { return 200.0; }
    10.0 * ((s + 1e-9) / d).log10()
}

#[test]
fn matches_the_reference_library() {
    let Ok(dir) = std::env::var("AUDIO_CASES") else { return };
    let dir = std::path::PathBuf::from(dir);
    let mut seeds: Vec<u64> = std::fs::read_dir(&dir).unwrap().filter_map(|e| {
        let p = e.unwrap().path();
        (p.extension()? == "json").then(|| p.file_stem()?.to_str()?.parse().ok())?
    }).collect();
    seeds.sort();
    let (mut ok, mut bad, mut skipped) = (0, Vec::new(), 0);
    let mut worst: f64 = 200.0;
    let mut shapes = std::collections::HashSet::new();
    for s in &seeds {
        let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join(format!("{s}.json"))).unwrap()).unwrap();
        let bytes = std::fs::read(dir.join(format!("{s}.opus"))).unwrap();
        let reference = read_f32(&dir.join(format!("{s}.ref")));
        let cut = meta["cut"].as_bool().unwrap();
        shapes.insert(format!("{}{}{}{}{}", meta["ch"], meta["app"], meta["frame"], meta["kbps"].as_u64().unwrap() / 32, meta["shape"]));
        let got = audio::decode_at(&bytes, 48_000);
        let why = match (&got, cut) {
            (Err(_), true) if reference.is_empty() => { skipped += 1; continue; } // nothing readable for either
            (Err(e), _) => Some(format!("error {e:?}")),
            (Ok(d), false) => {
                let q = snr(&reference, &d.samples);
                let quiet = reference.iter().chain(&d.samples).all(|v| v.abs() < 1e-4);
                if !quiet { worst = worst.min(q); }
                if d.cut_short { Some("whole file called cut short".into()) }
                else if d.samples.len() != reference.len() { Some(format!("length {} vs {}", d.samples.len(), reference.len())) }
                else if q < 60.0 && !quiet { Some(format!("{q:.1} dB")) }
                else { None }
            }
            (Ok(d), true) => {
                let q = snr(&reference, &d.samples);
                let quiet = reference.iter().chain(&d.samples).all(|v| v.abs() < 1e-4);
                // the reference may decode one more or one fewer packet at the cut (at most 120 ms)
                if (d.samples.len() as i64 - reference.len() as i64).abs() > 5760 { Some(format!("cut: length {} vs {}", d.samples.len(), reference.len())) }
                else if !d.cut_short && !d.samples.is_empty() { Some("cut not noticed".into()) }
                else if q < 60.0 && !quiet { Some(format!("cut: {q:.1} dB")) }
                else { None }
            }
        };
        match why { None => ok += 1, Some(w) => bad.push(format!("seed {s} {meta}: {w}")) }
        // 16 kHz (what the app uses): the same sound, a third of the samples
        if let (Ok(d48), Ok(d16)) = (&got, audio::decode(&bytes)) {
            let n48 = d48.samples.len() as i64;
            if (d16.samples.len() as i64 * 3 - n48).abs() > 6 && !cut { bad.push(format!("seed {s}: 16 kHz length {} vs {}", d16.samples.len(), n48)); }
        }
    }
    let n = seeds.len() - skipped;
    println!("reference cases {n}: {ok} same ({:.2} %), worst {worst:.1} dB, shapes {} ({:.1} %), skipped {skipped}", 100.0 * ok as f64 / n as f64, shapes.len(), 100.0 * shapes.len() as f64 / n as f64);
    for b in bad.iter().take(20) { println!("{b}"); }
    assert!(bad.is_empty(), "{} differ", bad.len());
}
