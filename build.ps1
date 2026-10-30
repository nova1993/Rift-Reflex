$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo build --release --target wasm32-unknown-unknown
    if ($LASTEXITCODE -ne 0) { throw 'Rust build failed' }
    $targetPath = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $PSScriptRoot 'target' }
    wasm-bindgen (Join-Path $targetPath 'wasm32-unknown-unknown\release\arcane-survivors.wasm') --target web --out-name arcane_survivors --out-dir dist\pkg
    if ($LASTEXITCODE -ne 0) { throw 'wasm-bindgen failed' }
    node pack-engine.mjs
} finally { Pop-Location }
