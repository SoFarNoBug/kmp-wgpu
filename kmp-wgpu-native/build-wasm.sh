#!/usr/bin/env bash
# Build kmp_wgpu_native wasm + wasm-bindgen glue (mac/linux).
# SoT: kmp-wgpu-native/npm/ (npm publish). Optional: also copy to HOLM_H5_RES.
# Optional: HOLM_H5_RES=/path/to/KuiklyHolm/h5App/src/jsMain/resources/kmp-wgpu-native
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
NPM_OUT="$ROOT/npm"
TARGET="wasm32-unknown-unknown"
WASM_IN="$ROOT/target/$TARGET/release/kmp_wgpu_native.wasm"

cd "$ROOT"
rustup target add "$TARGET" >/dev/null
cargo build --target "$TARGET" --release
if [[ ! -f "$WASM_IN" ]]; then
  echo "missing $WASM_IN" >&2
  exit 1
fi

bindgen_to() {
  local out="$1"
  mkdir -p "$out"
  wasm-bindgen "$WASM_IN" \
    --target no-modules \
    --no-typescript \
    --out-dir "$out" \
    --out-name kmp_wgpu_native
  echo "OK → $out"
  ls -la "$out" | head
}

bindgen_to "$NPM_OUT"
if [[ -n "${HOLM_H5_RES:-}" ]]; then
  bindgen_to "$HOLM_H5_RES"
fi
