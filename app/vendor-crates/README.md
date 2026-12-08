# Kept copies of Rust libraries (CLAUDE.md → Building: keep a copy of each important project)

Each file is the exact `.crate` Cargo downloads for the version locked in `Cargo.lock` (same SHA-256 as the
`checksum` line there), so the app can still be built if the original disappears.

| Library | Version | Licence | Used for | From |
|---|---|---|---|---|
| opus-pure | 0.2.6 | BSD-3-Clause (`licenses/opus-pure/`) | Reading WhatsApp/Telegram voice notes (.opus) in the Transcriber (`app/engine/src/audio.rs`) | https://crates.io/crates/opus-pure · https://github.com/stephenberry/opus-pure |
| iroh, iroh-base, iroh-relay | 1.6.0 | MIT OR Apache-2.0 (`licenses/iroh*/`; texts from the iroh repository at tag v1.6.0, which the .crate files leave out; parts derived from Tailscale: BSD-3-Clause, `LICENSE-BSD3`) | The phone link: encrypted connection dialled by public key, direct on Wi-Fi, relay when away (`app/phonelink/src/link.rs`) | https://crates.io/crates/iroh · https://github.com/n0-computer/iroh |
| noq, noq-proto, noq-udp | 1.6.0 | MIT OR Apache-2.0 (`licenses/noq*/`) | iroh's QUIC (the encrypted transport under the phone link) | https://crates.io/crates/noq · https://github.com/n0-computer/noq |
| qrcode | 0.15.0 | MIT OR Apache-2.0 (`licenses/qrcode/`) | The QR code on Settings → Phone link, drawn as SVG (`app/desktop/src-tauri/src/phone_app.rs`) | https://crates.io/crates/qrcode · https://github.com/kennytm/qrcode-rust |

| base64 | 0.22.1 | MIT OR Apache-2.0 (`licenses/base64/`) | Voice notes from the phone arrive as base64 inside the link's JSON (`app/desktop/src-tauri/src/phone_app.rs`) | https://crates.io/crates/base64 · https://github.com/marshallpierce/rust-base64 |
| unicode-normalization | 0.1.26 | MIT OR Apache-2.0; Unicode data under the Unicode licence (`licenses/unicode-normalization/`) | The phone's offline search cleans letters the same way as the laptop's libraries (`app/phonelink/src/offline.rs`) | https://crates.io/crates/unicode-normalization · https://github.com/unicode-rs/unicode-normalization |
To build from a kept copy: unpack it into a folder and point Cargo at it with a `[patch.crates-io]` entry
(`opus-pure = { path = "<folder>" }`).
