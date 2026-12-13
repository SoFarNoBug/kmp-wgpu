# DualTrack B · build kmp-wgpu-native wasm + wasm-bindgen glue for h5App
# Requires: rustc, wasm32-unknown-unknown, wasm-bindgen-cli (match crate lock)
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$WasmIn = Join-Path $Root "target\wasm32-unknown-unknown\release\kmp_wgpu_native.wasm"
# 本仓：模块 resources + npm 包；可选 HOLM_H5_RES 再拷一份到 Holm h5App
$OutDirs = @(
    (Join-Path $Root "..\kmp-wgpu\src\jsMain\resources\kmp-wgpu-native"),
    (Join-Path $Root "npm")
)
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
