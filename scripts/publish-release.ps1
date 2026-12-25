param(
    [string]$Notes = "Release update"
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
Push-Location $Root
try {
    $cargoToml = Get-Content (Join-Path $Root "Cargo.toml") -Raw
    if ($cargoToml -notmatch 'version\s*=\s*"([^"]+)"') {
        throw "Could not read version from Cargo.toml"
    }
    $ver = $Matches[1]
    $tag = "v$ver"

    cargo test --offline
    if ($LASTEXITCODE -ne 0) { throw "Tests failed" }

    cargo clippy --offline --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw "Clippy failed" }

    & (Join-Path $Root "scripts\build-setup.ps1")

    gh auth switch --user waveynox7-dotcom
    git push origin main
    if ($LASTEXITCODE -ne 0) { throw "git push failed" }

    gh release create $tag `
        (Join-Path $Root "dist\NevermoreTypewriter-Setup.exe") `
        (Join-Path $Root "target\release\nevermore-typewriter.exe") `
        --title "Nevermore Typewriter $tag" `
        --notes $Notes
}
finally {
    Pop-Location
}
