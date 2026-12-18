# kmp-wgpu（KMP 原语模块）

跨端 wgpu **原语**（KMP 公共 API）。路人说明见根 [README.md](../README.md)；接入见 [docs/guide.md](../docs/guide.md)；Roadmap 见 [docs/roadmap-wgpu-primitives.md](../docs/roadmap-wgpu-primitives.md)；构建发版见 [开发者文档](../CONTRIBUTING.md)。

## 设计要点

- **类型**：贴近 WebGPU 概念（细 API `Device` / `Queue` / `Buffer` / …）
- **命名（ADR 0001）**：`Device` 仅细 API；Present 用 `SurfaceDevice`；粗块糖用 `ComputeReadback`
- **Present**：可选，见 [`../kmp-wgpu-surface`](../kmp-wgpu-surface)

## 当前能力

| API | 状态 |
| --- | --- |
| `createDevice` / `Device` / `Queue` / `Buffer` | **P0 有**（无窗口；单线程亲和） |
| `DeviceBufferSample` | P0 冒烟（`queue.writeBuffer`） |
| `ShaderModule` / BGL / `ComputePipeline` / `BindGroup` / Encoder / `mapRead` | **P1 有**（ADR 0002） |
| `ComputePipelineSample` | P1 冒烟（细 API 乘 2） |
| `ComputeReadback` / `createComputeReadback*` | 粗块糖（内部走细 API） |
| `Texture` / `TextureView` / `RenderPipeline` / Encoder render + `copyTextureToBuffer` | **P2 有**（ADR 0003；离屏） |
| `RenderPipelineSample` | P2 冒烟（离屏索引三角 + 中心像素） |
| `Sampler` / `queue.writeTexture` / 嵌套 BGL+visibility / `TexelCopy*` | **P3 有**（ADR 0004；离屏采样；无 Present） |
| `CommandEncoder.copyBufferToTexture` / ops v4 | **0.4 有**（ADR 0005；离屏 B→T；无 Present） |
| `TextureSampleSample` | P3/0.4 冒烟（色块采样 + 故意失败） |
| 细 Present（`getCurrentTexture` / present） | **0.5**（ADR 0006；见 `kmp-wgpu-surface` / `FinePresentSample`） |
| `availableFeatures` / `features` / `limits` | **0.6**（ADR 0007；Device + SurfaceDevice） |
| `DeviceCapsSample` | P5 冒烟（查询 + 超限故意失败） |

## ComputeReadback 糖

| API | 说明 |
| --- | --- |
| `createComputeReadback` / `Async` | 无 Surface 粗块句柄（与 Present / 细 API **分表**） |
| `ComputeReadback.computeReadback` / `Async` | 一次粗块：WGSL + `FloatArray` → `FloatArray` |
| `ComputeReadbackSample` | 默认可复现：`out[i]=in[i]*2` |

- Android：同步仅适合**短样本**（含 `*Sample.runSync` / `mapRead`）；大负载用 `*Async`
- H5：只用 Async；宿主挂 `__kmpWgpu.createDevice`
- **勿**对 ComputeReadback 调用 `tick` / `setFragmentShader`
- `copyTextureToBuffer`：`bytesPerRow` 须 **256 对齐**（默认 `textureCopyBytesPerRow`）；staging ≥ `bytesPerRow * height`
- P3：host 写入走 `queue.writeBuffer` / `queue.writeTexture`；Encoder ops **v3**

## Native

实现在 `kmp-wgpu-native/`，产物 `libkmp_wgpu_native.so` / wasm / xcframework。改 Rust 后须重跑各端 `build-*.sh`。
