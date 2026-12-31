#!/usr/bin/env bash
# Total self-check for the 0.9 package: generator drift + Rust tests + four-target Kotlin compile + AI hygiene.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

NODE_BIN="${NODE:-}"
if [ -z "$NODE_BIN" ]; then
  if [ -x /opt/homebrew/bin/node ]; then NODE_BIN=/opt/homebrew/bin/node; else NODE_BIN=node; fi
fi

echo "== 1/5 generator + ledger drift =="
"$NODE_BIN" tools/idlgen/index.mjs
git diff --exit-code -- \
  docs/idl-coverage.md \
  docs/api-reference.md \
  kmp-wgpu/src/commonMain/kotlin/com/jlj/kmp/wgpu/GpuEnums.kt \
  kmp-wgpu/src/commonMain/kotlin/com/jlj/kmp/wgpu/GpuDescriptors.kt \
  kmp-wgpu/src/commonMain/kotlin/com/jlj/kmp/wgpu/GpuDescriptorWriters.kt

echo "== 2/5 Rust tests =="
(cd kmp-wgpu-native && cargo test --lib)

echo "== 3/5 Rust target checks =="
(cd kmp-wgpu-native && for t in aarch64-linux-android aarch64-apple-ios aarch64-unknown-linux-ohos wasm32-unknown-unknown; do
  echo "-- cargo check --lib --target $t"
  cargo check --lib --target "$t" >/dev/null
done)

echo "== 4/5 Kotlin four-target compile =="
./gradlew \
  :kmp-wgpu:compileDebugKotlinAndroid \
  :kmp-wgpu:compileKotlinIosSimulatorArm64 \
  :kmp-wgpu:compileKotlinJs \
  :kmp-wgpu-surface:compileDebugKotlinAndroid \
  :kmp-wgpu-surface:compileKotlinIosSimulatorArm64 \
  :kmp-wgpu-surface:compileKotlinJs \
  --console=plain -q
(cd ohosInclude && ../gradlew :kmp-wgpu:compileKotlinOhosArm64 :kmp-wgpu-surface:compileKotlinOhosArm64 --console=plain -q)

echo "== 5/5 AI hygiene =="
"$NODE_BIN" tools/check-ai-hygiene.mjs

echo "ALL CHECKS PASS"
