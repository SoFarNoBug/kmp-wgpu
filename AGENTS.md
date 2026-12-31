# kmp-wgpu · AI 协作硬规则（0.9）

跨端 GPU 原语库：Kotlin Multiplatform 公开面（`com.jlj.kmp.wgpu`）+ Rust/`wgpu` 原生运行时。分支 `feat/wgpu-0.9-webgpu-idl`，版本 `0.9.0`（ADR 0011 / 0012）。

## 先看哪里

| 要做的事 | 打开 |
|---|---|
| 写 js/kotlin 调用 GPU 的业务代码 | [docs/ai-cookbook.md](docs/ai-cookbook.md)（可复制模板，代码均对应可编译样例） |
| 查签名 / 必填可选 / 枚举值 | [docs/api-reference.md](docs/api-reference.md)（生成物，勿手改） |
| 目录与模块地图 | [CONTEXT.md](CONTEXT.md) · [CONTRIBUTING.md](CONTRIBUTING.md) |
| 可编译标准答案 | `kmp-wgpu/src/commonMain/kotlin/com/jlj/kmp/wgpu/samples/` |
| 设计决定 | [docs/adr/0012-api-surface-consolidation-and-ai-friendly-0.9.md](docs/adr/0012-api-surface-consolidation-and-ai-friendly-0.9.md)（0.9 最终口径） |

## 硬规则（违反会被自检或编译拦下）

1. **只有一套公开面**：标准对象都在 `com.jlj.kmp.wgpu`；不要引入 `com.jlj.kmp.wgpu.idl` 旧包或 0.8 类型（`WgpuTypes`/`GpuSurface`/`SurfaceDevice`/`WgpuRuntime` 等已删除）。
2. **异步只用 `suspend`**：不要新增公开 `*Sync`、`*Async(onDone)`、`*Blocking`；WebGPU Promise 操作的公开签名是 `suspend fun`（`requestAdapter`/`requestDevice`/`mapAsync`/`popErrorScope`/`lost`/`getCompilationInfo`/`onSubmittedWorkDone`/`create*PipelineAsync`）。
3. **标准签名优先**：`GPU.requestAdapter()` 返回 `GPUAdapter?`；`GPUBuffer.mapAsync(...)` 返回 `Unit`，数据通过 `getMappedRange()` 读取（返回副本）；失败抛公开 `GpuException`（消息格式「操作 失败: 原生错误（怎么改）」），字段级校验错误走 `pushErrorScope`/`popErrorScope`。
4. **画布入口只有一个**：`kmp-wgpu-surface` 的 `AndroidSurfaces` / `IosSurfaces` / `OhosSurfaces` / `JsSurfaces` 的 `createCanvasContext(...)`；不要恢复 `GPU.createCanvasContext`。
5. **模块边界**：`kmp-wgpu` 放全部标准对象；`kmp-wgpu-surface` 只放平台窗口入口 + 三个糖（`ComputeReadback`/`FullscreenPass`/`ModelPass`）。简单任务用糖，其余用标准接口；引擎类项目（如 `kmp-scene-3d`）内部不得依赖糖。
6. **编码器批量**：`GPUCommandEncoder` 在 Kotlin 侧录命令，`finish()` 一次 `OP_BATCH` 整帧提交；不要在编码器/pass 方法里逐条直接调原生。
7. **非标准扩展集中**在 `kmp-wgpu/.../GpuExtensions.kt`（`textureCopyBytesPerRow`、`GPUDevice.timestampPeriodNs`、`GPU.isAvailable()`、`GPU.blockedMessage()`、`GPUCanvasContext.preferredFormat/resizeCanvas`、`nativeCanvasContext`）；不要再在标准类里塞扩展。
8. **不要手改生成物**：`GpuEnums.kt`、`GpuDescriptors.kt`、`GpuDescriptorWriters.kt`、`docs/idl-coverage.md`、`docs/api-reference.md`。改 `docs/idl/webgpu.idl` 或 `tools/idlgen/index.mjs` 后跑 `/opt/homebrew/bin/node tools/idlgen/index.mjs`。
9. **文件大小**：手写文件目标 ≤800 行，超过 1000 行必须拆（按对象族/职责）；生成物按主题分文件。
10. **诚实失败**：不支持的路径（`importExternalTexture`、`copyExternalImageToTexture` 等）报明确 `GpuException`，不要用别的图形栈顶替成功；不把 glTF/PNG 解码塞进本仓。
11. **平台约束**：Android 老 Exynos 首先 GL（其余 Vulkan→GL）；鸿蒙 headless IDL 实例固定 GLES（Vulkan 在华为驱动会崩）；iOS 用 Metal；H5 走 wasm 异步门面（`kmp_wgpu_idl_call_async`），不要写同步阻塞路径。
12. **`kmp-scene-3d` / `KuiklyScene3d` 是下游**：引擎核不直接透出 wgpu 类型；UI 层不直接依赖 wgpu。

## 自检（提交前必跑）

```bash
./tools/check.sh
```

它依次做：生成器重跑 + 生成物无漂移、`cargo test --lib`、四目标 `cargo check`（Android/iOS/鸿蒙/wasm）、四端 Kotlin 编译、AI 机检（旧包/旧符号/公开 `*Sync`/cookbook⇄样例对照）。

改 Rust 后需重编对应端产物（Gradle/Xcode/Hvigor 不会自动编 Rust）：`cd kmp-wgpu-native && ./build-android.sh | build-ios.sh | build-ohos.sh | build-wasm.sh`。

设备冒烟入口：`com.jlj.kmp.wgpu.samples.SmokeRunner.runAll(context?)`（每个能力输出一行 `WG_SMOKE <name>: PASS|FAIL|SKIP <detail>`）。
