# kmp-wgpu

跨端 **wgpu 原语库**（Kotlin 脸 + Rust/`wgpu`）：业务按 WebGPU 心智自由组合 GPU 工作；粗块仅为糖。与 Holm / Kuikly 无关。上层 3D 引擎另仓 `kmp-scene-3d`（不进本库）。

**当前分支水位（`feat/wgpu-0.9-webgpu-idl`）：** WebGPU 1.0 IDL 全量对齐（ADR **0011**；Native **ABI 4**）。新公开面在 `com.jlj.kmp.wgpu.idl` 包：`docs/idl/webgpu.idl` 固定快照 → `tools/idlgen` 生成的枚举/字典 + 手写 `GPU` / `GPUAdapter` / `GPUDevice` / 资源 / 管线 / Pass / `GPUCanvasContext`（原生画布：Android Surface / iOS CAMetalLayer / Ohos OHNativeWindow；H5 诚实报错）。**旧 0.8 细 API 暂保留兼容**（未硬破清理，`kmp-scene-3d` 未迁移），公开渠道仍停在 **0.6.1**。粗块含 ComputeReadback / FullscreenPass / ModelPass。渠道见 [CHANGELOG](CHANGELOG.md) / [Roadmap](docs/roadmap-wgpu-primitives.md) / [idl-coverage](docs/idl-coverage.md)。

## Language

**GPUDevice**（0.9 新面）:
WebGPU 1.0 IDL 单一设备：创建 Buffer/Texture/Pipeline/BindGroup/QuerySet、错误作用域、丢失/未捕获错误事件；可作为 `GPUCanvasContext.configure` 的 `device`。与画布上屏共用。`com.jlj.kmp.wgpu.idl.GPUDevice`。
_Avoid_: 与 0.8 旧 `Device` / `SurfaceDevice` 混称；把新 IDL 设备叫 SurfaceDevice

**Device**（0.8 旧面，暂留兼容）:
细 API 的无窗口 GPU 设备：资源创建归属（Buffer / Texture / Pipeline / Sampler 等）。与 Present Session 分表。
_Avoid_: HeadlessDevice, Surface Session 壳叫 Device

**GPUCanvasContext**（0.9 新面）:
WebGPU 画布上下文：`configure(GPUCanvasConfiguration)` / `unconfigure` / `getConfiguration` / `getCurrentTexture` / 扩展 `present()`。由平台入口 `GPU.createCanvasContext(原生 surface)`（surface 模块包装为 `*Surfaces.createCanvasContext`）创建；Android/iOS/鸿蒙可用，H5 诚实报错。
_Avoid_: 把 0.8 的 `GpuSurface` / `SurfaceDevice` 当新画布上下文

**IdlNativeBridge** / **TLV ops**（0.9 新面）:
Kotlin 与 Rust 之间的通用 TLV 调度桥（`kmp_wgpu_idl_call` / JNI `nativeIdlCall`）；ops 号见 `idl_runtime.rs`（1 requestAdapter、10+ buffer、30+ pipeline、70+ encoder、100+ render pass、200+ canvas）。旧 0.8 ops v6 包暂与并存。
_Avoid_: 把旧 ops v6 编号与新 TLV ops 号混读

**Queue**:
隶属于细 API `Device` 的提交队列：`submit`、以及 host 写入 `writeBuffer` / `writeTexture`（近 WebGPU `GPUQueue`）。
_Avoid_: 把 Present tick 叫 Queue submit；在 Device 上挂 write*

**Buffer**:
细 API 在 `Device` 上创建的 GPU 缓冲（创建 / 经 Queue 写入 / 销毁；可读回时经 staging + map）。
_Avoid_: 仅 label 的占位壳（0.1 已废）

**ShaderModule**:
一段 WGSL 着色器模块，供管线引用。
_Avoid_: 把整份特效目录塞进库

**ShaderStage**:
BindGroupLayout 条目的可见性位旗（VERTEX / FRAGMENT / COMPUTE）；创建 layout 时显式必填。
_Avoid_: 按 binding 种类隐式猜测当唯一公开面

**BindGroupLayout**:
绑定组的「插座说明书」：嵌套 buffer / texture / sampler layout + visibility。
_Avoid_: 隐式从 WGSL 猜 layout 当唯一公开面；扁平 BindingType-only（P3 前）

**BindGroup**:
按 BindGroupLayout 把具体 Buffer / TextureView / Sampler 插到着色器绑定口。
_Avoid_: 与 Present 纹理绑定混称；单槽合并 view+sampler

**PipelineLayout**:
一组 BindGroupLayout 的管线布局（P1 通常仅 `@group(0)`）。
_Avoid_: 与 ComputePipeline 混称

**ComputePipeline**:
计算管线：着色器 + 布局，可被 dispatch。
_Avoid_: FullscreenPass / ModelPass

**CommandEncoder**:
细 API 侧累计 GPU 命令清单（compute / render pass、TexelCopy* buffer/texture copy、`copyTextureToTexture`、`writeTimestamp` 等），提交前可分步记录。命令包：**当前 ops version=6 唯一**（0.8 · ADR 0010；含 T→T / timestamp）；**v5 及更早已废**。糖：`generateMipmap`（半尺寸 1:1 blit，非滤波）。
_Avoid_: 与 Present `tick` 混用；Fullscreen 的 recordFullscreenTick 分表；长期双认旧 ops 版本；`Queue.copyBufferToTexture` 捷径；把滤波 mipgen 当本库已交付

**CommandBuffer**:
Encoder finish 后的可提交命令包。
_Avoid_: 未 finish 的 Encoder

**TextureDescriptor**:
创建 Texture 的近 WebGPU 描述（size / format / usage / mipLevelCount；**0.8** 起 `depthOrArrayLayers` + `viewDimension`：`D2` / `CUBE` / `D2_ARRAY`）。
_Avoid_: 长期保留扁平四参 createTexture 为唯一面；假装滤波 mip 已生成

**Texture**:
细 API 在 `Device` 上创建的 GPU 纹理。format：RGBA8 两档 + **0.7** `DEPTH24_PLUS` + **0.8** `RGBA16_FLOAT` / `DEPTH32_FLOAT` / `RG11B10_UFLOAT`；可多级 mip / cube / 2D-array；可作离屏 RT 或采样源。Native：`create_texture` 保留；阵列 / cube 走 `create_texture_ex`。
_Avoid_: Present swap 纹理；把滤波 generateMipmap 当已交付

**TextureView**:
Texture 的视图：RenderPass color / depth 附件或采样绑定；可选 mip；**0.8** `createTextureViewEx` 可带 array layer + dimension。
_Avoid_: 与 Present surface view 混称

**Sampler**:
纹理采样规则（近完整 SamplerDescriptor：filter / address / mipmap / lod / compare）。**0.8** 起 BGL 可声明 `COMPARISON`；采样类型含 `DEPTH` / `UNFILTERABLE_FLOAT`。
_Avoid_: 与 Texture 混称；Present 侧隐式采样器当细 API

**TexelCopyTextureInfo** / **TexelCopyBufferInfo** / **TexelCopyBufferLayout** / **Extent3D**:
近 WebGPU 的拷贝/上传坐标与布局对象；用于 `queue.writeTexture`、Encoder `copyTextureToBuffer` / `copyBufferToBuffer` / `copyBufferToTexture`，以及 **0.8** `copyTextureToTexture`。
_Avoid_: 长期双轨「扁平 copy + IDL copy」

**QuerySet**:
**0.8** 公开：occlusion / timestamp 查询集；`resolveQuerySet`；`writeTimestamp`（需 `TIMESTAMP_QUERY`）。缺 feature 须诚实失败，上层可 `gpuMs=NaN`。
_Avoid_: 把未实现端假装已交付；把 Query 当 HDR 主路径 blocker

**RenderPipeline**:
渲染管线：VS/FS + vertex layouts + 可选 PipelineLayout + color target；**0.7** depthStencil + `VertexStepMode.INSTANCE`；**0.8** 闸门允许 HDR 色附件与 `DEPTH32_FLOAT` depth。
_Avoid_: FullscreenPass / ModelPass 糖

**RenderPass**:
在 CommandEncoder 上编码的渲染通道（可选 depth；load Clear/Load）。可用于离屏 RT，或 **0.5** 起 Present 表上画到 swap（ADR 0006）。`copyTextureToBuffer` / `copyBufferToTexture` 的 `bytesPerRow` 须 256 对齐（`textureCopyBytesPerRow`）。
_Avoid_: 与 Fullscreen/Model 同帧双开 Present；Compute 纹理采样 / storage texture 必交付；滤波 mipgen

**SurfaceDevice**:
绑窗口 / Surface / MetalLayer / XComponent / Canvas 的 Present Session 句柄壳。与离屏 `Device` **分表**；**0.5** 起可承载细 Present 子集（encoder/submit）；tip 可走 Present 细资源 / Query。`backendId`（及 `surfaceBackendId`）暴露运行时后端标签（如 `wgpu-m0` / `wgpu-m0-gl`）。
_Avoid_: Device（Present）, SessionDevice；把离屏 Buffer 挂到 Present 表却当同一 Device

**GpuSurface**:
Present 表面配置与 `SurfaceDevice` 的成对包装；**0.5** 起公开 `getCurrentTexture` / `present`（近 WebGPU）；`SurfaceConfiguration` 仍仅宽高。
_Avoid_: 把 GpuSurface 本身叫 Device；完整 GPUCanvasConfiguration 字典（本波非目标）

**ComputeReadback**:
无窗口 **粗块糖**：一次 WGSL compute + `FloatArray` 回读。与细 API `Device` 分表命名；P1 起内部走细 API，不另开双轨。
_Avoid_: HeadlessDevice, Headless

**FullscreenPass**:
全屏片元 Present 糖（热换 WGSL 片元 + 宿主外泵 `tick`）。与细 Present **互斥**（同一 Session 同时只许一种驱动）。
_Avoid_: 与细 Present 同帧混用

**ModelPass**:
网格 Present 糖（与 Fullscreen 分表）。
_Avoid_: 完整场景图 / 游戏引擎；细 API 离屏 RenderPass

**Thread affinity**:
细 API `Device`：创建该对象的线程为唯一允许调用线程；违例必须明确报错。
_Avoid_: 库内隐式大锁串任意线程

**Feature**:
精选 optional GPU 能力名（近 WebGPU；短表可扩）。用于查询与按表开启（`requiredFeatures`）。
_Avoid_: 把全量 wgpu Features 一次性冻进公开面；用自由字符串当唯一契约

**requiredFeatures**:
创建细 API `Device` / Present 低层 `GpuSurface` 时业务声明的 **必须启用** Feature 集合（可空）。缺任一支持 → create 失败。糖创建不透传（内部空集）。
_Avoid_: 与 `availableFeatures` 混称；当成创建后可再改的开关；糖工厂对外暴露同名参（0.6.1 不透传）

**availableFeatures**:
创建 Device / SurfaceDevice 时缓存的 **adapter 快照**：这台机器支持哪些精选 Feature（未必已启用）。
_Avoid_: 与已启用 `features` 混称；当成 required 列表本身

**features** (enabled):
本 Device / SurfaceDevice **已启用**的 Feature 集合。0.6.1 起：至少包含创建时的 `requiredFeatures`（`containsAll`）；`emptySet()` 创建则空/近空。
_Avoid_: 用 `features` 表示「机器支持啥」（那是 availableFeatures）；要求与 required 集合全等

**SupportedLimits**:
本 Device / SurfaceDevice **实际夹紧后**的精选上限（如 maxTextureDimension2D、maxBufferSize）。超限创建须诚实失败。
_Avoid_: 把 adapter 原始理论上限冒充当前 Device limits；全量 GPUSupportedLimits 当本波必交付
