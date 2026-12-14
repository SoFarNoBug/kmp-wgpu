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
细 API 在 `Device` 上创建的 GPU 缓冲（创建 / 写入 / 销毁；可读回时经 staging + map）。
_Avoid_: 仅 label 的占位壳（0.1 已废）

**ShaderModule**:
一段 WGSL 着色器模块，供管线引用。
_Avoid_: 把整份特效目录塞进库

**BindGroupLayout**:
绑定组的「插座说明书」：几个口、各口资源类型（如 storage 只读/可写）。
_Avoid_: 隐式从 WGSL 猜 layout 当唯一公开面

**BindGroup**:
按 BindGroupLayout 把具体 Buffer（等）插到着色器绑定口。
_Avoid_: 与 Present 纹理绑定混称

**PipelineLayout**:
一组 BindGroupLayout 的管线布局（P1 通常仅 `@group(0)`）。
_Avoid_: 与 ComputePipeline 混称

**ComputePipeline**:
计算管线：着色器 + 布局，可被 dispatch。
_Avoid_: FullscreenPass / ModelPass

**CommandEncoder**:
细 API 侧累计 GPU 命令清单（compute / render pass、buffer/texture copy 等），提交前可分步记录；命令包 version=2。
_Avoid_: 与 Present `tick` 混用；Fullscreen 的 recordFullscreenTick 分表；ops v1

**CommandBuffer**:
Encoder finish 后的可提交命令包。
_Avoid_: 未 finish 的 Encoder

**Texture**:
细 API 在 `Device` 上创建的 GPU 纹理（P2：离屏 color RT 子集；format 仅 RGBA8Unorm / RGBA8UnormSrgb）。
_Avoid_: Present swap 纹理；P2 无 Sampler / 无通用 writeTexture

**TextureView**:
Texture 的视图，作 RenderPass color attachment。
_Avoid_: 与 Present surface view 混称

**RenderPipeline**:
渲染管线：VS/FS + vertex layouts + 可选 PipelineLayout + color target format。P2 vertex **仅 Vertex** step。
_Avoid_: FullscreenPass / ModelPass 糖；Instance step（未接）

**RenderPass**:
在 CommandEncoder 上编码的离屏渲染通道（无 depth；load Clear/Load）。`copyTextureToBuffer` 的 `bytesPerRow` 须 256 对齐（`textureCopyBytesPerRow`）。
_Avoid_: Present 一整帧 tick

**SurfaceDevice**:
绑窗口 / Surface / MetalLayer / XComponent / Canvas 的 Present Session 句柄壳。
_Avoid_: Device（Present）, SessionDevice

**GpuSurface**:
Present 表面配置与 `SurfaceDevice` 的成对包装。
_Avoid_: 把 GpuSurface 本身叫 Device

**ComputeReadback**:
无窗口 **粗块糖**：一次 WGSL compute + `FloatArray` 回读。与细 API `Device` 分表命名；P1 起内部走细 API，不另开双轨。
_Avoid_: HeadlessDevice, Headless

**FullscreenPass**:
全屏片元 Present 糖（热换 WGSL 片元 + 宿主外泵 `tick`）。
_Avoid_: 细 API RenderPass（分表）

**ModelPass**:
网格 Present 糖（与 Fullscreen 分表）。
_Avoid_: 完整场景图 / 游戏引擎；细 API 离屏 RenderPass

**Thread affinity**:
细 API `Device`：创建该对象的线程为唯一允许调用线程；违例必须明确报错。
_Avoid_: 库内隐式大锁串任意线程
