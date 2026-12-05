$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Push-Location $Root
try {
    cargo build --release
    Push-Location (Join-Path $Root "setup")
    try {
        cargo build --release
    }
    finally {
        Pop-Location
    }
    $Dist = Join-Path $Root "dist"
    New-Item -ItemType Directory -Force -Path $Dist | Out-Null
    Copy-Item (Join-Path $Root "setup\target\release\nevermore-setup.exe") (Join-Path $Dist "NevermoreTypewriter-Setup.exe") -Force
    Write-Host "Built: $(Join-Path $Dist 'NevermoreTypewriter-Setup.exe')"
}
finally {
    Pop-Location
}
