# Build kmp_wgpu_native wasm + wasm-bindgen glue for H5.
# SoT: kmp-wgpu-native/npm/ (npm publish). Optional: also HOLM_H5_RES.
# Requires: rustc, wasm32-unknown-unknown, wasm-bindgen-cli (match crate lock)
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$WasmIn = Join-Path $Root "target\wasm32-unknown-unknown\release\kmp_wgpu_native.wasm"
$OutDirs = @((Join-Path $Root "npm"))
if ($env:HOLM_H5_RES) { $OutDirs += $env:HOLM_H5_RES }

Push-Location $Root
try {
    $env:Path = "$env:USERPROFILE\.cargo\bin;" + $env:Path
    rustup target add wasm32-unknown-unknown | Out-Null
    cargo build --target wasm32-unknown-unknown --release
    if (-not (Test-Path $WasmIn)) {
        throw "missing $WasmIn"
    }
    foreach ($OutDir in $OutDirs) {
        New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
        wasm-bindgen $WasmIn `
            --target no-modules `
            --no-typescript `
            --out-dir $OutDir `
            --out-name kmp_wgpu_native
        Write-Host "OK → $OutDir"
        Get-ChildItem $OutDir | Select-Object Name, Length
    }
} finally {
    Pop-Location
}
