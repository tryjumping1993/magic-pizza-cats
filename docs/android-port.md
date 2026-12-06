# Android port

The standalone Android app was started from web-game commit `ec85b091f788031367f6cb105cd08e2f0c5ad1bf`. It includes the later turn, Walker, and phone-layout changes after the game was renamed in `65c760f5`.

The Android activity bundles the same card rules, act data, artwork, and renderer. Kitchen-ticket rewards, server saves, and the shared Ganondough raid were removed. Ganondough characters present in the five-act campaign remain part of the game. The same local save key is used. Version 5 Adventure saves migrate to colored mana without restarting the current fight.

Back closes settings, Walker details, or the deck drawer first. On the road map it opens a pause screen with **Resume Run**. Back from the pause screen or from a battle with no active selection opens Android's exit confirmation. The viewport adjusts with orientation, and the screen stays awake while the game is open.

Version-tag builds use the dedicated local Windows runner. Manual debug builds use GitHub-hosted Windows runners. The repository and its clone under the standard `Z:\Programming` root are discoverable by Cartridge. For a `v0.1.0` tag the release assets are `MagicPizzaCats-Android-v0.1.0.apk` and `MagicPizzaCats-Android-v0.1.0-debug.apk`. Android verifies application signatures during upgrades. Debug and release APKs use different signing keys.

The bundled Jersey 15, Press Start 2P, and Silkscreen fonts come from [Google Fonts](https://github.com/google/fonts/tree/4662aa00aa3cbe69de11428b65ead922c2ab9683/ofl). Each font family includes its SIL Open Font License next to the font files.
