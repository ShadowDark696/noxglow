param([switch]$SkipApp)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $SkipApp) {
    pnpm exec tauri build --bundles nsis
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
}

pnpm exec vite build --config installer/vite.config.ts
if ($LASTEXITCODE) { exit $LASTEXITCODE }

cargo build --release --locked --manifest-path installer/Cargo.toml
if ($LASTEXITCODE) { exit $LASTEXITCODE }

$version = (Get-Content src-tauri/tauri.conf.json -Raw | ConvertFrom-Json).version
$output = Join-Path $root "src-tauri/target/release/bundle/Noxglow_${version}_x64-installer.exe"
Copy-Item installer/target/release/noxglow-setup.exe $output -Force
Get-Item $output | Select-Object FullName, Length
