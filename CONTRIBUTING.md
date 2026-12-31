# 开发者文档 · kmp-wgpu

给**维护 / 共建本仓**的开发者。  
路人看根 [README.md](README.md)；接入看 [docs/guide.md](docs/guide.md)；版本切片看 [docs/roadmap-wgpu-primitives.md](docs/roadmap-wgpu-primitives.md)。

## 仓库布局

| 路径 | 职责 |
|---|---|
| `kmp-wgpu/` | KMP 原语（细 API + ComputeReadback） |
| `kmp-wgpu-surface/` | Present：FullscreenPass · ModelPass · 细 Present |
| `kmp-wgpu-native/` | Rust + wgpu 30 · 各端 `.so` / xcframework / wasm |
| `ohosInclude/` | 下游 Ohos `includeBuild` 用的 KBA composite（主 settings 无 `ohosArm64`） |
| `sample/` | 独立冒烟说明 |
| `docs/guide.md` | 接入手册 |
| `docs/roadmap-wgpu-primitives.md` | 原语 Roadmap SoT |
| `docs/device-check-list-0.8.md` | 0.8 四端门禁 |
| `docs/device-check-list-0.9.md` | 0.9 分支四端门禁 |
| `tools/idlgen/` | IDL 快照 → Kotlin 生成类型 + 覆盖账本（零依赖 Node） |
| `docs/idl-coverage.md` | WebGPU IDL 覆盖账本 |
| `docs/adr/` | 切片 ADR |
| `CONTEXT.md` | 领域术语 |

本仓是跨端 **wgpu 原语层**。不要把上层业务 Session / glTF 解析 / 特效目录塞回本仓。

**当前分支：`feat/wgpu-0.9-webgpu-idl`**（WebGPU 1.0 IDL 对齐 · ABI 4 · ADR 0011）。0.9 新公开面在 `com.jlj.kmp.wgpu.idl`；旧 0.8 API 暂保留兼容（硬破清理与 `kmp-scene-3d` 迁移待收尾）。公开发渠道仍为 **0.6.1** / ABI 2。

改 IDL 或生成器后重跑：`/opt/homebrew/bin/node tools/idlgen/index.mjs`（生成 `IdlGenerated.kt` + `docs/idl-coverage.md`；账本缺项非零退出）。

## 本地构建 Native

改 Rust 后 **必须**重跑对应脚本（Gradle / Xcode / Hvigor **不会**自动编 Rust）：

```bash
cd kmp-wgpu-native
./build-android.sh    # → androidApp jniLibs
./build-ios.sh        # → dist/ios/KmpWgpuNative.xcframework
./build-ohos.sh       # → ohpm/src/main + ohosApp libs
./build-wasm.sh       # → npm/（唯一入库 SoT；可选 HOLM_H5_RES=…）
# H5（Windows）
.\build-wasm.ps1
```

改 **`model_pass.rs`（色域 / UV / 贴图）** 或细 API ABI 后，四端脚本都要重跑，并同步下游（如 Holm `androidApp` jniLibs、`iosApp` Pod、`ohosApp` libs、`h5App` resources）。

ModelPass：**surface 优先非 sRGB**；baseColor **`Rgba8Unorm`**。

工具链：

- Android：`ANDROID_NDK_HOME`、`aarch64-linux-android`、`cargo-ndk`
- iOS：`aarch64-apple-ios` + sim、Xcode
- 鸿蒙：`aarch64-unknown-linux-ohos`、OpenHarmony native SDK
- wasm：`wasm-bindgen-cli` 须与 crate 锁定的 `wasm-bindgen` **精确一致**

## 发布

**公开发渠道状态**见根 [CHANGELOG.md](CHANGELOG.md)（当前 **0.6.1** / ABI 2；**tip 0.8** 在 Unreleased）。发版前先打 **同版本 git tag**（CocoaPods 用 `:git` + `:tag` 拉仓内 xcframework；Trunk 只读不推新版）。发 **0.8** 前须四端 `build-*.sh` 重跑入库，并同步 npm/ohpm 版本与描述。

### Maven Central

```bash
./publish-maven.sh          # Central（需凭证）
./publish-maven.sh local    # mavenLocal 狗粮
```

坐标：`io.github.sofarnobug:kmp-wgpu` / `kmp-wgpu-surface`。

### 鸿蒙 ohpm

```bash
cd kmp-wgpu-native/ohpm
./publish-ohos.sh
```

口令经 hideable 读取时，脚本用 `_publish.expect` **逐字符**喂入（避免 `\p{Cc}` 被拒）。详见脚本头注释。

### iOS CocoaPods

- podspec：仓根 `KmpWgpuNative.podspec`
- xcframework：`build-ios.sh` → `kmp-wgpu-native/dist/ios/`（须进 git，供 tag 检出）
- iOS 部署下限 **15.0**；模拟器仅 arm64
- **Trunk 只读**（与 kmp-draco 同）：**不要** `pod trunk push`；消费方：

```ruby
pod 'KmpWgpuNative', :git => 'https://github.com/SoFarNoBug/kmp-wgpu.git', :tag => '0.6.1'
```

### H5 npm

```bash
cd kmp-wgpu-native/npm
npm login
npm publish --access public
```

包名 `@sofarnobug/kmp-wgpu-native`（ohpm 仍为 `@jlj/...`）。

### GitHub Release（可选）

tag 推送后可 `gh release create <version>`。

## 下游本地联调

下游（如 Holm）用 `includeBuild` 联调本仓时，在其 `local.properties`：

```properties
kmp.wgpu.local=true
```

- 主 settings（Android / iOS / H5）→ `includeBuild` **本仓根**
- Ohos settings → `includeBuild` **`ohosInclude/`**

关闭 local 后走 Maven：`io.github.sofarnobug:kmp-wgpu*:0.6.1`（须配 ABI 2 native）。

## 文档约定

| 读者 | 文件 |
|---|---|
| 路人 | 根 `README.md` |
| 接入 | `docs/guide.md` |
| 版本 / 渠道 | 根 `CHANGELOG.md` · `docs/roadmap-wgpu-primitives.md` |
| 术语 | `CONTEXT.md` |
| 维护 | 本文件 |

根 README 场景表用 **`已有` / `规划中` / `非目标`**；后端表以运行时 `backendId()` 为准。

## PR 建议

1. 改 native ABI / 符号 → 同步头文件、Kotlin 绑定、各端产物与 CHANGELOG。
2. 改示例 WGSL → 同步 Kotlin `COMPUTE_SAMPLE_DOUBLE_WGSL` 与 Rust `SAMPLE_DOUBLE_WGSL`。
3. Present / create 失败时保持诚实报错，不要用别的图形栈顶替成功（ModelPass **无** WebGL 冒充）。
4. FullscreenPass 与 ModelPass **分表**；勿把 glTF/PNG 解码塞进 native。
5. Encoder 命令包当前 **ops v4 唯一**。
6. 提交说明建议：`feat` / `fix` / `docs` / `refactor` / `chore` 前缀。
