# kmp-wgpu-surface

可选 **Present / Surface** 模块。只要无窗口算力时，不必依赖本模块。

| 端 | 入口 |
|---|---|
| Android | `AndroidSurfaces.create` / `createFullscreenPass` / `createModelPass` |
| iOS | `IosSurfaces.create`；`ModelPass.create(metalLayer, …)` |
| 鸿蒙 | `OhosSurfaces.create`；`ModelPass.create(nativeWindow, …)` |
| H5 | `JsSurfaces.create`（异步）；`ModelPass.create(canvas, …)`（仅 WebGPU） |

核心类型：`GpuSurface`、`FullscreenPass`（片元）、`ModelPass`（网格 + baseColor/MR；与 Fullscreen **分表**）。

**0.5（ADR 0006）：** 细 Present——`getCurrentTexture` / `present` / `preferredFormat`；`FinePresentSample`；与 Fullscreen/Model 互斥；宿主外泵。见 [docs/adr/0006-…](../docs/adr/0006-p4-minimal-fine-present.md)。

依赖 [`:kmp-wgpu`](../kmp-wgpu)。接入示例见 [docs/guide.md](../docs/guide.md)。
