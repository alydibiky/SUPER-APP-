# The phone app (Ali's U5, U6, U7, OK 2026-12-08)

- Screens: `app/desktop/src/MobileApp.tsx` (the laptop app's own code, built with `--mode phone`; preview in a
  browser with `?phone`). Screenshots: `docs/img/mobile_*`.
- The phone's side: `app/phonelink/src/phone_side.rs` (`PhoneCore` + `pump`), tested in
  `app/phonelink/tests/phone_side.rs` (10,000 random days + held-out) and `phone_side_link.rs` (the real link).
- This folder: the Tauri shell (`src-tauri/src/lib.rs`): the `mobile_*` commands and the quiet send loop.

## Build the Android app (on the PX13)
Follow `app/mobile-probe/GUIDE.md` steps 1–2 (tools), then:
```bash
cd app/mobile && npx --yes @tauri-apps/cli@2.13.0 android init --ci --skip-targets-install
npx --yes @tauri-apps/cli@2.13.0 android build --debug --apk --target aarch64 --ci
```
The cloud box can't do the Gradle step (Maven Central answers 429 there), so the first APK is built on the PX13.

## Still open
- Status line says "Connected" or "No line"; Wi-Fi vs tunnel (U4) needs iroh's path info, checked on real devices.
- Pairing: scan the QR (camera screen next); the 6-digit code alone works only for a laptop paired before (U2,
  finding the laptop by itself, was not picked).
- Photos and Files (U6: "next").
