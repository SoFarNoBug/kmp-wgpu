# kmp-wgpu

跨端 **wgpu 原语库**（Kotlin 脸 + Rust/`wgpu`）：业务按 WebGPU 心智自由组合 GPU 工作；粗块仅为糖。与 Holm / Kuikly 无关。

## Language

**Device**:
细 API 的无窗口 GPU 设备：资源创建归属（Buffer / 后续 Pipeline 等）。与 Present Session 分表。
_Avoid_: HeadlessDevice, Surface Session 壳叫 Device

**Queue**:
隶属于细 API `Device` 的提交队列（P0 可薄封装）。
_Avoid_: 把 Present tick 叫 Queue submit

**Buffer**:
细 API 在 `Device` 上创建的 GPU 缓冲（P0：创建 / 写入 / 销毁）。
_Avoid_: 仅 label 的占位壳（0.1 已废）

**SurfaceDevice**:
绑窗口 / Surface / MetalLayer / XComponent / Canvas 的 Present Session 句柄壳。
_Avoid_: Device（Present）, SessionDevice

**GpuSurface**:
Present 表面配置与 `SurfaceDevice` 的成对包装。
_Avoid_: 把 GpuSurface 本身叫 Device

**ComputeReadback**:
无窗口 **粗块糖**：一次 WGSL compute + `FloatArray` 回读。与细 API `Device` 分表命名，内部可走同一无窗口运行时。
_Avoid_: HeadlessDevice, Headless

**FullscreenPass**:
全屏片元 Present 糖（热换 WGSL 片元 + 宿主外泵 `tick`）。
_Avoid_: 通用 RenderPass

**ModelPass**:
网格 Present 糖（与 Fullscreen 分表）。
_Avoid_: 完整场景图 / 游戏引擎

**Thread affinity**:
细 API `Device`：创建该对象的线程为唯一允许调用线程；违例必须明确报错。
_Avoid_: 库内隐式大锁串任意线程
