param([switch]$SansTest, [string]$Dossier = "E:\04_Apps\Calculatrice")

$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
$mingw = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages" -Directory -Filter "BrechtSanders.WinLibs*" -ErrorAction SilentlyContinue |
    ForEach-Object { Join-Path $_.FullName "mingw64\bin" } | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $mingw) { throw "MinGW (WinLibs) introuvable : winget install BrechtSanders.WinLibs.POSIX.UCRT" }
$env:PATH = "$env:USERPROFILE\.cargo\bin;$mingw;$env:PATH"
$env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~"
$env:CARGO_TARGET_DIR = "$env:USERPROFILE\calculatrice-target"

if (-not $SansTest) {
    Write-Host "== tests ==" -ForegroundColor Cyan
    cargo test --release
    if ($LASTEXITCODE -ne 0) { throw "tests en échec" }
}
Write-Host "== compilation ==" -ForegroundColor Cyan
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build a échoué" }
New-Item -ItemType Directory $Dossier -Force | Out-Null
Copy-Item "$env:CARGO_TARGET_DIR\release\Calculatrice.exe" "$Dossier\Calculatrice.exe" -Force
Write-Host "== construit : $Dossier\Calculatrice.exe ($([math]::Round((Get-Item "$Dossier\Calculatrice.exe").Length / 1MB, 1)) Mo) ==" -ForegroundColor Green
