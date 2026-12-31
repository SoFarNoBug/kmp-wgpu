# 开发者文档 · kmp-wgpu（维护者 / 编码与构建 AI）

给**维护本仓的人**（改代码、改 IDL、重编四端产物、跑门禁、发版的开发者与 AI）。
不是本仓维护者？想接入 → [docs/guide.md](docs/guide.md)；任务模板 → [docs/ai-cookbook.md](docs/ai-cookbook.md)；路人 → [README.md](README.md)。

## 1. 架构一眼看懂

```text
业务 / 宿主代码
   │  Kotlin public API（com.jlj.kmp.wgpu 标准对象 + com.jlj.kmp.wgpu.surface 入口/糖）
   ▼
Kotlin 侧 IDL 层（Gpu*.kt / IdlRuntime.kt / IdlBinary.kt）
   │  TLV 编码 op+args；CommandEncoder 本地录命令，finish() 走 OP_BATCH(300) 整帧一次提交
   ▼
平台桥：Android JNI（nativeIdlCall / nativeIdlCanvasCreate）
        iOS C（kmp_wgpu_idl_call / kmp_wgpu_idl_canvas_create_metal）
        鸿蒙 C（kmp_wgpu_idl_call / kmp_wgpu_idl_canvas_create_ohos）
        H5 wasm（kmp_wgpu_idl_call / _call_async / _canvas_create_web）
   ▼
Rust kmp-wgpu-native：idl_runtime/（mod·instance·canvas·device_ops·resources·queue·encoder·
   compute_pass·bundle·pipeline_render·passes·batch·wasm_ops）+ idl_codec / idl_convert / idl_features
   ▼
wgpu 30 → Android(Vulkan/GL) · iOS(Metal) · HarmonyOS(GLES) · H5(WebGPU/GL, wasm32)
```

要点：

- **公开面单一**：`com.jlj.kmp.wgpu` 是唯一标准包名（0.8 旧包名和旧 API 已删）；`com.jlj.kmp.wgpu.surface` 只有平台入口 `*Surfaces.createCanvasContext` 与三个糖。
- **生成物驱动**：`docs/idl/webgpu.idl`（W3C CRD 2026-11-16 快照）→ `tools/idlgen/index.mjs` → `GpuEnums.kt` / `GpuDescriptors.kt` / `GpuDescriptorWriters.kt` / `docs/api-reference.md` / `docs/idl-coverage.md`。账本缺登记生成器会失败。
- **H5 与其他三端同栈**：`idl_runtime` 编进 wasm32；需要等待的 op（1/2/12/28/51/63）走 `kmp_wgpu_idl_call_async`（Promise），其余走 `kmp_wgpu_idl_call`。
- **原生产物进仓**：四端编译产物（android jniLibs、iOS xcframework、鸿蒙 so、npm wasm）都提交在仓库里；Gradle / Xcode / Hvigor **不会**自动编 Rust，改 Rust 后必须手工重跑对应 `build-*.sh`。

## 2. 仓库布局

| 路径 | 职责 |
|---|---|
| `kmp-wgpu/src/commonMain/kotlin/com/jlj/kmp/wgpu/` | 标准 WebGPU 对象（`GPU*`）+ 生成类型 + `IdlRuntime.kt` / `IdlBinary.kt` + `GpuExtensions.kt` + `GpuException.kt` |
| `…/samples/` | 九组可编译标准样例 + `SmokeRunner`（设备冒烟入口） |
| `kmp-wgpu/src/{android,ios,ohosArm64,js}Main/kotlin/com/jlj/kmp/wgpu/IdlBridge.*.kt` | 各端 TLV 桥（JNI / C / wasm） |
| `kmp-wgpu-surface/src/commonMain/…/surface/` | `ComputeReadback` / `FullscreenPass` / `ModelPass` 公共实现与帮助函数 |
| `kmp-wgpu-surface/src/{android,ios,ohosArm64,js}Main/…/surface/WgpuSurface.*.kt` | `*Surfaces` 平台入口 + 糖工厂 |
| `kmp-wgpu-native/src/idl_runtime/` | Rust 通用 IDL 运行时（按对象族拆模块；`batch.rs` 批处理；`wasm_ops.rs` wasm 异步门面） |
| `kmp-wgpu-native/src/{idl_codec,idl_convert,idl_features}.rs`、`android_jni.rs` | TLV 编解码、枚举/格式转换、Android JNI 薄桥 |
| `kmp-wgpu-native/src/{lib.rs,include/}` | C 导出与公共头 |
| `kmp-wgpu-native/{build-android,build-ios,build-ohos,build-wasm}.sh` | 四端原生产物构建脚本 |
| `kmp-wgpu-native/dist/{ios,ohos}`、`npm/`、`ohpm/` | 入库的 iOS / 鸿蒙 / H5 产物 |
| `ohosInclude/` | 鸿蒙 KBA `includeBuild` 用的 composite（主 settings 没有 `ohosArm64`） |
| `tools/idlgen/` | IDL 快照解析 + 代码/文档生成器（零依赖 Node） |
| `tools/check.sh` / `tools/check-ai-hygiene.mjs` | 总自检 / AI 机检（旧包旧符号、公开 `*Sync`、cookbook↔样例对照） |
| `docs/` | `guide.md`（接入）· `ai-cookbook.md`（任务模板）· `api-reference.md` / `idl-coverage.md`（生成物）· `device-check-list-0.9.md` · `adr/` |
| `AGENTS.md` | 维护者 AI 的硬规则入口（本文件的 AI 速查版） |

不要把业务 Session / glTF 解析 / 特效目录塞回本仓；那属于下游 `kmp-scene-3d` / `KuiklyScene3d`。

## 3. 构建与重编（改 Rust 必做）

工具链：Android 需 `ANDROID_NDK_HOME` + rust target `aarch64-linux-android` + `cargo-ndk`；iOS 需 `aarch64-apple-ios` 与 `aarch64-apple-ios-sim` + Xcode；鸿蒙需 `aarch64-unknown-linux-ohos` + OpenHarmony native SDK（`OHOS_SDK_NATIVE` / `OHOS_NDK_HOME` / `DEVECO_SDK_HOME` / DevEco 常见路径）；wasm 需 `wasm32-unknown-unknown` + `wasm-bindgen` CLI（版本与 `Cargo.lock` 一致；`PATH` 加 `~/.cargo/bin`、`/opt/homebrew/bin`）。

```bash
cd kmp-wgpu-native
./build-android.sh   # → ../androidApp/src/main/jniLibs + ../kmp-wgpu/src/androidMain/jniLibs（同文件双份）
./build-ios.sh       # → dist/ios/KmpWgpuNative.xcframework（device + simulator）+ dist/Headers
./build-ohos.sh      # → dist/ohos + ohpm/src/main + ../ohosApp/entry/libs/arm64-v8a
HOLM_H5_RES=../../KuiklyScene3d/h5App/src/jsMain/resources/kmp-wgpu-native ./build-wasm.sh
                     # → npm/（SoT）并可直接同步到宿主 H5 资源目录
```

产物同步表（改了 Rust 后按需更新，别漏下游副本）：

| 端 | 本仓入库路径 | 下游副本 |
|---|---|---|
| Android | `kmp-wgpu/src/androidMain/jniLibs/arm64-v8a/libkmp_wgpu_native.so`、`androidApp/src/main/jniLibs/…` | `KuiklyScene3d/androidApp/src/main/jniLibs/…`（实际以 `kmp-wgpu` AAR 为准，示例工程自带库） |
| iOS | `kmp-wgpu-native/dist/ios/KmpWgpuNative.xcframework` + `dist/ios/headers` | 由下游 Xcode/Gradle cinterop 引用 |
| HarmonyOS | `kmp-wgpu-native/dist/ohos/…`、`ohpm/src/main/…`、`ohosApp/entry/libs/…` | `KuiklyScene3d/ohosApp/entry/libs/arm64-v8a/libkmp_wgpu_native.so`（被 `.gitignore` 忽略，需手动拷） |
| H5 | `kmp-wgpu-native/npm/kmp_wgpu_native.js` + `_bg.wasm` | `KuiklyScene3d/h5App/src/jsMain/resources/kmp-wgpu-native/` |

改 Rust 后还要注意：**wasm 也要重编**（历史上出现过 Android 修了 `multisample.mask` 但 wasm 没重编，导致 H5 画面纯黑）。Kotlin 里 `internal` 的 `external` 函数会被名称修饰，JNI 找不到符号——对外 JNI 方法必须 `public external`。

## 4. 与 IDL / 生成器相关的改动

- 只有改 `docs/idl/webgpu.idl`（上游快照）或 `tools/idlgen/index.mjs` 才重新生成：

```bash
/opt/homebrew/bin/node tools/idlgen/index.mjs
```

- **不要手改**：`GpuEnums.kt`、`GpuDescriptors.kt`、`GpuDescriptorWriters.kt`、`docs/idl-coverage.md`、`docs/api-reference.md`。覆盖说明/备注写在 `tools/idlgen/coverage-manifest.json`。
- 新增/修改原生 op：在 `idl_runtime/mod.rs` 的 dispatch 注册；需要等待的 op 还要在 `wasm_ops.rs` 加异步门面；Kotlin 侧 `IdlRuntime.kt` 的 `OP_HINTS` 补错误提示；若走 Kotlin 公开面，在 `IdlRuntime.kt`/对象类加编码路径。
- 每加一个公开 API/成员：覆盖账本须同步（生成器会拦），并给 `api-reference.md` 保持自动生成。

## 5. 自检与设备验证

```bash
./tools/check.sh
```

依次做：

1. 生成器重跑 + `docs/idl-coverage.md` / `docs/api-reference.md` / `Gpu*.kt` 无 git diff；
2. `cargo test --lib`（TLV / 运行时 / OP_BATCH 等宿主测试）；
3. 四目标 `cargo check --lib`（android / ios / ohos / wasm32）；
4. 四端 Kotlin 编译（`:kmp-wgpu` 与 `:kmp-wgpu-surface` 的 Android / iOS sim / JS + `ohosInclude` 下的 ohosArm64）；
5. `tools/check-ai-hygiene.mjs`（旧包/旧符号、公开 `*Sync`/`*Async(onDone)`/`*Blocking`、cookbook 样例标记与 `samples/` 对照）。

设备冒烟：

- `com.jlj.kmp.wgpu.samples.SmokeRunner.runAll(context?)` 跑九组样例（caps/compute/clear/triangle/blendMsaaDepth/texture/query/renderBundle/errorScope）+ 可选 `canvasPresent`，每项输出 `WG_SMOKE <name>: PASS|FAIL|SKIP <detail>`。
- 临时在 `KuiklyScene3d` 壳注入调用并打印后还原；结果登记到 [docs/device-check-list-0.9.md](docs/device-check-list-0.9.md)，不通过不勾。
- H5：`cd ../KuiklyScene3d && PATH=/opt/homebrew/bin:$PATH npm run h5-smoke`（4/4 页 + 0.9 wasm 契约）。

## 6. 编码规则速记

- 单公开面：`com.jlj.kmp.wgpu` / `com.jlj.kmp.wgpu.surface`；不恢复 0.8 或 `com.jlj.kmp.wgpu.idl` 旧包。
- 异步只用 `suspend`，不要新增公开 `*Sync` / 回调式 `*Async` / `*Blocking`；同步辅助只能 `private`（样例/测试内部）。
- 画布入口唯一：`*Surfaces.createCanvasContext`；不要恢复 `GPU.createCanvasContext`；`GPUCanvasContext` 的 `configure/getCurrentTexture/present` 是唯一上屏路径。
- 模块边界：`kmp-wgpu` 放全部标准对象与扩展；`kmp-wgpu-surface` 只放平台入口 + 三个糖；引擎类下游不得用糖。
- `GPUCommandEncoder` 只通过 `IdlCommands.record` 录制，`finish()` 批量提交；不要在 encoder/pass 方法里逐条直调原生。
- 非标准扩展集中 `GpuExtensions.kt`（`textureCopyBytesPerRow`、`timestampPeriodNs`、`isAvailable`/`blockedMessage`、`preferredFormat`/`resizeCanvas`、`nativeCanvasContext`），不要往标准类里塞。
- 诚实失败：不支持的能力（`importExternalTexture`、`copyExternalImageToTexture` 等）抛明确 `GpuException`，不换图形栈假装成功。
- 平台约束：Android 旧 Exynos GL 优先；鸿蒙 IDL 实例固定 GLES；iOS Metal；H5 全 `suspend`（wasm 异步），不写阻塞路径。
- 文件大小：手写文件 ≤800 行软上限，超 1000 行必须按对象族/职责拆；生成物按 `GpuEnums` / `GpuDescriptors` / `GpuDescriptorWriters` 分文件。
- 样例即标准答案：`samples/` 必须可编译、进自检、被 `docs/ai-cookbook.md` 引用（`<!-- sample: XxxSample -->` 标记）。
- 测试/调试：原生失败信息统一带「操作 失败: 原生错误（怎么改）」（`OP_HINTS`）；Android JNI panic 会带 `detail`。

## 7. 发版（当前分支已推 origin，未发渠道）

版本号在 `gradle.properties`（`MAVEN_VERSION=0.9.0`）；本仓第四端产物随仓库提交。真正发版时：

```bash
./publish-maven.sh          # Central（需凭证）
./publish-maven.sh local    # mavenLocal 狗粮
# 鸿蒙：cd kmp-wgpu-native/ohpm && ./publish-ohos.sh
# H5：  cd kmp-wgpu-native/npm && npm publish --access public
```

发版前：四端 `build-*.sh` 重跑入库 → `tools/check.sh` 全绿 → 同步下游 `kmp-scene-3d` / `KuiklyScene3d` → 在 `CHANGELOG.md` 写清版本条目。本次 0.9 只推了分支，Maven / npm / ohpm 均未发布。

## 8. 下游本地联调

下游工程 `local.properties` 设 `kmp.wgpu.local=true`：Android / iOS / H5 的 settings `includeBuild` 本仓根；鸿蒙 `settings.ohos.gradle.kts` `includeBuild("../../kmp-wgpu/ohosInclude")`。依赖坐标 `io.github.sofarnobug:kmp-wgpu:0.9.0` / `kmp-wgpu-surface:0.9.0` 会被 `includeBuild` 替换为本地源码。
