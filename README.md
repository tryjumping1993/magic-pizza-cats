# Magic Pizza Cats

An offline Android deck-builder. Pick a starter deck, stock Pantry cards to grow your oven's Heat, and battle rival pizzerias across five branching acts.

## Build and install

Install JDK 21, Android SDK Platform 36, Android SDK Build Tools 36.0.0, and Node.js 24. Set `JAVA_HOME` and `ANDROID_HOME` for the local toolchain. The app runs on Android 8.0 (API 26) and newer with an up-to-date Android System WebView.

From the repository root on Windows:

```powershell
node --test
.\gradlew.bat testDebugUnitTest assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Use `./gradlew` on macOS or Linux. The Gradle wrapper downloads Gradle on the first run.

## Project layout

- `app/src/main/assets/game/` contains the game engine, five acts, renderer, procedural sprites, and standalone web entry point.
- `app/src/main/kotlin/` contains the Android activity. It serves packaged game assets through AndroidX WebKit and handles the immersive window and Back button.
- `tests/` contains the Node.js rules and renderer suite.
- `docs/icon/` contains the 512px launcher artwork. To regenerate it and the adaptive-icon resources, run `python scripts/generate-icon.py` with Pillow installed.

Android saves the current run and settings in the app's WebView storage. They persist when the app is closed and reopened. Clearing app data removes those saves.

## GitHub builds and releases

Use the **Android build** workflow to build a debug APK on a GitHub-hosted Windows runner. Download the APK from the run's artifacts.

A push of a version tag such as v0.1.0 automatically builds on the self-hosted Windows runner and publishes a GitHub Release with the signed release APK and a debug APK. Version codes use X × 1,000,000 + Y × 1,000 + Z. The tag must include the release workflow.

On the release PC, run scripts/setup-runner.ps1 from PowerShell 7 to provision the dedicated runner with the existing JDK, Android SDK, and Node.js. Its Windows scheduled task starts at sign-in. The runner accepts version-tag pushes for this repository and workflow.

See [Release runner](docs/release-runner.md) for maintenance and signing-key backup. See [Android port notes](docs/android-port.md) for provenance and the artifact naming convention.
