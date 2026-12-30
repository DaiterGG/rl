$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot

foreach ($tool in @('cargo', 'rustup', 'trunk', 'python')) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        throw "Required command '$tool' was not found. Install Rust and Trunk first."
    }
}

& python (Join-Path $PSScriptRoot 'scripts/apply_tuning_defaults.py')
if ($LASTEXITCODE -ne 0) {
    throw 'Failed to apply pending tuning values.'
}

$wasmTarget = 'wasm32-unknown-unknown'
$installedTargets = & rustup target list --installed
if ($LASTEXITCODE -ne 0) {
    throw 'Failed to check installed Rust targets.'
}

if ($installedTargets -notcontains $wasmTarget) {
    & rustup target add $wasmTarget
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to install Rust target '$wasmTarget'."
    }
}

& trunk serve --release --open
exit $LASTEXITCODE
