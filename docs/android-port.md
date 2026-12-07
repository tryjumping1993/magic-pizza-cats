# Android & Windows Rust port

Magic Pizza Cats was originally ported to Android from web-game commit `ec85b091f788031367f6cb105cd08e2f0c5ad1bf` and has now been converted to a pure-Rust native application targeting both **Windows** (`x86_64-pc-windows-msvc`) and **Android** (`arm64-v8a` + `x86_64` via `NativeActivity`).

The Rust port preserves all 91 cards, 5 acts, 19 relics, 13 mystery-order events, 10 dark Walkers, 142+ procedural 16-bit two-frame pixel artworks, procedural SFX synthesis, PeerJS/WebRTC online Duels (`PROTOCOL = 1`), and save migration from version 5 / earlier saves.

Escape / Android Back closes modals, Walker details, or the deck drawer first. On the road map it opens a pause screen with **Resume Run**. Back from the home screen opens an exit confirmation.

Version-tag builds use the dedicated local Windows runner. Manual dev builds use GitHub-hosted Windows runners. For a `v0.2.0` tag the release assets are:
- `MagicPizzaCats-Windows-v0.2.0.exe`
- `MagicPizzaCats-Android-v0.2.0.apk`
- `MagicPizzaCats-Android-v0.2.0-debug.apk`

Android keeps `applicationId = "com.tryjumping1993.magicpizzacats"` and the same `release.p12` keystore so existing Android installations upgrade in place.

The bundled Jersey 15, Press Start 2P, and Silkscreen fonts come from [Google Fonts](https://github.com/google/fonts/tree/4662aa00aa3cbe69de11428b65ead922c2ab9683/ofl). Each font family includes its SIL Open Font License next to the font files in `assets/fonts/`.
