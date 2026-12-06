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

Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    node --test
    if ($LASTEXITCODE) { throw 'Game tests failed.' }

    $password = Get-Content -LiteralPath $passwordPath -Raw | ConvertTo-SecureString
    try {
        $env:MPC_SIGNING_STORE = $signingStore
        $env:MPC_SIGNING_KEY_ALIAS = 'magic-pizza-cats'
        $env:MPC_SIGNING_STORE_PASSWORD = [Net.NetworkCredential]::new('', $password).Password
        $env:MPC_SIGNING_KEY_PASSWORD = $env:MPC_SIGNING_STORE_PASSWORD
        & ./gradlew.bat --no-daemon --console=plain testDebugUnitTest assembleDebug assembleRelease "-PversionName=$versionName" "-PversionCode=$versionCode"
        if ($LASTEXITCODE) { throw 'Android release build failed.' }
    } finally {
        $password.Dispose()
        Remove-Item Env:MPC_SIGNING_STORE,Env:MPC_SIGNING_KEY_ALIAS,Env:MPC_SIGNING_STORE_PASSWORD,Env:MPC_SIGNING_KEY_PASSWORD -ErrorAction SilentlyContinue
    }

    $output = New-Item -ItemType Directory -Force -Path "build/release-assets/$Tag"
    $base = Join-Path $output.FullName "MagicPizzaCats-Android-$Tag"
    Copy-Item -LiteralPath 'app/build/outputs/apk/release/app-release.apk' -Destination "$base.apk" -Force
    Copy-Item -LiteralPath 'app/build/outputs/apk/debug/app-debug.apk' -Destination "$base-debug.apk" -Force
    foreach ($apk in "$base.apk", "$base-debug.apk") {
        & $apkSigner verify --print-certs $apk
        if ($LASTEXITCODE) { throw "APK signature verification failed: $apk" }
    }
} finally {
    Pop-Location
}
