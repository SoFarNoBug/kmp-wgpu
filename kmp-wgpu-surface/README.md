# kmp-wgpu-surface

可选 **Present / Surface** 模块。只要无窗口算力时，不必依赖本模块。

| 端 | 入口 |
|---|---|
| Android | `AndroidSurfaces.create` / `createFullscreenPass` / `createModelPass` |
| iOS | `IosSurfaces.create`；`ModelPass.create(metalLayer, …)` |
| 鸿蒙 | `OhosSurfaces.create`；`ModelPass.create(nativeWindow, …)` |
| H5 | `JsSurfaces.create`（异步）；`ModelPass.create(canvas, …)`（仅 WebGPU） |

## 能力

**渠道已发：0.6.1**。**tip：0.8**（随 `:kmp-wgpu` tip；ops v6）。

| 类型 | 说明 |
|---|---|
| `GpuSurface` / `SurfaceDevice` | Present Session 壳；`configure` 仅宽高；tip 有 `backendId` |
| `FullscreenPass` | 全屏片元糖；宿主外泵 `tick`；未设片元只清屏 |
| `ModelPass` | 网格 + baseColor/MR；与 Fullscreen **分表** |
| 细 Present（0.5） | `getCurrentTexture` / `present` / `preferredFormat` / `resetDriveMode`；与糖互斥可切换 |
| Present 细资源 / Query（tip 0.8） | 与离屏同形子集；`createQuerySet` 等见 guide |
| caps（0.6） | `SurfaceDevice` 同形 `availableFeatures` / `limits` |
| create `requiredFeatures`（0.6.1） | 低层 `create(..., Set)` 必传；糖 Fullscreen/Model 内部 empty |
| Android Present 后端（tip） | **先 Vulkan，失败再 GL**（分后端单独尝试） |

依赖 [`:kmp-wgpu`](../kmp-wgpu)。接入 → [docs/guide.md](../docs/guide.md)；ADR → [0006](../docs/adr/0006-p4-minimal-fine-present.md) · [0007](../docs/adr/0007-p5-features-limits-query.md) · [0010](../docs/adr/0010-engine-hdr-0.8.md)。
