# 开发者文档 · kmp-wgpu（0.9）

给维护 / 共建本仓的开发者。路人 → [README.md](README.md)；写业务 → [docs/ai-cookbook.md](docs/ai-cookbook.md)；查 API → [docs/api-reference.md](docs/api-reference.md)；术语 → [CONTEXT.md](CONTEXT.md)。

## 仓库布局

| 路径 | 职责 |
|---|---|
| `kmp-wgpu/` | 标准 WebGPU 对象（`com.jlj.kmp.wgpu`）+ 生成类型 + 扩展 + `samples/` |
| `kmp-wgpu-surface/` | 平台窗口入口（`*Surfaces`）+ 三个糖（`ComputeReadback` / `FullscreenPass` / `ModelPass`） |
| `kmp-wgpu-native/` | Rust + wgpu 30：`idl_codec` / `idl_convert` / `idl_features` / `idl_runtime/`（含 wasm 门面）+ Android JNI 薄桥 |
| `ohosInclude/` | 鸿蒙 `includeBuild` 用的 KBA composite（主 settings 无 `ohosArm64`） |
| `tools/idlgen/` | IDL 快照 → 生成类型 + `docs/api-reference.md` + 覆盖账本（零依赖 Node） |
| `tools/check.sh` / `tools/check-ai-hygiene.mjs` | 总自检 / 轻量 AI 机检 |
| `docs/adr/0011` / `0012` | IDL 对齐 / 公开面收口与 AI 友好 |

本仓是跨端 **wgpu 原语层**。不要把上层业务 Session / glTF 解析 / 特效目录塞回本仓。

## 本地构建 Native

改 Rust 后**必须**重跑对应脚本（Gradle / Xcode / Hvigor 不会自动编 Rust）：

```bash
cd kmp-wgpu-native
./build-android.sh    # → androidApp jniLibs + kmp-wgpu/src/androidMain/jniLibs
./build-ios.sh        # → dist/ios/KmpWgpuNative.xcframework + headers
./build-ohos.sh       # → dist/ohos + ohpm/src/main + ohosApp entry libs
./build-wasm.sh       # → npm/（唯一入库 SoT；可选 HOLM_H5_RES=…）
```

工具链：Android `ANDROID_NDK_HOME` + `aarch64-linux-android`；iOS `aarch64-apple-ios`(+sim)；鸿蒙 `aarch64-unknown-linux-ohos` + OpenHarmony SDK；wasm `wasm-bindgen-cli`（与 Cargo.lock 精确一致；`PATH` 需含 `~/.cargo/bin`、`/opt/homebrew/bin`）。

## 自检与提交前门禁

```bash
./tools/check.sh
```

1. 生成器重跑并校验 `docs/idl-coverage.md`、`docs/api-reference.md`、`Gpu*.kt` 无漂移（**不要手改生成物**，改 `docs/idl/webgpu.idl` 或 `tools/idlgen/index.mjs` 后跑 `/opt/homebrew/bin/node tools/idlgen/index.mjs`）；
2. `cargo test --lib`（含 TLV、运行时、批处理测试）；
3. 四目标 `cargo check`（Android / iOS / 鸿蒙 / wasm32）；
4. 四端 Kotlin 编译（Android / iOS sim / JS / 鸿蒙 `ohosInclude`）；
5. `tools/check-ai-hygiene.mjs`（旧包 import、旧原生符号、公开 `*Sync`/`*Async(onDone)`/`*Blocking`、cookbook 与样例对照）。

## 编码规则

- **单公开面**：旧 0.8 API 已删，禁止恢复兼容层；包名固定 `com.jlj.kmp.wgpu` / `com.jlj.kmp.wgpu.surface`。
- **异步只用 `suspend`**；同步辅助只能 `private`（样例/测试内部也不新增 `*Sync` 公开面）。
- **文件大小**：手写文件 ≤800 行为软上限，超过 1000 行必须按对象族/职责拆分；生成物按主题分文件（`GpuEnums` / `GpuDescriptors` / `GpuDescriptorWriters`）。
- **Encoder 批量**：编码器与 pass 命令只通过 `IdlCommands.record` 录制，`finish()` 走 `OP_BATCH`。
- **新 op**：原生 op 必须加到 `idl_runtime/mod.rs` 的 dispatch 与 `wasm_ops` 的异步判断（若需等待）；Kotlin 侧 `IdlRuntime.kt` 的 `OP_HINTS` 补错误提示。
- **诚实失败**：不支持的路径抛明确 `GpuException`；不要用别的图形栈顶替。
- **样例即标准答案**：`samples/` 的样例必须可编译、进自检、被 `docs/ai-cookbook.md` 引用。

## 发布（0.9 本轮不做）

公开发渠道状态见 [CHANGELOG.md](CHANGELOG.md)；当前版本号 `0.9.0`，本轮只本地提交、不 push、不发布。

```bash
./publish-maven.sh          # Central（需凭证）
./publish-maven.sh local    # mavenLocal 狗粮
# 鸿蒙：cd kmp-wgpu-native/ohpm && ./publish-ohos.sh
# H5：  cd kmp-wgpu-native/npm && npm publish --access public
```

发版前须四端 `build-*.sh` 重跑入库并同步下游（`kmp-scene-3d` / `KuiklyScene3d` 等）。

## 下游本地联调

下游 `local.properties` 设 `kmp.wgpu.local=true`：Android/iOS/H5 settings `includeBuild` 本仓根；鸿蒙 settings `includeBuild` `ohosInclude/`。
