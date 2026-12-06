# Installed outside the runner checkout and called before any workflow steps.
$ErrorActionPreference = 'Stop'
$repository = 'tryjumping1993/magic-pizza-cats'
$tagPattern = '^refs/tags/v(0|[1-9][0-9]{0,3})\.(0|[1-9][0-9]{0,2})\.(0|[1-9][0-9]{0,2})$'

if ($env:GITHUB_REPOSITORY -cne $repository -or
    $env:GITHUB_EVENT_NAME -cne 'push' -or
    $env:GITHUB_REF -cnotmatch $tagPattern -or
    $env:GITHUB_WORKFLOW_REF -cne "$repository/.github/workflows/release.yml@$env:GITHUB_REF") {
    throw 'This runner accepts the Magic Pizza Cats release workflow on version-tag pushes.'
}

$event = Get-Content -LiteralPath $env:GITHUB_EVENT_PATH -Raw | ConvertFrom-Json
if ($event.repository.full_name -cne $repository -or
    $event.ref -cne $env:GITHUB_REF -or $event.deleted -ne $false) {
    throw 'The event does not match a Magic Pizza Cats release tag push.'
}

Write-Host 'Accepted Magic Pizza Cats release tag.'
