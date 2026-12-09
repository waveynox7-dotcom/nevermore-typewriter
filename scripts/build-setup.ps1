$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Push-Location $Root
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed with exit code $LASTEXITCODE" }

    Push-Location (Join-Path $Root "setup")
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "setup cargo build --release failed with exit code $LASTEXITCODE" }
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
