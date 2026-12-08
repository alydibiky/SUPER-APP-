//! Transcriber (Ali's OK TR-U11, 2026-12-07): turns a recording into the plain sound the speech model
//! reads: 16,000 samples a second, one channel, numbers from −1 to 1.
//!
//! Read here, in pure Rust, on every computer:
//! - WAV (16-bit whole numbers or 32-bit floating point, any rate, mono or stereo);
//! - WhatsApp and Telegram voice notes: Opus inside Ogg (`.opus`, `.ogg`), read with `opus-pure`
//!   (BSD-3-Clause, no C code), checked against the reference C library in `tests/audio.rs`;
//! - Opus inside Apple's `.caf`.
//!
//! Everything else (`.m4a`, `.mp3`, `.aac`, video) is read on Windows by Windows itself (Media
//! Foundation, part of Windows, nothing to download): `decode` answers `NeedsSystemReader` and the app asks
//! Windows. No GPL or LGPL code is used anywhere.

use std::io::Cursor;

/// The speech models read 16 kHz mono.
pub const RATE: u32 = 16_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Wav,
    OggOpus,
    CafOpus,
    /// Not read here: Windows' own reader is used (m4a, mp3, video, ...).
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AudioError {
    /// Not a kind this code reads: the app hands it to Windows' own reader.
    NeedsSystemReader,
    /// The file says it is WAV or Opus but is damaged or cut short.
    Broken(String),
    /// A WAV kind that is neither 16-bit nor 32-bit float (rare): say so, never guess.
    WavKindNotRead,
}

impl AudioError {
    pub fn code(&self) -> &'static str {
        match self {
            AudioError::NeedsSystemReader => "needs_system_reader",
            AudioError::Broken(_) => "broken",
            AudioError::WavKindNotRead => "wav_kind_not_read",
        }
    }
}

/// What a file is, from its first bytes (never from its name: a renamed file is still read right).
pub fn kind(head: &[u8]) -> Kind {
    if head.len() >= 12 && &head[0..4] == b"RIFF" && &head[8..12] == b"WAVE" {
        return Kind::Wav;
    }
    if head.len() >= 4 && &head[0..4] == b"OggS" {
        // the first page holds "OpusHead"; an Ogg with Vorbis or FLAC inside goes to Windows
        let n = head.len().min(200);
        if head[..n].windows(8).any(|w| w == b"OpusHead") {
            return Kind::OggOpus;
        }
        return Kind::Other;
    }
    if head.len() >= 4 && &head[0..4] == b"caff" {
        // only Opus inside .caf is read here (an iPhone may also put AAC in it)
        let n = head.len().min(4096);
        if head[..n].windows(4).any(|w| w == b"opus") {
            return Kind::CafOpus;
        }
    }
    Kind::Other
}

/// The recording as 16 kHz mono samples.
#[derive(Clone, Debug, PartialEq)]
pub struct Decoded {
    pub samples: Vec<f32>,
    /// The file ended in the middle (a voice note still downloading, a copy cut short): what was
    /// there is kept, and the app says the end is missing.
    pub cut_short: bool,
}

pub fn decode(bytes: &[u8]) -> Result<Decoded, AudioError> {
    decode_at(bytes, RATE)
}

/// Same, at another rate (tests compare Opus at 48 kHz with the reference library).
pub fn decode_at(bytes: &[u8], rate: u32) -> Result<Decoded, AudioError> {
    match kind(bytes) {
        Kind::Wav => {
            let (x, from) = read_wav(bytes)?;
            Ok(Decoded { samples: resample(&x, from, rate), cut_short: false })
        }
        Kind::OggOpus => {
            let r = opus_pure::OggOpusReader::new(Cursor::new(bytes)).map_err(|e| AudioError::Broken(e.to_string()))?;
            opus_mono(r, rate)
        }
        Kind::CafOpus => {
            let r = opus_pure::CafOpusReader::new(Cursor::new(bytes)).map_err(|e| AudioError::Broken(e.to_string()))?;
            opus_mono(r, rate)
        }
        Kind::Other => Err(AudioError::NeedsSystemReader),
    }
}

/// Both Opus readers have the same shape; this is the README's "read one back", then one channel.
trait OpusSource {
    fn head(&self) -> &opus_pure::OpusHead;
    fn next_packet(&mut self) -> Option<opus_pure::Result<opus_pure::OggPacket>>;
}
impl<R: std::io::Read> OpusSource for opus_pure::OggOpusReader<R> {
    fn head(&self) -> &opus_pure::OpusHead { opus_pure::OggOpusReader::head(self) }
    fn next_packet(&mut self) -> Option<opus_pure::Result<opus_pure::OggPacket>> { self.packets().next() }
}
impl<R: std::io::Read + std::io::Seek> OpusSource for opus_pure::CafOpusReader<R> {
    fn head(&self) -> &opus_pure::OpusHead { opus_pure::CafOpusReader::head(self) }
    fn next_packet(&mut self) -> Option<opus_pure::Result<opus_pure::OggPacket>> { self.packets().next() }
}

fn opus_mono(mut r: impl OpusSource, rate: u32) -> Result<Decoded, AudioError> {
    let bad = |e: opus_pure::Error| AudioError::Broken(e.to_string());
    let ch = r.head().channel_count as usize;
    if !(1..=2).contains(&ch) {
        return Err(AudioError::Broken(format!("{ch} channels")));
    }
    let mut dec = r.head().decoder(rate as i32).map_err(bad)?;
    let mut trim = opus_pure::Trim::new(r.head(), rate as i32, ch).map_err(bad)?;
    let mut block = vec![0.0f32; opus_pure::MAX_PACKET_SAMPLES * ch];
    let mut out = Vec::new();
    let (mut cut_short, mut saw_end) = (false, false);
    while let Some(p) = r.next_packet() {
        let n = match p.and_then(|p| dec.decode(&p.data, opus_pure::MAX_PACKET_SAMPLES, &mut block).map(|n| (n, p))) {
            Ok(x) => x,
            // damaged after some sound: keep the sound, say the end is missing; nothing at all: broken
            Err(e) if out.is_empty() => return Err(bad(e)),
            Err(_) => { cut_short = true; break; }
        };
        let (n, p) = n;
        saw_end |= p.end_of_stream;
        let kept = trim.keep(&p, &block[..n * ch]);
        if ch == 1 {
            out.extend_from_slice(kept);
        } else {
            out.extend(kept.chunks_exact(2).map(|s| (s[0] + s[1]) * 0.5));
        }
    }
    // no last page: the file stops before its end (the last page carries the end mark)
    cut_short |= !saw_end && !out.is_empty();
    Ok(Decoded { samples: out, cut_short })
}

/// A WAV file's samples (one channel) and its rate.
pub fn read_wav(data: &[u8]) -> Result<(Vec<f32>, u32), AudioError> {
    let u16le = |b: &[u8], i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    let u32le = |b: &[u8], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let (mut fmt, mut raw, mut i) = (None, None, 12usize);
    while i + 8 <= data.len() {
        let id = &data[i..i + 4];
        let size = u32le(data, i + 4) as usize;
        let body = &data[i + 8..(i + 8).saturating_add(size).min(data.len())];
        if id == b"fmt " && body.len() >= 16 {
            let mut tag = u16le(body, 0);
            if tag == 0xFFFE && body.len() >= 26 {
                tag = u16le(body, 24); // "extensible": the real kind is inside
            }
            fmt = Some((tag, u16le(body, 2).max(1) as usize, u32le(body, 4), u16le(body, 14)));
        } else if id == b"data" {
            raw = Some(body);
        }
        i = i.saturating_add(8 + size + (size & 1));
    }
    let ((tag, ch, rate, bits), raw) = match (fmt, raw) {
        (Some(f), Some(r)) => (f, r),
        _ => return Err(AudioError::Broken("wav".into())),
    };
    if rate == 0 {
        return Err(AudioError::Broken("rate 0".into()));
    }
    let v: Vec<f32> = match (tag, bits) {
        (1, 16) => raw.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect(),
        (3, 32) => raw.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect(),
        _ => return Err(AudioError::WavKindNotRead),
    };
    let mono = if ch == 1 { v } else { v.chunks_exact(ch).map(|f| f.iter().sum::<f32>() / ch as f32).collect() };
    Ok((mono, rate))
}

/// Linear resampling (speech needs only up to 8 kHz, so this is enough; Opus decodes at 16 kHz itself).
pub fn resample(x: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || x.len() < 2 {
        return x.to_vec();
    }
    let step = from as f64 / to as f64;
    let mut out = Vec::with_capacity((x.len() as f64 / step) as usize + 1);
    let mut t = 0.0f64;
    while t < (x.len() - 1) as f64 {
        let k = t as usize;
        let f = (t - k as f64) as f32;
        out.push(x[k] * (1.0 - f) + x[k + 1] * f);
        t += step;
    }
    out
}

/// 16 kHz mono 16-bit WAV bytes (what the transcriber's cutter and the speech model read).
pub fn wav16(x: &[f32]) -> Vec<u8> {
    let data = x.len() * 2;
    let mut b = Vec::with_capacity(44 + data);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data as u32).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // one channel
    b.extend_from_slice(&RATE.to_le_bytes());
    b.extend_from_slice(&(RATE * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(data as u32).to_le_bytes());
    for v in x {
        b.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
    }
    b
}
