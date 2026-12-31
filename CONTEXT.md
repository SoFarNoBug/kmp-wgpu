# kmp-wgpu · 领域术语

跨端 **wgpu 原语库**（Kotlin 脸 + Rust/`wgpu`）。0.9 之后只有一套公开面（ADR 0011 / 0012）；上层 3D 引擎在 `kmp-scene-3d`，UI 在 `KuiklyScene3d`。

**包边界**
- `com.jlj.kmp.wgpu`（模块 `kmp-wgpu`）：全部标准 WebGPU 对象 + 生成类型 + 非标准扩展（`GpuExtensions.kt`）+ 样例（`samples`）。
- `com.jlj.kmp.wgpu.surface`（模块 `kmp-wgpu-surface`）：只放平台窗口入口（`*Surfaces`）与三个糖。

**GPU / GPUAdapter / GPUDevice**
标准 WebGPU 对象。异步操作均为 `suspend`：`GPU.requestAdapter(): GPUAdapter?` → `GPUAdapter.requestDevice(): GPUDevice`。设备由平台/糖统一创建；`GPUDevice` 是资源与命令的唯一入口。
_Avoid_: 旧 0.8 `Device` / `SurfaceDevice` / `WgpuRuntime`（已删）

**GPUCanvasContext**
画布上下文（`configure` / `unconfigure` / `getCurrentTexture` / `present`），由 `*Surfaces.createCanvasContext(原生 surface/canvas, w, h)` 创建。`getCurrentTexture()` 取当前帧纹理，`present()` 上屏后该帧结束。
_Avoid_: `GPU.createCanvasContext`（已删）；把 `GpuSurface` 当画布上下文

**糖（Sugars）**
三个高层便利封装：`ComputeReadback`（无窗口算力回读，`suspend` 创建与计算）、`FullscreenPass`（全屏片元，`tick(dt)` 帧泵）、`ModelPass`（网格+baseColor/光照，`tick(dt)`）。简单任务用糖，其余用标准接口；引擎内部不得依赖糖。`FullscreenPass` 与 `ModelPass` 各自独立（分表）。

**非标准扩展（GpuExtensions）**
不属于 WebGPU IDL 的辅助：`textureCopyBytesPerRow(width, bytesPerPixel)`、`GPUDevice.timestampPeriodNs`、`GPU.isAvailable()`、`GPU.blockedMessage()`、`GPUCanvasContext.preferredFormat(device)` / `resizeCanvas(w,h)`、`nativeCanvasContext(handle,w,h)`（surface 低层桥，应用勿直接调）。

**IdlNativeBridge / TLV ops**
Kotlin 与 Rust 之间的通用 TLV 调度桥：`kmp_wgpu_idl_call/free`（C）、`nativeIdlCall`（Android JNI）、`kmp_wgpu_idl_call` / `kmp_wgpu_idl_call_async` / `kmp_wgpu_idl_canvas_create_web`（wasm）。`OP_BATCH=300` 一次提交整帧编码器命令；`202/205` 为糖用的画布格式/resize 非标准 op。

**GpuException**
公开异常；消息格式「操作 失败: 原生错误（怎么改）」。字段级校验错误不抛异常，走 `pushErrorScope` / `popErrorScope` 返回 `GPUError`。

**样例与冒烟**
`samples/` 九组可编译样例（compute / 清屏 / 三角形 / 混合+MSAA+深度 / 纹理采样 / Query / RenderBundle / 错误作用域 / 画布上屏）；`SmokeRunner.runAll(context?)` 输出 `WG_SMOKE <name>: PASS|FAIL|SKIP <detail>`。

**后端标签**
`adapterInfo.backend`：`wgpu-vulkan` / `wgpu-metal` / `wgpu-gl` / `wgpu-webgpu` / `wgpu-other`。Android 老 Exynos（`HARDWARE/BOARD` 含 exynos/universal9610）旧路径 GL 优先；鸿蒙 headless IDL 实例固定 GLES；iOS Metal。
