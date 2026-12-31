# kmp-wgpu（KMP 原语模块）

跨端 wgpu **原语**（KMP 公共 API）。路人说明见根 [README.md](../README.md)；接入见 [docs/guide.md](../docs/guide.md)；Roadmap 见 [docs/roadmap-wgpu-primitives.md](../docs/roadmap-wgpu-primitives.md)；构建发版见 [CONTRIBUTING](../CONTRIBUTING.md)。

## 设计要点

- **类型**：贴近 WebGPU（细 API `Device` / `Queue` / `Buffer` / …）
- **命名（ADR 0001）**：`Device` 仅细 API；Present 用 `SurfaceDevice`；粗块糖用 `ComputeReadback`
- **Present**：可选，见 [`../kmp-wgpu-surface`](../kmp-wgpu-surface)

## 当前能力

**渠道已发：0.6.1**。**tip：0.8**（ops **v6** · ADR 0010；含 0.7 substrate）。

| API | 状态 |
|---|---|
| `createDevice` / `Device` / `Queue` / `Buffer` | **有**（P0；单线程亲和） |
| `ShaderModule` / BGL / `ComputePipeline` / `BindGroup` / Encoder / `mapRead` | **有**（P1） |
| `Texture` / `TextureView` / `RenderPipeline` / render pass / `copyTextureToBuffer` | **有**（P2 离屏） |
| `Sampler` / `queue.writeTexture` / 嵌套 BGL / `TexelCopy*` | **有**（P3） |
| `CommandEncoder.copyBufferToTexture` | **有**（0.4；tip ops **v6**） |
| depth / Instance | **tip**（0.7 · ADR 0009） |
| HDR 格式 / T→T / cube·array / Query / `generateMipmap` | **tip**（0.8 · ADR 0010） |
| `SurfaceDevice.backendId` | **tip**（0.8） |
| `availableFeatures` / `features` / `limits` | **有**（0.6；Device + SurfaceDevice） |
| `createDevice(requiredFeatures)` 按表开启 | **有**（0.6.1；缺则失败；糖不透传） |
| `DeviceFeaturesSample` | 0.6.1 冒烟（开启 + 缺失失败 / SKIP） |
| `ComputeReadback` 糖 | **有**（内部走细 API） |
| 细 Present | **有**（0.5；见 `kmp-wgpu-surface`） |

冒烟：`DeviceBufferSample` · `ComputePipelineSample` · `RenderPipelineSample` · `TextureSampleSample` · `DeviceCapsSample` · `DepthRenderSample` · `InstanceDrawSample` · `ComputeReadbackSample`。

## ComputeReadback 糖

| API | 说明 |
|---|---|
| `createComputeReadback` / `Async` | 无 Surface 粗块句柄（与 Present / 细 API **分表**） |
| `computeReadback` / `Async` | 一次：WGSL + `FloatArray` → `FloatArray` |
| `ComputeReadbackSample` | 默认可复现 `out[i]=in[i]*2` |

- Android：同步仅**短样本**；大负载 `*Async`
- H5：只用 Async；宿主挂 `__kmpWgpu.createDevice`
- **勿**对 ComputeReadback 调用 `tick` / `setFragmentShader`
- host 写入走 `queue.writeBuffer` / `queue.writeTexture`；tip Encoder ops **v6**（渠道 0.6.1 为 v4）
- `copyTextureToBuffer`：`bytesPerRow` 须 **256 对齐**（`textureCopyBytesPerRow`）

## Native

实现在 `kmp-wgpu-native/`。改 Rust 后须重跑各端 `build-*.sh`。
