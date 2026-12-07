# Release runner

GitHub sends version-tag pushes to the repository runner labeled `magic-pizza-cats-release`. The Windows task `MagicPizzaCats-GitHub-Runner` starts it when the runner account signs in. If the PC is offline or signed out, GitHub queues the build until the runner reconnects. See the [runner status](https://github.com/tryjumping1993/magic-pizza-cats/settings/actions/runners) and [release workflow runs](https://github.com/tryjumping1993/magic-pizza-cats/actions/workflows/release.yml).

The job runs `cargo test`, builds the standalone portable Windows executable (`MagicPizzaCats-Windows-vX.Y.Z.exe`), builds both Android APKs (via `cargo-ndk` + Gradle), and verifies all outputs before publication. The release APK uses the app's dedicated keystore (`release.p12`). The debug APK uses the runner's Android debug key. Android requires the same signing certificate for an in-place upgrade.

The repository requires approval for fork-contributor workflows. The runner also checks the repository, workflow path, and version-tag push before running workflow steps. Manual dev builds run on GitHub-hosted Windows.

## Local signing files

The default install stores `release.p12` and `password.dpapi` in `Z:\magic-pizza-cats-runner\signing`. The password file can be decrypted by the Windows account on this PC that created it. The signing files stay outside the repository.

Back up the release key before distributing the first APK. To make a copy you can restore on another PC, run the following from PowerShell 7 as the runner account. Choose a new file on your backup storage, then enter a new backup password when prompted. Save that password separately from the backup file.

```powershell
$signing = 'Z:\magic-pizza-cats-runner\signing'
$backup = Read-Host 'Path for a new backup .p12 file'
if (!$backup -or (Test-Path -LiteralPath $backup)) { throw 'Choose a new backup file.' }
$sourcePassword = Get-Content -Raw (Join-Path $signing 'password.dpapi') | ConvertTo-SecureString
try {
    $env:MPC_BACKUP_SOURCE_PASSWORD = [Net.NetworkCredential]::new('', $sourcePassword).Password
    & 'Z:\jdk\bin\keytool.exe' -importkeystore -srckeystore (Join-Path $signing 'release.p12') -srcstoretype PKCS12 -srcstorepass:env MPC_BACKUP_SOURCE_PASSWORD -srcalias magic-pizza-cats -destkeystore $backup -deststoretype PKCS12
    if ($LASTEXITCODE) { throw 'Signing-key backup failed.' }
} finally {
    $sourcePassword.Dispose()
    Remove-Item Env:MPC_BACKUP_SOURCE_PASSWORD -ErrorAction SilentlyContinue
}
```

For a local release build without publishing, run `scripts/build-release.ps1 -Tag v0.2.0 -SigningDirectory Z:\magic-pizza-cats-runner\signing`. It writes the verified Windows `.exe` and Android `.apk` files under `build/release-assets/v0.2.0/`. It does not create a Git tag.
