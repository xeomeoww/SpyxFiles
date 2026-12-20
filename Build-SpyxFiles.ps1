param([string]$MakeNSIS = "makensis.exe")
$ErrorActionPreference = "Stop"
Push-Location $PSScriptRoot
try {
    $env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot "target"
    $env:CARGO_PROFILE_RELEASE_LTO = "off"
    $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = "16"
    cargo build --locked --release -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher
    if ($LASTEXITCODE) { throw "Cargo build failed" }
    & $MakeNSIS /V2 SpyxFiles.nsi
    if ($LASTEXITCODE) { throw "Installer build failed" }
    Get-FileHash -Algorithm SHA256 .\SpyxFiles-1.3.7-Setup.exe
} finally {
    Pop-Location
}
