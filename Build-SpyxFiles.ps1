param([string]$MakeNSIS = "makensis.exe", [string]$TargetDir = "$PSScriptRoot\target", [switch]$ReuseHelper)
$ErrorActionPreference = "Stop"
Push-Location $PSScriptRoot

try {
    $env:CARGO_TARGET_DIR = [IO.Path]::GetFullPath($TargetDir)
    $env:CARGO_PROFILE_RELEASE_LTO = "off"
    $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = "16"
    $bin = "$env:CARGO_TARGET_DIR\release"
    if (!$ReuseHelper) {
        cargo build --locked --release -p rf-win --bin spyx-game-tap
        if ($LASTEXITCODE) { throw "Game helper build failed" }
    }

    cargo build --locked --release -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher
    if ($LASTEXITCODE) { throw "Cargo build failed" }
    $hash=(Get-FileHash "$bin\spyx-game-tap.exe").Hash
    (Get-Content GameMode.cs -Raw).Replace('@HASH@',$hash) | Set-Content "$bin\GameMode.cs" -Encoding utf8
    & "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /platform:x64 /optimize+ /win32icon:assets\SpyxFiles.ico "/out:$bin\SpyxGameMode.exe" "/resource:$bin\spyx-game-tap.exe,tap" "$bin\GameMode.cs"
    if ($LASTEXITCODE) { throw "Game Mode build failed" }
    $check = Start-Process "$bin\SpyxGameMode.exe" -ArgumentList "--check" -WindowStyle Hidden -Wait -PassThru
    if ($check.ExitCode -ne 0) { throw "Embedded helper hash mismatch" }
    & $MakeNSIS /V2 "/DRELEASEDIR=$bin" SpyxFiles.nsi
    if ($LASTEXITCODE) { throw "Installer build failed" }
    Get-FileHash .\SpyxFiles-1.3.13-Setup.exe
} finally {

    Pop-Location
}
