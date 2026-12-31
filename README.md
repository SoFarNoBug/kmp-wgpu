# kmp-wgpu

**一份 WGSL，四端 GPU。** KMP 跨平台 WebGPU 风格 GPU 原语库：Kotlin Multiplatform 公开面（`com.jlj.kmp.wgpu`）+ Rust/`wgpu` 原生运行时（Android / iOS / 鸿蒙 / H5）。

**版本 0.9.0**（分支 `feat/wgpu-0.9-webgpu-idl`）：对外只有一套 WebGPU 1.0 核心 IDL 对齐的公开面（ADR 0011 / 0012），旧 0.8 API 已删除。

- **标准接口**（`com.jlj.kmp.wgpu`）：`GPU` / `GPUAdapter` / `GPUDevice` / `GPUBuffer` / `GPUTexture` / 管线 / `GPUCommandEncoder` / `GPURenderPassEncoder` / `GPUCanvasContext` / Query / 错误作用域；异步只用 `suspend`。
- **平台入口 + 三个糖**（`kmp-wgpu-surface`，`com.jlj.kmp.wgpu.surface`）：`*Surfaces.createCanvasContext`；`ComputeReadback`（无窗口算力回读）、`FullscreenPass`（全屏片元）、`ModelPass`（网格+贴图）。
- **面向 AI 编码**：根 [AGENTS.md](AGENTS.md) 硬规则、[docs/ai-cookbook.md](docs/ai-cookbook.md) 按任务模板（代码均对应可编译样例）、[docs/api-reference.md](docs/api-reference.md) 生成参考、`./tools/check.sh` 一条自检。

| | |
|---|---|
| 包名 / 版本 | `com.jlj.kmp.wgpu` / `com.jlj.kmp.wgpu.surface` · `0.9.0`（本地分支，未发渠道） |
| 原生 ABI | **4**（`kmp_wgpu_abi_version = 4`）· ops v7 + `OP_BATCH=300` |
| 后端 | Android Vulkan→GL（老 Exynos GL 优先）· iOS Metal · 鸿蒙 GLES · H5 WebGPU/WebGL2（wasm 异步） |
| 语言 | Kotlin Multiplatform 公开面 + Rust / `wgpu` 30 |
| License | MIT |

## 快速开始

```kotlin
suspend fun demo() {
    val adapter = GPU.requestAdapter() ?: error("no GPU adapter")
    val device = adapter.requestDevice()
    val buffer = device.createBuffer(GPUBufferDescriptor(size = 16, usage = GPUBufferUsage.MAP_READ or GPUBufferUsage.COPY_DST))
    // ...录制命令、device.queue.submit(encoder.finish())...
    buffer.mapAsync(GPUMapMode.READ)
    val bytes = buffer.getMappedRange() // 副本
    buffer.unmap()
}
```

窗口上屏（Android 示例）：

```kotlin
val ctx = AndroidSurfaces.createCanvasContext(surface, width, height)
val fmt = ctx.preferredFormat(device)
ctx.configure(GPUCanvasConfiguration(device = device, format = fmt))
// 渲染到 ctx.getCurrentTexture() 后：
ctx.present()
```

更多：任务模板 → [docs/ai-cookbook.md](docs/ai-cookbook.md)；接入/构建/发版 → [docs/guide.md](docs/guide.md) · [CONTRIBUTING.md](CONTRIBUTING.md)；术语 → [CONTEXT.md](CONTEXT.md)；决定 → [docs/adr/0012](docs/adr/0012-api-surface-consolidation-and-ai-friendly-0.9.md)。

## 边界

- 本仓只做 GPU 原语；不解析 glTF/PNG，不内置特效目录；上层引擎在 `kmp-scene-3d`，UI 在 `KuiklyScene3d`。
- 不支持的路径（`importExternalTexture`、`copyExternalImageToTexture` 等）诚实抛 `GpuException`，不用别的图形栈顶替。

## 常用命令

```bash
./tools/check.sh                         # 总自检：生成器 + Rust 单测 + 四目标 check + 四端编译 + AI 机检
/opt/homebrew/bin/node tools/idlgen/index.mjs   # 改 IDL / 生成器后重生成
cd kmp-wgpu-native && ./build-android.sh | build-ios.sh | build-ohos.sh | build-wasm.sh
```
