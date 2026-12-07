[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [string] $Tag,

    [string] $SigningDirectory = $env:MPC_SIGNING_DIRECTORY
)

$ErrorActionPreference = 'Stop'
if ($Tag -cnotmatch '^v(0|[1-9][0-9]{0,3})\.(0|[1-9][0-9]{0,2})\.(0|[1-9][0-9]{0,2})$') {
    throw 'Use a vX.Y.Z release tag with minor and patch between 0 and 999.'
}
$versionName = $Tag.Substring(1)
$versionCode = [int]$Matches[1] * 1000000 + [int]$Matches[2] * 1000 + [int]$Matches[3]
if ($versionCode -lt 1 -or $versionCode -gt 2100000000) { throw 'Version code outside Android limits.' }
if (!$SigningDirectory) { throw 'The runner signing directory is missing.' }

$signingStore = Join-Path $SigningDirectory 'release.p12'
$passwordPath = Join-Path $SigningDirectory 'password.dpapi'
$apkSigner = Join-Path $env:ANDROID_HOME 'build-tools/36.0.0/apksigner.bat'
foreach ($path in $signingStore, $passwordPath, $apkSigner) {
    if (!(Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing release build dependency: $path" }
}
foreach ($cmd in 'cargo', 'cargo-ndk') {
    if (!(Get-Command $cmd -ErrorAction SilentlyContinue)) { throw "Missing release build tool on PATH: $cmd" }
}

Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    & cargo test
    if ($LASTEXITCODE) { throw 'Rust test suite failed.' }

    $output = New-Item -ItemType Directory -Force -Path "build/release-assets/$Tag"

    # Build standalone portable Windows executable
    try {
        $env:MPC_VERSION_NAME = $versionName
        $env:MPC_VERSION_CODE = "$versionCode"
        $env:MPC_RELEASE_BUILD = '1'
        & cargo build --release --bin MagicPizzaCats --target x86_64-pc-windows-msvc
        if ($LASTEXITCODE) { throw 'Windows release build failed.' }
    } finally {
        Remove-Item Env:MPC_VERSION_NAME,Env:MPC_VERSION_CODE,Env:MPC_RELEASE_BUILD -ErrorAction SilentlyContinue
    }

    $winSrc = 'target/x86_64-pc-windows-msvc/release/MagicPizzaCats.exe'
    $winDst = Join-Path $output.FullName "MagicPizzaCats-Windows-$Tag.exe"
    Copy-Item -LiteralPath $winSrc -Destination $winDst -Force
    $header = [System.IO.File]::ReadAllBytes($winDst)
    if ($header.Length -lt 64 -or $header[0] -ne 0x4D -or $header[1] -ne 0x5A) {
        throw "Windows release binary verification failed: $winDst"
    }

    # Build signed Android release APK and debug APK
    $password = Get-Content -LiteralPath $passwordPath -Raw | ConvertTo-SecureString
    try {
        $env:MPC_SIGNING_STORE = $signingStore
        $env:MPC_SIGNING_KEY_ALIAS = 'magic-pizza-cats'
        $env:MPC_SIGNING_STORE_PASSWORD = [Net.NetworkCredential]::new('', $password).Password
        $env:MPC_SIGNING_KEY_PASSWORD = $env:MPC_SIGNING_STORE_PASSWORD
        & ./gradlew.bat --no-daemon --console=plain assembleDebug assembleRelease "-PversionName=$versionName" "-PversionCode=$versionCode"
        if ($LASTEXITCODE) { throw 'Android release build failed.' }
    } finally {
        $password.Dispose()
        Remove-Item Env:MPC_SIGNING_STORE,Env:MPC_SIGNING_KEY_ALIAS,Env:MPC_SIGNING_STORE_PASSWORD,Env:MPC_SIGNING_KEY_PASSWORD -ErrorAction SilentlyContinue
    }

    $androidBase = Join-Path $output.FullName "MagicPizzaCats-Android-$Tag"
    Copy-Item -LiteralPath 'app/build/outputs/apk/release/app-release.apk' -Destination "$androidBase.apk" -Force
    Copy-Item -LiteralPath 'app/build/outputs/apk/debug/app-debug.apk' -Destination "$androidBase-debug.apk" -Force
    foreach ($apk in "$androidBase.apk", "$androidBase-debug.apk") {
        & $apkSigner verify --print-certs $apk
        if ($LASTEXITCODE) { throw "APK signature verification failed: $apk" }
    }
} finally {
    Pop-Location
}
