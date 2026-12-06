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

## GitHub builds

Run the **Android build** workflow manually to download a debug APK from the run's artifacts. Pushing a version tag of the form `vX.Y.Z` builds and verifies both APKs, then attaches them to the GitHub Release. Version codes use `X × 1,000,000 + Y × 1,000 + Z`.

Before a signed release, generate a dedicated Android PKCS#12 keystore and keep a backup outside the repo. Set the repository variable `MPC_SIGNING_KEY_ALIAS` and the Actions secrets `MPC_KEYSTORE_BASE64`, `MPC_SIGNING_STORE_PASSWORD`, and `MPC_SIGNING_KEY_PASSWORD`. The workflow reconstructs the keystore in its temporary directory. A local `assembleRelease` without signing credentials produces an unsigned APK.

See [Android port notes](docs/android-port.md) for provenance and the release asset naming convention.
