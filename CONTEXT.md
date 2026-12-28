# kmp-wgpu

跨端 **wgpu 原语库**（Kotlin 脸 + Rust/`wgpu`）：业务按 WebGPU 心智自由组合 GPU 工作；粗块仅为糖。与 Holm / Kuikly 无关。上层 3D 引擎另仓 `kmp-scene-3d`（不进本库）。

**当前 tip 水位：** 细 API **0.7.0** Engine substrate（depth + Instance；ops **v5**；Native **ABI 3**；ADR 0009）。公开发渠道仍可能停在 **0.6.1**，直至 native 重编发车。粗块含 ComputeReadback / FullscreenPass / ModelPass。渠道见 [CHANGELOG](CHANGELOG.md) / [Roadmap](docs/roadmap-wgpu-primitives.md) / [idl-coverage](docs/idl-coverage.md)。

## Language

**Device**:
细 API 的无窗口 GPU 设备：资源创建归属（Buffer / Texture / Pipeline / Sampler 等）。与 Present Session 分表。
_Avoid_: HeadlessDevice, Surface Session 壳叫 Device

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
细 API 侧累计 GPU 命令清单（compute / render pass、TexelCopy* buffer/texture copy 等），提交前可分步记录。命令包：**当前 ops version=4 唯一**（含 `copyBufferToTexture`；ADR 0005）；**v3 及更早已废**。
_Avoid_: 与 Present `tick` 混用；Fullscreen 的 recordFullscreenTick 分表；长期双认旧 ops 版本；`Queue.copyBufferToTexture` 捷径

**CommandBuffer**:
Encoder finish 后的可提交命令包。
_Avoid_: 未 finish 的 Encoder

**TextureDescriptor**:
创建 Texture 的近 WebGPU 描述（size / format / usage / mipLevelCount；本期 dimension 固定 2D）。
_Avoid_: 长期保留扁平四参 createTexture 为唯一面

**Texture**:
细 API 在 `Device` 上创建的 GPU 纹理（format 仅 RGBA8Unorm / RGBA8UnormSrgb；可多级 mip；可作离屏 RT 或采样源）。
_Avoid_: Present swap 纹理；库内 generateMipmap

**TextureView**:
Texture 的视图：RenderPass color attachment 或采样绑定；可选 baseMipLevel / mipLevelCount（默认整链）。
_Avoid_: 与 Present surface view 混称

**Sampler**:
纹理采样规则（近完整 SamplerDescriptor：filter / address / mipmap / lod / compare）。
_Avoid_: 与 Texture 混称；Present 侧隐式采样器当细 API

**TexelCopyTextureInfo** / **TexelCopyBufferInfo** / **TexelCopyBufferLayout** / **Extent3D**:
近 WebGPU 的拷贝/上传坐标与布局对象；用于 `queue.writeTexture`、Encoder `copyTextureToBuffer` / `copyBufferToBuffer`，以及 **0.4** 的 Encoder `copyBufferToTexture`。
_Avoid_: 长期双轨「扁平 copy + IDL copy」

**RenderPipeline**:
渲染管线：VS/FS + vertex layouts + 可选 PipelineLayout + color target format。P2 vertex **仅 Vertex** step。
_Avoid_: FullscreenPass / ModelPass 糖；Instance step（未接）

**RenderPass**:
在 CommandEncoder 上编码的渲染通道（无 depth；load Clear/Load）。可用于离屏 RT，或 **0.5** 起 Present 表上画到 swap（ADR 0006）。`copyTextureToBuffer` / `copyBufferToTexture` 的 `bytesPerRow` 须 256 对齐（`textureCopyBytesPerRow`）。
_Avoid_: 与 Fullscreen/Model 同帧双开 Present；Compute 纹理采样 / storage texture / 库内 generateMipmap

**SurfaceDevice**:
绑窗口 / Surface / MetalLayer / XComponent / Canvas 的 Present Session 句柄壳。与离屏 `Device` **分表**；**0.5** 起可承载细 Present 子集（encoder/submit），不可与离屏 `Device` 混用句柄。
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
