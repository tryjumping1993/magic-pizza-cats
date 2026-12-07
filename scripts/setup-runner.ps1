# Requires GitHub CLI authorization for the app repository and installed Rust + Android toolchains.
[CmdletBinding()]
param(
    [string] $RunnerRoot = 'Z:\magic-pizza-cats-runner',
    [string] $JavaHome = 'Z:\jdk',
    [string] $AndroidHome = 'Z:\android-sdk',
    [string] $CargoBin = (Join-Path $env:USERPROFILE '.cargo\bin'),
    [string] $PowerShell = 'Z:\pb\pwsh\pwsh.exe'
)

$ErrorActionPreference = 'Stop'
$repo = 'tryjumping1993/magic-pizza-cats'
$label = 'magic-pizza-cats-release'
$runnerName = "$env:COMPUTERNAME-MagicPizzaCats"
$taskName = 'MagicPizzaCats-GitHub-Runner'
$tools = @(
    (Join-Path $env:ProgramFiles 'Git\cmd\git.exe')
    (Join-Path $env:ProgramFiles 'GitHub CLI\gh.exe')
    (Join-Path $CargoBin 'cargo.exe')
    (Join-Path $CargoBin 'rustc.exe')
    (Join-Path $CargoBin 'cargo-ndk.exe')
)

foreach ($path in @($PowerShell, "$JavaHome/bin/java.exe", "$JavaHome/bin/keytool.exe",
        "$AndroidHome/platforms/android-36/android.jar", "$AndroidHome/build-tools/36.0.0/apksigner.bat") + $tools) {
    if (!(Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing runner dependency: $path" }
}
if (!(Get-ChildItem (Join-Path $AndroidHome 'ndk') -Directory -ErrorAction SilentlyContinue)) {
    throw "Missing Android NDK under $AndroidHome/ndk"
}
$gh = $tools[1]

New-Item -ItemType Directory -Force -Path $RunnerRoot | Out-Null
$RunnerRoot = (Resolve-Path -LiteralPath $RunnerRoot).Path
$configDir = Join-Path $RunnerRoot 'config'
$runnerDir = Join-Path $RunnerRoot 'runner'
$signingDir = Join-Path $RunnerRoot 'signing'
$gradleDir = Join-Path $RunnerRoot 'gradle'
New-Item -ItemType Directory -Force -Path $configDir,$signingDir,$gradleDir | Out-Null

$existingTask = Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue
if ($existingTask -and $existingTask.Actions.Arguments -notlike "*$RunnerRoot\start-runner.ps1*") {
    throw "A task called $taskName already uses a different path."
}

# Require maintainer approval for workflow runs submitted from forks of this public repository.
& $gh api --method PUT "repos/$repo/actions/permissions/fork-pr-contributor-approval" -f approval_policy=all_external_contributors
if ($LASTEXITCODE) { throw 'Could not set the fork workflow approval policy.' }

if (!(Test-Path -LiteralPath (Join-Path $runnerDir 'bin/Runner.Listener.exe'))) {
    $release = & $gh api repos/actions/runner/releases/latest | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Could not find the latest Actions runner.' }
    $asset = @($release.assets | Where-Object name -match '^actions-runner-win-x64-[0-9.]+\.zip$')
    if ($asset.Count -ne 1 -or $asset[0].digest -notmatch '^sha256:([0-9a-f]{64})$') {
        throw 'Actions runner download is missing its SHA-256 checksum.'
    }
    $hash = $Matches[1]
    $archive = Join-Path $RunnerRoot $asset[0].name
    if (!(Test-Path -LiteralPath $archive)) { Invoke-WebRequest $asset[0].browser_download_url -OutFile $archive }
    if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne $hash) {
        throw 'Actions runner archive checksum mismatch.'
    }
    Expand-Archive -LiteralPath $archive -DestinationPath $runnerDir
}

# The signing key and its DPAPI-encrypted password are restricted to the runner account and SYSTEM.
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$permissions = [Security.AccessControl.DirectorySecurity]::new()
$permissions.SetAccessRuleProtection($true, $false)
foreach ($sid in @($identity.User, [Security.Principal.SecurityIdentifier]::new('S-1-5-18'))) {
    $permissions.AddAccessRule([Security.AccessControl.FileSystemAccessRule]::new(
        $sid, 'FullControl', 'ContainerInherit,ObjectInherit', 'None', 'Allow'))
}
[System.IO.FileSystemAclExtensions]::SetAccessControl((Get-Item -LiteralPath $signingDir), $permissions)

$key = Join-Path $signingDir 'release.p12'
$passwordPath = Join-Path $signingDir 'password.dpapi'
if ((Test-Path -LiteralPath $key) -and !(Test-Path -LiteralPath $passwordPath)) {
    throw 'The signing key already exists. Restore its password before continuing.'
}
if (!(Test-Path -LiteralPath $passwordPath)) {
    $password = [Convert]::ToHexString([Security.Cryptography.RandomNumberGenerator]::GetBytes(24))
    ConvertTo-SecureString $password -AsPlainText -Force | ConvertFrom-SecureString |
        Set-Content -LiteralPath $passwordPath -Encoding ascii -NoNewline
    $password = $null
}
if (!(Test-Path -LiteralPath $key)) {
    $candidate = Join-Path $signingDir ('new-' + [guid]::NewGuid() + '.p12')
    $securePassword = Get-Content -LiteralPath $passwordPath -Raw | ConvertTo-SecureString
    try {
        $env:MPC_SIGNING_STORE_PASSWORD = [Net.NetworkCredential]::new('', $securePassword).Password
        & "$JavaHome/bin/keytool.exe" -genkeypair -keystore $candidate -storetype PKCS12 -alias magic-pizza-cats -keyalg RSA -keysize 3072 -validity 10000 -dname 'CN=Magic Pizza Cats' -storepass:env MPC_SIGNING_STORE_PASSWORD -noprompt
        if ($LASTEXITCODE) { throw 'Could not generate the release signing key.' }
        Move-Item -LiteralPath $candidate -Destination $key
    } finally {
        Remove-Item Env:MPC_SIGNING_STORE_PASSWORD -ErrorAction SilentlyContinue
        $securePassword.Dispose()
        if (Test-Path -LiteralPath $candidate) { Remove-Item -LiteralPath $candidate }
    }
}

Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'require-release-tag.ps1') -Destination $configDir
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'start-runner.ps1') -Destination $RunnerRoot
$toolDirs = @($tools | ForEach-Object { Split-Path -Parent $_ } | Select-Object -Unique)
@{
    javaHome = $JavaHome
    androidHome = $AndroidHome
    gradleHome = $gradleDir
    toolDirectories = $toolDirs
} | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $configDir 'runner-paths.json') -Encoding utf8

$metadataPath = Join-Path $runnerDir '.runner'
if (!(Test-Path -LiteralPath $metadataPath)) {
    $token = & $gh api --method POST "repos/$repo/actions/runners/registration-token" --jq .token
    if ($LASTEXITCODE -or !$token) { throw 'Could not obtain a runner registration token.' }
    Push-Location -LiteralPath $runnerDir
    try {
        & ./config.cmd --unattended --url "https://github.com/$repo" --token $token --name $runnerName --labels $label --no-default-labels --work _work
        if ($LASTEXITCODE) { throw 'GitHub runner registration failed.' }
    } finally {
        Pop-Location
        $token = $null
    }
}
$metadata = Get-Content -LiteralPath $metadataPath -Raw | ConvertFrom-Json
if ($metadata.gitHubUrl -ne "https://github.com/$repo" -or $metadata.agentName -ne $runnerName) {
    throw 'Existing registration does not match the Magic Pizza Cats release runner.'
}

$action = New-ScheduledTaskAction -Execute "$env:WINDIR\System32\conhost.exe" -WorkingDirectory $RunnerRoot -Argument (
    '--headless "{0}" -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "{1}"' -f
    $PowerShell, (Join-Path $RunnerRoot 'start-runner.ps1')
)
$trigger = New-ScheduledTaskTrigger -AtLogOn -User $identity.Name
$principal = New-ScheduledTaskPrincipal -UserId $identity.Name -LogonType Interactive -RunLevel Limited
$settings = New-ScheduledTaskSettingsSet -ExecutionTimeLimit ([TimeSpan]::Zero) -RestartCount 10 -RestartInterval (New-TimeSpan -Minutes 1) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable
Register-ScheduledTask -TaskName $taskName -Action $action -Trigger $trigger -Principal $principal -Settings $settings -Force | Out-Null
if ((Get-ScheduledTask -TaskName $taskName).State -ne 'Running') { Start-ScheduledTask -TaskName $taskName }
Write-Host "Registered $runnerName for $repo. Task: $taskName."
Write-Host "Release signing files: $signingDir"
