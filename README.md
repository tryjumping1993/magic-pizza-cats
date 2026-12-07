# Magic Pizza Cats

Magic Pizza Cats is a pure-Rust deck-builder for **Windows** and **Android** with a five-act offline Adventure and two-player online Duels.

- **Adventure** uses a starter or saved custom deck. The game saves your current run locally.
- **Decks** opens the collection and deck builder. Save 16 cards, including 6–10 Pantry cards, for either mode.
- **Duel** lets one player host and share a room code. The second player joins with their own deck. The host validates moves, and each player sees only their own hand.
- **Help** covers combat, deck limits, and the five ingredient mana colors. Pantry cards create colored Heat and the oven supplies one wild mana each turn.

Duels use pure-Rust WebRTC (`webrtc-rs`) with PeerJS Cloud (`0.peerjs.com`) for signaling, enabling cross-platform Windows and Android matches. A match ends when its peer connection closes.

## Build and install

Install Rust (stable with `x86_64-pc-windows-msvc`, `aarch64-linux-android`, and `x86_64-linux-android` targets), `cargo-ndk`, Visual Studio Build Tools (MSVC), JDK 21, Android SDK Platform 36, Android SDK Build Tools 36.0.0, and an Android NDK. Set `JAVA_HOME` and `ANDROID_HOME` for Android builds. The Android app runs on Android 8.0 (API 26) and newer with OpenGL ES 3.0.

From the repository root on Windows:

```powershell
cargo test
cargo build --release --bin MagicPizzaCats
.\gradlew.bat assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

The standalone portable Windows executable is written to `target/release/MagicPizzaCats.exe`.

## Project layout

- `src/engine/` contains the pure-Rust card engine (91 cards, 5 acts, 19 relics, 13 events, 10 dark Walkers), deck library, combat rules, save migration, and Duel state machine.
- `src/art/` contains the deterministic 16-bit procedural pixel art rasterizer (all 92 card artworks, 47 foe/boss artworks, 15 scenes, 17 UI glyphs, bloom compositor, and `egui` GPU texture atlas).
- `src/ui/` contains the native `egui`/`eframe` user interface and HD-2D combat motion engine.
- `src/audio.rs` contains the procedural `cpal` SFX synthesizer.
- `src/net/` contains PeerJS Cloud WebSocket signaling and WebRTC DataChannel networking for online Duels.
- `src/updater/` and `src/platform/` contain the GitHub Releases in-app updater and Windows/Android OS integrations (including Android JNI APK verification and installer launch).
- `app/` contains the minimal Android `NativeActivity` + `FileProvider` Gradle wrapper and adaptive launcher icons.
- `assets/` contains the embedded TTF fonts (`Jersey 15`, `Press Start 2P`, `Silkscreen`) and Windows/window icon assets.
- `tests/` contains the Rust integration test suite for the game engine, procedural art coverage, and GitHub release updater.

Saves and settings are stored locally (`%LOCALAPPDATA%\MagicPizzaCats` on Windows; internal app storage on Android).

## In-app updates

Release builds on both **Windows** and **Android** check the public GitHub Releases feed on startup. After a successful check, automatic checks pause for six hours. When a newer release is available, the app downloads and verifies the platform release binary (`MagicPizzaCats-Windows-vX.Y.Z.exe` or `MagicPizzaCats-Android-vX.Y.Z.apk`) via SHA-256 in the background.

- On **Windows**, clicking **Install update** swaps the executable in place and restarts into the new version.
- On **Android**, the updater also verifies the APK's package name, version code, and signing certificate via Android's `PackageManager` before opening Android's installer.

Settings also has **Check now**.

## GitHub builds and releases

Use the **Dev build** workflow (`android.yml`) to build a Windows dev `.exe` and an Android debug `.apk` on a GitHub-hosted Windows runner.

A push of a version tag such as `v0.2.0` automatically builds on the self-hosted Windows runner and publishes a GitHub Release with:
- `MagicPizzaCats-Windows-vX.Y.Z.exe` (standalone portable executable)
- `MagicPizzaCats-Android-vX.Y.Z.apk` (signed release APK)
- `MagicPizzaCats-Android-vX.Y.Z-debug.apk` (debug APK)

Version codes use `X × 1,000,000 + Y × 1,000 + Z`.

On the release PC, re-run `scripts/setup-runner.ps1` from PowerShell 7 after upgrading to Rust so the runner's `runner-paths.json` includes `.cargo\bin` (`cargo`, `rustc`, `cargo-ndk`).

See [Release runner](docs/release-runner.md) for maintenance and signing-key backup. See [Android & Windows port notes](docs/android-port.md) for provenance and artifact naming conventions.
