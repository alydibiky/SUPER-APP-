# Android build: the short guide (Task 13 probe, 2026-12-08)

The probe proves the phone app can be built: Tauri 2 (same versions as the desktop app) + `app/phonelink`
(iroh 1.6.0) for Ali's Honor phone (Android, arm64). It is **not** the phone app: one screen, one command
(`probe_read_qr`), which runs `superapp_phonelink::pairing::read_qr` on a fixed QR text.
Times are from the cloud test box (4 CPUs), not the PX13.

## 1. Tools (once; about 2.4 GB on disk, 23 s to install here)
| Part | Exact version | Licence | Inside the APK? |
|---|---|---|---|
| Android command-line tools | `commandlinetools-linux-17093898_latest.zip` (sha256 `c71a5ad0…20da9d3`) | Android SDK terms | no (build only) |
| SDK platform | `platforms;android-37.0` (+ `android-36`, not needed) | Android SDK terms | no (compiled against) |
| Build-tools | `build-tools;37.0.0` (+ 36.1.0) | Android SDK terms / Apache-2.0 | no |
| NDK | `ndk;28.2.13676358` | Apache-2.0 + LLVM licence | **libc++ is not used**; only system libraries are linked (libc, libm, libdl, liblog, libandroid: on the phone already) |
| Rust target | `rustup target add aarch64-linux-android` (Rust 1.97.0) | MIT/Apache-2.0 | Rust std, inside the `.so` |
| Tauri CLI | `@tauri-apps/cli` 2.13.0 (npm, exact) | MIT/Apache-2.0 | no |
| Gradle / Android Gradle plugin | Gradle 9.9.2, AGP 9.5.2, Kotlin 2.2.10 (chosen by the Tauri template) | Apache-2.0 | no |
| AndroidX webkit 1.14.0, appcompat 1.7.1, activity-ktx 1.10.1, lifecycle-process 2.10.0; Material 1.12.0 | pinned by the template | Apache-2.0 | **yes** (small Java/Kotlin libraries) |

```bash
export ANDROID_HOME=/opt/android-sdk
mkdir -p $ANDROID_HOME/cmdline-tools && cd /tmp
curl -sSfLo clt.zip https://dl.google.com/android/repository/commandlinetools-linux-17093898_latest.zip
unzip -q clt.zip -d $ANDROID_HOME/cmdline-tools && mv $ANDROID_HOME/cmdline-tools/cmdline-tools $ANDROID_HOME/cmdline-tools/latest
$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager "platforms;android-37.0" "build-tools;37.0.0" "platform-tools" "ndk;28.2.13676358"
rustup target add aarch64-linux-android
```
On Windows (the PX13) the same parts come from Android Studio's SDK Manager, or the same `sdkmanager` lines.

## 2. The environment for every build
```bash
export ANDROID_HOME=/opt/android-sdk NDK_HOME=$ANDROID_HOME/ndk/28.2.13676358
export TC=$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin
export CC_aarch64_linux_android=$TC/aarch64-linux-android24-clang AR_aarch64_linux_android=$TC/llvm-ar
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$TC/aarch64-linux-android24-clang
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0   # keeps target/ small
```
`24` = Android 7.0, the lowest Android the Tauri template allows (`minSdk = 24`); Ali's Honor is far newer.

## 3. Proof 1: the phone link cross-compiles ✅
```bash
cd app/phonelink
cargo build --target aarch64-linux-android                 # 55.1 s (fresh), iroh 1.6.0 + ring 0.17.14 included
cargo test --no-run --target aarch64-linux-android         # +2.1 s: all 6 test programs (5 test files + unit tests) LINK as Android arm64 programs
cargo build --release --target aarch64-linux-android       # 1 min 52.9 s
```
`file` on a test program: `ELF 64-bit LSB pie executable, ARM aarch64 … interpreter /system/bin/linker64`.
ring's C/assembly parts were built by the NDK's clang (the only part that needs `CC_aarch64_linux_android`).

## 4. Proof 2: the Tauri app → debug APK ⚠ Rust part done, Gradle step blocked here
```bash
cd app/mobile-probe && npm install                          # @tauri-apps/cli 2.13.0
npx tauri android init --ci --skip-targets-install          # 0.3 s: writes src-tauri/gen/android (committed)
npx tauri android build --debug --apk --target aarch64 --ci
```
- The Rust part **built**: `libsuperapp_mobile_probe_lib.so` (tauri 2.13.0 + wry + superapp_phonelink) in 1 min 29 s.
- The **Gradle** step then failed in this cloud box: Maven Central answers `429 Too Many Requests` to Gradle for
  `kotlin-gradle-plugin-annotations-2.4.21.pom` / `kotlin-gradle-plugins-bom-2.4.21.pom` (the same files download
  fine with curl). 5 retries with one Gradle worker: the same file failed each time. Pointing Gradle at another
  copy of Maven Central was refused by the box's safety check, so it was not done.
  → **Not a problem in the project**: on the PX13 (or any normal network) this step downloads the Gradle plugins once.
- Next try (PX13 or a box without the limit): the same three commands; the APK appears at
  `src-tauri/gen/android/app/build/outputs/apk/arm64/debug/app-arm64-debug.apk`.
  Install on the Honor (only with Ali's OK): `adb install -r app-arm64-debug.apk` (USB debugging on).

## 5. Proof 3: sizes
| File | Size |
|---|---|
| `.so`, debug (no debug info) | 24.9 MB (12.9 MB stripped) |
| `.so`, release | 15.4 MB → **9.3 MB stripped** → about **3.5 MB compressed** (what the APK adds) |
| APK | not made here (step 4); expected ≈ 3.5 MB `.so` + ≈ 2–4 MB AndroidX/resources (estimate, to measure) |

## 6. What to do next (main session)
1. Run step 4 where Maven Central answers Gradle; write the APK size.
2. Make the real phone app the same way, reusing `app/desktop/src` React screens in phone mode (Tauri 2 mobile
   loads the same web UI), with `superapp_phonelink` as the client side of the link.
3. Signing: a debug APK is signed with a throw-away debug key (fine for Ali's own phone). A release key is a
   secret: never committed, never changed once used.
