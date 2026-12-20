param([switch]$SkipApp)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $SkipApp) {
    pnpm exec tauri build --bundles nsis
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
}

$version = (Get-Content src-tauri/tauri.conf.json -Raw | ConvertFrom-Json).version
$bundle = Join-Path $root "src-tauri/target/release/bundle"
$nsis = Join-Path $bundle "nsis"
$setup = Join-Path $nsis "Noxglow_${version}_x64-setup.exe"
$sig = "$setup.sig"
if (-not (Test-Path $setup)) {
    Write-Error "missing NSIS installer at $setup"
    exit 1
}

$payloadDir = Join-Path $root "installer/target/release/payload"
New-Item -ItemType Directory -Force -Path $payloadDir | Out-Null
$payload = Join-Path $payloadDir "Noxglow_${version}_x64-setup.exe"
Copy-Item $setup $payload -Force

pnpm exec vite build --config installer/vite.config.ts
if ($LASTEXITCODE) { exit $LASTEXITCODE }

$env:NOXGLOW_PAYLOAD = $payload
cargo build --release --locked --manifest-path installer/Cargo.toml
if ($LASTEXITCODE) { exit $LASTEXITCODE }
Remove-Item Env:NOXGLOW_PAYLOAD

$wrapper = Join-Path $root "installer/target/release/noxglow-setup.exe"
$installer = Join-Path $bundle "Noxglow_${version}_x64-installer.exe"
Copy-Item $wrapper $installer -Force
Copy-Item $wrapper $setup -Force
Remove-Item $sig -Force -ErrorAction SilentlyContinue
$key = $env:TAURI_SIGNING_PRIVATE_KEY
if ($key -and (Test-Path -LiteralPath $key)) {
    $env:TAURI_SIGNING_PRIVATE_KEY_PATH = $key
    Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY
}
pnpm exec tauri signer sign --app-version $version $setup
if ($LASTEXITCODE) { exit $LASTEXITCODE }
if (-not (Test-Path $sig)) {
    Write-Error "missing updater signature at $sig"
    exit 1
}

Get-Item $setup, $installer | Select-Object FullName, Length
