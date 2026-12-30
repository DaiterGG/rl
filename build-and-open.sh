#!/usr/bin/env bash

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

for tool in cargo rustup trunk python3; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "Required command '$tool' was not found. Install Rust and Trunk first." >&2
        exit 1
    fi
done

python3 scripts/apply_tuning_defaults.py

wasm_target='wasm32-unknown-unknown'
if ! installed_targets="$(rustup target list --installed)"; then
    echo "Failed to check installed Rust targets." >&2
    exit 1
fi

if ! grep -Fxq "$wasm_target" <<<"$installed_targets"; then
    if ! rustup target add "$wasm_target"; then
        echo "Failed to install Rust target '$wasm_target'." >&2
        exit 1
    fi
fi

exec trunk serve --release --open
