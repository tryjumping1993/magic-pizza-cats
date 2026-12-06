$ErrorActionPreference = 'Stop'

$config = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'config/runner-paths.json') -Raw | ConvertFrom-Json
$env:Path = (@($PSHOME) + $config.toolDirectories + @($env:Path)) -join [IO.Path]::PathSeparator
$env:JAVA_HOME = $config.javaHome
$env:ANDROID_HOME = $config.androidHome
$env:GRADLE_USER_HOME = $config.gradleHome
$env:MPC_SIGNING_DIRECTORY = Join-Path $PSScriptRoot 'signing'
$env:ACTIONS_RUNNER_HOOK_JOB_STARTED = Join-Path $PSScriptRoot 'config/require-release-tag.ps1'

Set-Location -LiteralPath (Join-Path $PSScriptRoot 'runner')
& ./run.cmd
exit $LASTEXITCODE
