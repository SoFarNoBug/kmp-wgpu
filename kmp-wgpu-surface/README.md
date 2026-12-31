# kmp-wgpu-surface

`kmp-wgpu` 的窗口入口与三个糖（0.9，ADR 0012）。无窗口算力可直接只依赖 `kmp-wgpu` 的 `samples` / 标准接口。

| 端 | 入口 |
|---|---|
| Android | `AndroidSurfaces.createCanvasContext(surface, w, h)` · `suspend createFullscreenPass` · `suspend createModelPass` |
| iOS | `IosSurfaces.*`（`metalLayer: COpaquePointer?`）· `ModelPass.create(metalLayer, w, h)` |
| 鸿蒙 | `OhosSurfaces.*`（`nativeWindow: COpaquePointer?`）· `ModelPass.create(nativeWindow, w, h)` |
| H5 | `JsSurfaces.*`（`canvas: HTMLCanvasElement`）· `ModelPass.create(canvas, w, h)` |

| 糖 | 说明 |
|---|---|
| `ComputeReadback` | `suspend createComputeReadback()` + `suspend computeReadback(wgsl, input, workgroups): Result<FloatArray>` |
| `FullscreenPass` | 全屏三角形 + 片元 WGSL（`FrameUniforms`：`u.time`/`u.resolution`）；宿主外泵 `tick(dt)`；未设片元只清屏 |
| `ModelPass` | 网格（pos3+nrm3+uv2）+ baseColor 贴图 + 光照；`tick(dt)`；与 `FullscreenPass` 各自独立 |

简单任务用糖，其余用 `kmp-wgpu` 标准接口；引擎（`kmp-scene-3d`）内部不得依赖糖。0.9 删除了 `GpuSurface` / `SurfaceDevice` / `SurfaceConfiguration` / `PresentQueue` 等旧 Present 概念。接入文档 → [docs/guide.md](../docs/guide.md) · [docs/ai-cookbook.md](../docs/ai-cookbook.md)。
