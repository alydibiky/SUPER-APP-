//! Transcriber desk (TR-U2–U7, U11): recordings join the queue, the sound is read (Opus here, others handed to
//! Windows' reader), lines and names, subtitles, Word/PDF spec, safe file names (10,000 HARD names),
//! a restart puts half-written ones back, Remove never touches the original.
//! With SA_ASR_URL=<engine with the speech model as "speech">: a real recording written end to end.
use superapp_desktop_lib::transcriber_desk::{self, Item, Line, TranscriberDesk};
use superapp_engine::rng::Rng;

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("trd-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn desk(d: &std::path::Path) -> TranscriberDesk {
    let script = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../sidecar/transcribe/transcribe.py");
    TranscriberDesk::new(superapp_desktop_lib::code_tool::python_for_tests(), script, d.join("transcripts"), d.join("docs"))
}

fn tone(secs: f32) -> Vec<f32> {
    (0..(secs * 16000.0) as usize).map(|i| 0.3 * (i as f32 * 0.07).sin()).collect()
}

fn line(s: f64, e: f64, t: &str, sp: &str) -> Line {
    Line { start: s, end: e, text: t.into(), sure: true, language: String::new(), speaker: sp.into(), doubt: vec![] }
}

#[test]
fn add_queue_sound_and_restart() {
    let d = tmp("q");
    let wav = d.join("Site call 07-12.wav");
    std::fs::write(&wav, superapp_engine::audio::wav16(&tone(2.0))).unwrap();
    let m4a = d.join("memo.m4a");
    std::fs::write(&m4a, b"\0\0\0\x20ftypM4A  not read here").unwrap();
    let t = desk(&d);
    let items = t.add(&[wav.clone(), m4a.clone(), d.join("missing.wav")], "screen", 1000);
    assert_eq!(items.len(), 2, "a missing file is skipped");
    assert_eq!(items[0].name, "Site call 07-12");
    assert_eq!(t.queued(), vec![items[0].id.clone(), items[1].id.clone()]);
    assert_ne!(items[0].id, items[1].id, "same moment, two different ids");
    // the sound: WAV read here; m4a → Windows' reader
    let mut a = t.get(&items[0].id).unwrap();
    assert!(t.read_sound(&mut a).unwrap());
    assert!((a.seconds - 2.0).abs() < 0.01);
    assert!(t.sound_path(&a.id).is_some());
    let mut b = t.get(&items[1].id).unwrap();
    assert!(!t.read_sound(&mut b).unwrap());
    // the screen decodes it and hands back the sound
    b.state = "needs_reader".into();
    t.save(&b).unwrap();
    while t.next().is_some() {}
    let back = t.put_sound(&b.id, &superapp_engine::audio::wav16(&tone(1.5))).unwrap();
    assert_eq!(back.state, "waiting");
    assert_eq!(t.queued(), vec![b.id.clone()]);
    assert!(t.put_sound(&b.id, b"x").is_err(), "only when waiting for it");
    // a restart: a half-written one waits again, from the start
    let mut half = t.get(&a.id).unwrap();
    half.state = "reading".into();
    half.lines = vec![line(0.0, 1.0, "half", "")];
    t.save(&half).unwrap();
    let t2 = desk(&d);
    assert!(t2.queued().contains(&a.id));
    assert!(t2.get(&a.id).unwrap().lines.is_empty());
    // Remove: out of the Transcriber only; the original stays
    t2.remove(&a.id).unwrap();
    assert!(t2.get(&a.id).is_none());
    assert!(wav.is_file() && m4a.is_file());
    assert!(!t2.queued().contains(&a.id));
    // ids that are paths are never read
    assert!(t2.get("../x").is_none() && t2.get("").is_none());
}

#[test]
fn broken_and_cut_short_voice_notes() {
    let d = tmp("b");
    let t = desk(&d);
    let bad = d.join("bad.opus");
    std::fs::write(&bad, b"OggS\0\x02\0\0\0\0\0\0\0\0OpusHead broken").unwrap();
    let it = t.add(&[bad], "screen", 1).remove(0);
    let mut it = t.get(&it.id).unwrap();
    // Ogg Opus goes to the window's reader first (changed 2026-12-07: the official decoder there); when the
    // window can't read it either, the backup reader says why
    assert!(!t.read_sound(&mut it).unwrap());
    it.state = "needs_reader".into();
    t.save(&it).unwrap();
    let it = t.reader_failed(&it.id).unwrap();
    assert_eq!((it.state.as_str(), it.error.as_str()), ("failed", "broken"));
    assert_eq!(t.reader_failed(&it.id).unwrap_err(), "not_waiting", "only when waiting for the reader");
    let tiny = d.join("tiny.wav");
    std::fs::write(&tiny, superapp_engine::audio::wav16(&tone(0.05))).unwrap();
    let mut x = t.add(&[tiny], "screen", 2).remove(0);
    assert_eq!(t.read_sound(&mut x).unwrap_err(), "no_sound");
}

/// A WhatsApp voice note (Ogg Opus, 16 kHz, one channel, 20 ms packets) made by the Opus encoder.
fn voice_note(secs: f32) -> Vec<u8> {
    use opus_pure::{Application, OggOpusWriter, OpusEncoder, OpusHead, MAX_PACKET_BYTES};
    let mut enc = OpusEncoder::new(16000, 1, Application::Voip).unwrap();
    let mut w = OggOpusWriter::new(Vec::new(), OpusHead::for_encoder(&enc, 16000)).unwrap();
    let mut pkt = vec![0u8; MAX_PACKET_BYTES];
    for c in tone(secs).chunks(320) {
        let mut b = c.to_vec();
        b.resize(320, 0.0);
        let n = enc.encode(&b, 320, &mut pkt).unwrap();
        w.write_packet(&pkt[..n]).unwrap();
    }
    w.finish().unwrap()
}

#[test]
fn voice_notes_go_to_the_windows_reader_with_a_backup() {
    let d = tmp("o");
    let t = desk(&d);
    let p = d.join("PTT-20261207-WA0003.opus");
    std::fs::write(&p, voice_note(2.0)).unwrap();
    let cut = d.join("PTT-20261207-WA0004.opus");
    let b = voice_note(3.0);
    std::fs::write(&cut, &b[..b.len() * 2 / 3]).unwrap();
    let items = t.add(&[p, cut], "screen", 5);
    for (i, want_cut) in [(0, false), (1, true)] {
        let mut it = t.get(&items[i].id).unwrap();
        assert!(!t.read_sound(&mut it).unwrap(), "the window's reader reads Ogg Opus");
        assert_eq!(it.cut_short, want_cut, "cut short is known before the window reads it");
        it.state = "needs_reader".into();
        t.save(&it).unwrap();
    }
    while t.next().is_some() {}
    // the window read the first one (16 kHz WAV back): cut_short stays as found
    let a = t.put_sound(&items[0].id, &superapp_engine::audio::wav16(&tone(2.0))).unwrap();
    assert_eq!((a.state.as_str(), a.cut_short), ("waiting", false));
    // the window couldn't read the cut one: the backup reads what is there
    let c = t.reader_failed(&items[1].id).unwrap();
    assert_eq!(c.state, "waiting");
    assert!(c.cut_short && c.seconds > 1.0 && c.seconds < 3.0, "{} s", c.seconds);
    assert!(t.sound_path(&c.id).is_some());
    assert_eq!(t.queued(), vec![a.id.clone(), c.id.clone()]);
    // not a sound file at all (and not Opus): said plainly
    let j = d.join("notes.m4a");
    std::fs::write(&j, b"\0\0\0\x20ftypM4A  junk").unwrap();
    let mut x = t.add(&[j], "screen", 6).remove(0);
    let mut xi = t.get(&x.id).unwrap();
    assert!(!t.read_sound(&mut xi).unwrap());
    xi.state = "needs_reader".into();
    t.save(&xi).unwrap();
    x = t.reader_failed(&x.id).unwrap();
    assert_eq!((x.state.as_str(), x.error.as_str()), ("failed", "not_sound"));
}

#[test]
fn lines_names_subtitles_and_text() {
    let mut it = Item { id: "t1".into(), name: "Site call 07-12".into(), seconds: 27.0, model: "Qwen3-ASR 1.7B Q8_0".into(), ..Default::default() };
    it.lines = transcriber_desk::lines_from(&serde_json::json!([
        { "start": 0.0, "end": 6.2, "text": "يا باشمهندس الونش الـ 100 طن وصل الموقع", "sure": true, "speaker": "Speaker 1" },
        { "start": 6.2, "end": 13.0, "text": "[IFM-NoTranscript]" },
        { "start": 13.0, "end": 21.0, "text": "  ", "sure": false },
        { "start": 21.0, "end": 3725.5, "text": "OK, I'll send the photos in 10 minutes", "sure": false, "speaker": "Speaker 2" },
        { "text": "no times" }
    ]));
    assert_eq!(it.lines.len(), 2, "empty, no-words and odd pieces are left out");
    assert!(!it.lines[1].sure);
    it.names.insert("Speaker 1".into(), "Hany".into());
    let srt = transcriber_desk::srt(&it);
    assert_eq!(srt, "1\n00:00:00,000 --> 00:00:06,200\nHany: يا باشمهندس الونش الـ 100 طن وصل الموقع\n\n2\n00:00:21,000 --> 01:02:05,500\nSpeaker 2: OK, I'll send the photos in 10 minutes\n\n");
    let txt = transcriber_desk::text(&it);
    assert!(txt.contains("[0:00] Hany: يا باشمهندس") && txt.contains("[0:21] Speaker 2: OK"));
    assert_eq!(it.view().unsure, 1);
    assert_eq!(it.view().speakers, 2);
    // N-E (U1, U5): coloured words come through; a line with one counts as "to check"; numbers past the end, repeats
    // and junk are dropped; U+FEFF and \x1c are inside a word (the same list of spaces as the helper and the screen)
    let d = transcriber_desk::lines_from(&serde_json::json!([
        { "start": 0.0, "end": 2.0, "text": "يا هاني ، المطبخ بكرة", "sure": true, "doubt": [4, 1, 1, 9, -1, "x"] },
        { "start": 2.0, "end": 4.0, "text": "a\u{feff}b c\u{1c}d e\u{a0}f", "doubt": [3, 4] },
        { "start": 4.0, "end": 6.0, "text": "plain line" }
    ]));
    assert_eq!(d.iter().map(|l| l.doubt.clone()).collect::<Vec<_>>(), vec![vec![1, 4], vec![3], vec![]]);
    let mut it2 = it.clone();
    it2.lines = d;
    assert_eq!(it2.view().unsure, 2, "two lines have a coloured word, none has an edge");
    // an old saved recording (no "doubt") still opens, and a line with none saves without the field
    let old: Line = serde_json::from_str(r#"{"start":0,"end":1,"text":"hi"}"#).unwrap();
    assert!(old.sure && old.doubt.is_empty());
    assert!(!serde_json::to_string(&old).unwrap().contains("doubt"));
    // U7: subtitles and Word stay plain text: no marks
    assert!(!transcriber_desk::srt(&it2).contains("not sure"));
    // Word/PDF: Arabic mostly → right to left; To do only when asked
    let s = transcriber_desk::file_spec(&it, "docx");
    assert_eq!(s["rtl"], true);
    assert_eq!(s["blocks"][2]["table"]["rows"][0], serde_json::json!(["Time", "Who", "Text"]));
    assert_eq!(s["blocks"][2]["table"]["rows"][1][1], "Hany");
    assert_eq!(s["blocks"].as_array().unwrap().len(), 3);
    it.tabs.insert("todo".into(), "- wooden pads 1.2 × 1.2 m\n• no lifting before photos\n\n".into());
    let s = transcriber_desk::file_spec(&it, "pdf");
    assert_eq!(s["blocks"][4]["bullets"], serde_json::json!(["wooden pads 1.2 × 1.2 m", "no lifting before photos"]));
    assert_eq!(transcriber_desk::stamp(59.9996, false), "1:00");
    assert_eq!(transcriber_desk::stamp(3600.0, false), "1:00:00");
}

#[test]
fn rename_speaker_everywhere() {
    let d = tmp("r");
    let t = desk(&d);
    let mut it = Item { id: "t5".into(), name: "x".into(), lines: vec![line(0.0, 1.0, "a", "Speaker 1"), line(1.0, 2.0, "b", "Speaker 1")], ..Default::default() };
    t.save(&it).unwrap();
    it = t.rename_speaker("t5", "Speaker 1", "  Hany  ").unwrap();
    assert!(transcriber_desk::text(&it).matches("Hany: ").count() == 2);
    it = t.rename_speaker("t5", "Speaker 1", "").unwrap();
    assert!(it.names.is_empty(), "an empty name gives the label back");
}

// ---------- 10,000 HARD names → safe file names ----------
const PARTS: [&str; 24] = ["Site call", "مكالمة الموقع", "Weekly meeting", "اجتماع", "PTT-20261207-WA0003", "voice", "😀", "07-12", "con", "a:b", "x/y", "q?", "*", "<>", "\"", "|", "\\", "...", "   ", "\u{200f}", "\u{0}", "\t", "Recording 2026-12-07 21.40", "ملاحظة صوتية ٣"];

#[test]
fn safe_file_names_10000() {
    let mut r = Rng::new(std::env::var("TR_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(424242));
    let mut shapes = std::collections::HashSet::new();
    let n = std::env::var("TR_N").ok().and_then(|v| v.parse().ok()).unwrap_or(10_000u64);
    for _ in 0..n {
        let k = r.range(1, 6);
        let mut s = String::new();
        let mut kinds = vec![];
        for _ in 0..k {
            let i = r.range(0, PARTS.len() as u64 - 1) as usize;
            kinds.push(i.min(9));
            s.push_str(PARTS[i]);
            if r.chance(40) { s.push(' '); }
        }
        if r.chance(10) { s = s.repeat(20); }
        shapes.insert((k, kinds.iter().max().copied()));
        let f = transcriber_desk::safe_file_name(&s);
        assert!(!f.is_empty() && f.chars().count() <= 120, "{s:?} → {f:?}");
        assert!(!f.chars().any(|c| "<>:\"/\\|?*".contains(c) || c.is_control()), "{s:?} → {f:?}");
        assert!(!f.ends_with('.') && !f.ends_with(' ') && f.trim() == f, "{s:?} → {f:?}");
        // the user's own words are kept (only the forbidden characters change)
        let keep: String = s.chars().filter(|c| c.is_alphanumeric()).take(20).collect();
        let got: String = f.chars().filter(|c| c.is_alphanumeric()).collect();
        // (a name over 120 characters is cut, so only the letters that fit are compared: test corrected 2026-12-07)
        let keep: String = keep.chars().take(got.chars().count()).collect();
        assert!(got.starts_with(&keep) || keep.is_empty() || f == "Transcript", "{s:?} → {f:?}");
    }
    println!("safe names: {n}, shapes {}", shapes.len());
}

#[test]
fn real_recording_end_to_end() {
    // SA_ASR_URL=http://127.0.0.1:PORT (llama.cpp router with the speech model as "speech"), SA_ASR_WAV=<a clip>
    let (Ok(url), Ok(clip)) = (std::env::var("SA_ASR_URL"), std::env::var("SA_ASR_WAV")) else { return };
    let port: u16 = url.rsplit(':').next().unwrap().trim_end_matches('/').parse().unwrap();
    let d = tmp("real");
    let t = desk(&d);
    let mut it = t.add(&[std::path::PathBuf::from(clip)], "screen", 1).remove(0);
    assert!(t.read_sound(&mut it).unwrap());
    let mut heard = 0;
    t.write(&mut it, port, None, &mut |p| { if p["piece"].is_object() { heard += 1; } }).unwrap();
    println!("{} lines, {heard} heard live: {:?}", it.lines.len(), it.lines.iter().map(|l| (&l.text, l.sure)).collect::<Vec<_>>());
    assert!(!it.lines.is_empty() && heard == it.lines.len());
}

// ---------- TR-U2: the recordings' text given to the chat's model ----------
#[test]
fn heard_note_examples() {
    let it = Item { id: "t1".into(), name: "Site call 07-12".into(), seconds: 27.0, model: "Qwen3-ASR 1.7B Q8_0".into(),
        lines: vec![line(0.0, 6.2, "يا باشمهندس الونش الـ 100 طن وصل الموقع", "Speaker 1"), Line { sure: false, ..line(21.0, 27.0, "OK, I'll send the photos in 10 minutes", "Speaker 2") },
            Line { doubt: vec![1, 4], ..line(27.0, 29.0, "يا هاني ، المطبخ بكرة", "") }],
        names: [("Speaker 1".to_string(), "Hany".to_string())].into(), ..Default::default() };
    let h = transcriber_desk::Heard::of(&it);
    let n = transcriber_desk::heard_note(&[h.clone()]);
    assert!(n.contains("\nRecording \"Site call 07-12\" (0:27):\n[0:00] Hany: يا باشمهندس الونش الـ 100 طن وصل الموقع\n[0:21] Speaker 2: OK, I'll send the photos in 10 minutes (not sure)\n[0:27] يا هاني ، المطبخ بكرة (not sure of: هاني, بكرة)\n"), "{n}");
    assert!(n.contains("do not repeat it") && n.contains("(not sure)"));
    assert_eq!(transcriber_desk::heard_note(&[]), "");
    // an old saved chat (no "heard") still opens; a new one keeps it
    let t: superapp_desktop_lib::chats::SavedTurn = serde_json::from_str(r#"{"user":"x","answer":"y"}"#).unwrap();
    assert!(t.heard.is_empty());
    let t2 = superapp_desktop_lib::chats::SavedTurn { heard: vec![h.clone()], ..t };
    let back: superapp_desktop_lib::chats::SavedTurn = serde_json::from_str(&serde_json::to_string(&t2).unwrap()).unwrap();
    assert_eq!(back.heard, vec![h]);
}

const WORDS: [&str; 16] = ["الونش", "وصل", "١٢٠ طن", "OK", "photos", "تمام", "  ", "\u{200f}", "😀", "outrigger", "ألواح 1.2 × 1.2", "إن شاء الله", "\"quoted\"", "line\nbreak", "(not sure)", "[0:13]"];

#[test]
fn heard_note_10000() {
    let mut r = Rng::new(std::env::var("TR_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(8080));
    let n = std::env::var("TR_N").ok().and_then(|v| v.parse().ok()).unwrap_or(10_000u64);
    let mut shapes = std::collections::HashSet::new();
    for _ in 0..n {
        let recs = r.range(1, 3) as usize;
        let mut hs = vec![];
        let big = r.chance(3);
        for k in 0..recs {
            let count = if big { r.range(2000, 6000) } else { r.range(0, 30) } as usize;
            let mut t = 0.0;
            let mut lines = vec![];
            for _ in 0..count {
                let words: Vec<&str> = (0..r.range(1, 8)).map(|_| WORDS[r.range(0, WORDS.len() as u64 - 1) as usize]).collect();
                let d = r.range(1, 280) as f64 / 10.0;
                let sp = ["", "Speaker 1", "Speaker 2", "Speaker 3"][r.range(0, 3) as usize];
                let text = words.join(" ");
                let n = text.split_whitespace().count();
                let doubt: Vec<usize> = if n > 0 && r.chance(30) { (0..n).filter(|_| r.chance(25)).collect() } else { vec![] };
                lines.push(Line { start: t, end: t + d, text, sure: r.chance(80), language: String::new(), speaker: sp.into(), doubt });
                t += d;
            }
            let mut names = std::collections::BTreeMap::new();
            if r.chance(50) { names.insert("Speaker 1".to_string(), "Hany".to_string()); }
            hs.push(transcriber_desk::Heard { id: format!("t{k}"), name: format!("Rec {k}"), seconds: t, lines, names, model: "m".into(), cut_short: r.chance(10) });
        }
        let note = transcriber_desk::heard_note(&hs);
        // every line given (until the cap) exactly once, in order, with its own time, speaker and (not sure) flag
        let body: usize = note.lines().filter(|l| l.starts_with('[')).map(|l| l.chars().count() + 1).sum();
        assert!(body <= transcriber_desk::HEARD_CHARS + 2000, "too long: {body}");
        let mut pos = 0;
        let mut cut = false;
        'all: for h in &hs {
            for l in &h.lines {
                let w = h.names.get(&l.speaker).cloned().unwrap_or_else(|| l.speaker.clone());
                let ws: Vec<&str> = l.text.split_whitespace().collect();
                let tag = if !l.sure { " (not sure)".to_string() } else if l.doubt.is_empty() { String::new() }
                    else { format!(" (not sure of: {})", l.doubt.iter().map(|&i| ws[i]).collect::<Vec<_>>().join(", ")) };
                let want = format!("[{}] {}{}{}\n", transcriber_desk::stamp(l.start, false), if w.is_empty() { String::new() } else { format!("{w}: ") }, l.text, tag);
                match note[pos..].find(&want) {
                    Some(i) => pos += i + want.len(),
                    None => {
                        assert!(note[pos..].contains(&format!("(the rest, from {}, is left out here", transcriber_desk::stamp(l.start, false))), "line lost: {want:?}");
                        cut = true;
                        break 'all;
                    }
                }
            }
        }
        assert_eq!(cut, note.contains("is left out here"));
        if !cut { assert_eq!(note.matches("\nRecording \"").count(), hs.len()); }
        shapes.insert((recs, big, cut, hs.iter().any(|h| h.cut_short), hs.iter().any(|h| h.lines.is_empty())));
    }
    println!("heard notes: {n}, shapes {}", shapes.len());
}
