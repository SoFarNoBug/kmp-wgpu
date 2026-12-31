# Changelog

## Unreleased

### 0.9.0 — 收口后全量验证与缺陷修复（2026-12-31）

- [FIX] `pipeline_render.rs` `multisample.mask`：Kotlin `Int` `0xFFFFFFFF`(-1) 经 TLV 为 i64，`u32_field` 负数夹成 0 → 管线 mask=0 丢弃全部片段（H5 引擎画面纯黑 / HDR 只有清屏色）；改 `as_i64` 取低 32 位
- [FIX] `canvas.rs` `op_canvas_configure`：按 `surface.get_capabilities` 校验格式，`alphaMode`/`presentMode` 不支持时回退首个可用项（Android Surface 仅支持 `Inherit` 曾报 `Surface is not configured`）
- [FIX] `android_jni.rs`：panic 响应带 `detail`
- [TEST] 四端 native 产物最终重编（android so / ios xcframework / ohos so / npm wasm；wasm 必含 mask 修复）；Rust 宿主单测 19/19；`tools/check.sh` ALL CHECKS PASS
- [TEST] Android 三星 SM-A505F：`SmokeRunner.runAll(ctx)` 10/10 PASS（含 `canvasPresent` 64x64 / `backend=wgpu-vulkan`）+ 迁移引擎 `pbrEngine` PASS
- [TEST] iOS iPhone Duo 模拟器（iOS 27.1）：`SmokeRunner.runAll(ctx)` 10/10 PASS（含 `canvasPresent` 256x256 / `backend=wgpu-metal`）+ App 首页 PBR 立方体可见；物理真机未跑
- [TEST] 鸿蒙 Mate 60 Pro（ALN-AL00，HarmonyOS 6.0.0.125）：`SmokeRunner.runAll(ctx)` 10/10 PASS（含 `canvasPresent` 256x256 / `backend=wgpu-gl`）+ App 首页 PBR 立方体可见（`draws=1 tris=12 fps=28`）
- [TEST] H5：`npm run h5-smoke` ALL PASS 4/4 页（home / models-SittingBox / models-LittlestTokyo / lights），使用 0.9 IDL wasm（WebGPU 后端，HDR 后处理路径）
- [DOC] `docs/device-check-list-0.9.md` 更新为最终结果；生成器画布备注改为含 H5 `HTMLCanvasElement`；`docs/idl-coverage.md` 重生成

### 0.9.0 — 公开面收口 + AI 友好改造（分支 `feat/wgpu-0.9-webgpu-idl`，本地提交、未发渠道）

- [BREAK] 删除全部旧 0.8 公开 API（`WgpuTypes`/`DeviceApi`/`PresentDeviceApi`/`GenerateMipmap` 及旧平台 `Wgpu*`/旧样例/根 `sample/`），不设 `@Deprecated`；标准公开面包名由 `com.jlj.kmp.wgpu.idl` **迁回 `com.jlj.kmp.wgpu`**；版本号 `0.9.0`
- [BREAK] 异步只留 `suspend`：删除公开 `*Async(onDone)` / `*Sync` / `*Blocking`；`GPU.requestAdapter()` 返回 `GPUAdapter?`；`GPUBuffer.mapAsync()` 返回 `Unit`，数据经 `getMappedRange()`（副本）
- [BREAK] 公开异常 `GpuException`（消息「操作 失败: 原生错误（怎么改）」）；新增非标准扩展文件 `GpuExtensions.kt`（`textureCopyBytesPerRow`、`GPUDevice.timestampPeriodNs`、`GPU.isAvailable()`、`GPU.blockedMessage()`、`GPUCanvasContext.preferredFormat/resizeCanvas`、`nativeCanvasContext`）
- [CHANGE] `GPUCommandEncoder` 改为 Kotlin 侧录命令、`finish()` 走新原生 `OP_BATCH=300` 一次提交整帧（pass encoder 与 encoder 共用录制器）
- [CHANGE] `kmp-wgpu-surface` 重划：只留平台入口 `*Surfaces.createCanvasContext` + 三个糖；删除 `GpuSurface`/`SurfaceConfiguration`/`SurfaceTexture`/`PresentQueue`/`SurfaceDevice`/`resizePlatform` 与旧样例；`GPU.createCanvasContext` 删除（仅保留 surface 入口）
- [CHANGE] 三个糖改接 0.9 实现（不再有旧 Rust 后端）：`ComputeReadback` 改 `suspend` 创建与计算；`FullscreenPass`/`ModelPass` 为 Kotlin 公共实现（全屏三角 + 片元 WGSL / 网格+baseColor+GGX 光照），`*Surfaces.createFullscreenPass` / `createModelPass` / `ModelPass.create` 参数与返回不变、仅加 `suspend`（见 ADR 0012 §B）
- [ADD] 0.9 原生扩展 op：`202` 画布首选格式、`205` 画布 resize；设备创建响应新增 `timestampPeriodNs`
- [ADD] **H5 补齐**：`idl_runtime` 编入 wasm32（`BROWSER_WEBGPU | GL`），新增 `wasm_ops.rs` 异步门面（1/2/12/28/51/63）与导出 `kmp_wgpu_idl_call` / `kmp_wgpu_idl_call_async` / `kmp_wgpu_idl_canvas_create_web`；JS 桥改真可用 + Promise（依赖页面 `window.__kmpWgpu` 契约）
- [ADD] Rust 收口：删除旧 `primitives`/`fullscreen_pass`/`model_pass`/`compute_readback`/`session`/`ios_c_api`/`ohos_c_api`/`device_caps`/`fine_api_ops`/`handle_kind`/`offscreen_fine_c`/`error_bridge`/`shaders`；`idl_runtime` 按对象族拆为 `idl_runtime/` 模块；`android_jni.rs` 只留 `nativeIdlCall` + `nativeIdlCanvasCreate`（符号迁到 surface 类）；C 头文件精简
- [ADD] 生成器升级：包名 `com.jlj.kmp.wgpu`；生成物拆 `GpuEnums.kt` / `GpuDescriptors.kt` / `GpuDescriptorWriters.kt`；自动产出 `docs/api-reference.md`
- [ADD] AI 友好：根 `AGENTS.md`、`docs/ai-cookbook.md`（每个代码块绑定样例）、`com.jlj.kmp.wgpu.samples` 九组样例 + `SmokeRunner`（`WG_SMOKE` 行）、总自检 `tools/check.sh`、机检 `tools/check-ai-hygiene.mjs`
- [TEST] Rust 宿主测试 19/19（含 OP_BATCH 顺序执行/错误序号）；wasm32 `cargo check` 通过；四端 Kotlin 编译通过

### 0.9.0 — WebGPU 1.0 IDL 对齐实现记录（已并入上面收口条目）

- [ADD] 固定官方 `docs/idl/webgpu.idl`（W3C CRD 2026-11-16）+ `tools/idlgen` 零依赖生成器（枚举 / 字典 / TLV 编解码 / 覆盖账本；账本缺项构建失败）
- [ADD] Rust 通用 IDL TLV 运行时（`idl_runtime.rs`）：requestAdapter/requestDevice、Buffer/Texture/Sampler/Shader/CompilationInfo、BGL/BindGroup/PipelineLayout、ComputePipeline / RenderPipeline（blend/多 target/MSAA/模板/深度偏移/顶点布局）、QuerySet、Queue、CommandEncoder + ComputePass / RenderPass 全命令、错误作用域；`kmp_wgpu_idl_call/free` C ABI、Android `nativeIdlCall` JNI、wasm 入口
- [ADD] Kotlin 0.9 IDL 公开面（`com.jlj.kmp.wgpu.idl`）：生成枚举/字典 + `GPU`/`GPUAdapter`/`GPUDevice`/`GPUBuffer`/`GPUTexture`… 资源与管线类、`FeatureSet`（枚举+字符串双视图）、完整 `GPUSupportedLimits` 属性、错误作用域、计算/渲染通道命令、四端 `IdlNativeBridge`（H5 当前诚实报错）
- [BREAK] Native ABI → **4**（`kmp_wgpu_abi_version = 4`）
- [NOTE] 已重编入库四端 native 产物：Android jniLibs / iOS xcframework / 鸿蒙 dist+ohpm+ohosApp / npm wasm；`GPUSupportedLimits` 部分字段按 wgpu 30 可得值填充
- [ADD] RenderBundleEncoder / executeBundles（wgpu RenderBundle；宿主端到端测试通过；wgpu 30 bundle 内调试标记为 no-op、setImmediates 不支持诚实报错）
- [ADD] `GPUPipelineBase.getBindGroupLayout`（自动布局回查）、计算通道 `setImmediates`、`GPUSupportedLimits` 36 字段全量输出
- [ADD] 设备丢失与未捕获错误捕获：`set_device_lost_callback` / `on_uncaptured_error`，`pollLost` / `takeUncaptured` 运行时 ops；Kotlin `GPUDevice.lost()`（非阻塞查询）、`onlost`、`onuncapturederror`（事件泵在每次 GPU 调用后投递）
- [ADD] 原生画布接线：`GPUCanvasContext`（`configure` / `unconfigure` / `getConfiguration` / `getCurrentTexture` / `present`）+ 平台入口 `GPU.createCanvasContext`（Android `Surface` / iOS `CAMetalLayer*` / 鸿蒙 `OHNativeWindow*`；H5 诚实报错），C 导出 `kmp_wgpu_idl_canvas_create_{metal,ohos}`、JNI `nativeIdlCanvasCreate`
- [FIX] 手写 TLV 请求可选字段缺省时补齐 `null`（`mapAsync` / `writeBuffer` / `copyBufferToBuffer` / `clearBuffer` / `setVertexBuffer` / `setIndexBuffer` / `setImmediates` / `requiredLimits`），修正 `setIndexBuffer`、`setImmediates` 字典计数；`GPUBuffer.mapSync`、`GPUCommandEncoder` debug 组、`dispatchIndirect` 字段名等真机冒烟验证通过
- [FIX] `GPUPass` debug 组命令 op 号统一为 85/86/87；RenderBundle debug 使用 kind；CommandEncoder 级 debug 接受为 no-op；后端标签按 `wgpu::Backend` 如实返回（不再一律 `wgpu-other`）
- [TEST] iOS 模拟器冒烟通过（iPhone Duo / iOS 27.1 / backend=wgpu-metal，KuiklyScene3d iOS 壳临时注入）：compute / caps / clear / triangle / bundle / errscope / exttex / copyext 8/8
- [TEST] H5 浏览器冒烟通过（KuiklyScene3d h5-smoke，使用 0.9 重编 wasm）：home / models-SittingBox / models-LittlestTokyo / lights 4/4；0.9 IDL TLV 运行时仍未编入 wasm（H5 调用新 IDL API 诚实报错）
- [FIX] Android `AndroidWgpuPlatform.nativeIdlCall` / `nativeIdlCanvasCreate` 改为公开 `external`（原 `internal` 触发 Kotlin 名称修饰 `$kmp_wgpu_debug`，JNI 找不到实现）
- [FIX] 老 Exynos/Mali 设备（SM-A505F / exynos9610）Android Present / ModelPass 采用 GL 优先（Vulkan 会话创建成功但首帧崩溃）；其余设备仍 Vulkan→GL
- [FIX] 鸿蒙 IDL `wgpu` 实例改用 GLES（Vulkan 后端在华为驱动连续创建设备会在 `vkCreateBindGroupLayout` 原生崩溃）；真机 8/8 冒烟通过（Mate 60 Pro / ALN-AL00）
- [ADD] 回调调度器 `GPUCallbackScheduler`：`*Async(onDone)` 默认投递各端主线程（Android Main Looper / iOS 主队列 / H5 事件循环；鸿蒙当前 inline）；`GPUAdapter.requestDevice(descriptor, scheduler)` 可传自定义调度器；native 同步便捷面 `requestAdapterSync` / `requestDeviceSync` / `mapSync` / `popErrorScopeSync`
- [ADD] `GPUAdapterInfo.subgroupMinSize` / `subgroupMaxSize`；样例 `IdlComputeSample` + `IdlFeatureSamples`（caps、render clear、render triangle、render bundle、error scope、external texture 诚实失败、canvas clear+present）；`kmp-wgpu-surface` 增 `*Surfaces.createCanvasContext`
- [NOTE] 仍未接线：`GPUExternalTexture`（上游 wgpu 30 限制，诚实失败）、`copyExternalImageToTexture`、H5 wasm IDL 运行时（JS 桥诚实报错）；旧 0.8 API 暂保留兼容层、`kmp-scene-3d` 未迁移
- [NOTE] 旧 0.8 ops v6 命令包与 0.9 IDL TLV 运行时并存；0.7/0.8 渠道包不单独发，0.9 渠道包待上述缺口闭环后另行确认


### 0.8 · Engine-HDR（ADR 0010 · Wave A tip 可用）

- [BREAK] Encoder ops **version=6 唯一**（增 `COPY_TEXTURE_TO_TEXTURE=16` / `WRITE_TIMESTAMP=17`；拒收 v5）
- [ADD] `TextureFormat.RGBA16_FLOAT` / `DEPTH32_FLOAT` / `RG11B10_UFLOAT`；管线闸门允许 HDR 色 + DEPTH32 depthStencil
- [ADD] `TextureSampleType.DEPTH` / `UNFILTERABLE_FLOAT`；`SamplerBindingType.COMPARISON`；BGL 放行 `CUBE` / `D2_ARRAY`
- [ADD] `TextureDescriptor.depthOrArrayLayers` + `viewDimension`；`createTextureEx` / `createTextureViewEx`（Android JNI + iOS/Ohos C；H5 有方法则走，否则回退）
- [ADD] Present `createTexture` → `createTextureEx`（阵列 / cube 与离屏对齐）
- [ADD] `BufferUsage.QUERY_RESOLVE`；`SurfaceDevice.createQuerySet` / `resolveQuerySet`；Present `mapRead`；`timestampPeriod` / `timestampPeriodNs`
- [ADD] `CommandEncoder.copyTextureToTexture`；`generateMipmap`（半尺寸 1:1 blit，非滤波）
- [ADD] `QuerySet` / `Device.createQuerySet` / `resolveQuerySet` / `CommandEncoder.writeTimestamp`（需 `TIMESTAMP_QUERY`；缺 feature 抛错，上层可 NaN）
- [ADD] `SurfaceDevice.backendId` / `WgpuPlatform.surfaceBackendId`（Present 后端标签，供上层 GLES 安全回退）
- [MODIFY] Android Present：**分后端单独尝试**，顺序固定 **先 Vulkan，失败再 GL**（勿 `VULKAN|GL` 联合枚举；部分 Mali 联合枚举会 SIGSEGV）
- [NOTE] tip 文档水位已抬到 **0.8**；渠道包（Maven/npm/ohpm/Pod）仍未发 0.8；发版前须重跑各端 `build-*.sh` 并入库。H5 若无 Query/ViewEx 导出则该端能力仍 BLOCKED

### 既有 tip（含 0.7 substrate 与 Present 细资源）

- [ADD] Present Session 细资源：`FineGpu` + `handle_kind` 分流；`SurfaceDevice.createBuffer/Texture/ShaderModule/BindGroup*/Pipeline*/writeBuffer`（与离屏同形子集）
- [ADD] Android JNI / iOS·Ohos C：Present handle 可走 create_*（勿误 `from_headless`）
- [MODIFY] `Buffer`/`Texture`/`ShaderModule`/`BindGroup*`/`PipelineLayout`/`RenderPipeline` 归属改为 `FineGpuOwner`（离屏兼容 `device` getter）
- [MODIFY] H5 wasm glue 入库 SoT 仅 `kmp-wgpu-native/npm/`；删除 `kmp-wgpu/src/jsMain/resources/kmp-wgpu-native/` 重复副本；`build-wasm.sh/.ps1` 默认只写 npm（可选 `HOLM_H5_RES`）
- [MODIFY] `.gitattributes`：`kmp_wgpu_native.js` 标 `linguist-generated`（语言条不计生成胶水）
- [NOTE] Android native tip 已重编入库 jniLibs；iOS/Ohos/wasm 发版前仍须 `build-*.sh`

## 0.7.0 — 2026-12-28

Engine substrate（ADR 0009）：为 `kmp-scene-3d` 等自研引擎提供 depth + Instance 地板。相对 **0.6.1** 硬破（ops **v5** · Native **ABI 3**）。渠道包待重编 native 后发车。

- [ADD] `TextureFormat.DEPTH24_PLUS`；`DepthStencilState`；`beginRenderPass(..., depthStencilView=)`；`createRenderPipeline(..., depthStencil=)`
- [ADD] `VertexStepMode.INSTANCE`（blob step_mode native 生效）；`draw`/`drawIndexed` 的 `instanceCount` 可用
- [BREAK] Encoder ops **version=5 唯一**（拒收 v4）；`kmp_wgpu_abi_version` → **3**
- [ADD] Sample：`DepthRenderSample` · `InstanceDrawSample` · surface `DepthInstancePresentSample`
- [ADD] [docs/idl-coverage.md](docs/idl-coverage.md) 骨架
- [NOTE] 新引擎主路径 → `kmp-scene-3d`；糖（Fullscreen/ModelPass）保留兼容
- [NOTE] 发版前须重跑 `kmp-wgpu-native/build-*.sh` 并入库各端产物

## 0.6.1 — 2026-12-19

细 API 线首发渠道包：累计 tip **0.2–0.6.1**（P0–P5 + 按表开启）+ ModelPass；Native **ABI 2**。相对公开发 **0.1.0** 为硬破（命名分表、ops v4、`requiredFeatures` 必传等）。**Holm 本波不抬依赖**，未迁宿主勿换 Central / native 0.6.1。

### 相对 0.1.0 的能力摘要

- [ADD] 细 API：`Device` / `Buffer` / Compute / 离屏 Render / 纹理采样 / `copyBufferToTexture`（ops **v4**）/ 细 Present / caps 查询
- [ADD] `requiredFeatures` 按表开启（ADR 0008）；缺支持 → create 失败；糖内部 `emptySet()` 不透传
- [ADD] 粗块糖：`ComputeReadback` · `FullscreenPass` · **ModelPass**（UV + baseColor + MR + 多灯；与 Fullscreen 分表）
- [BREAK] Present 壳 `Device` → `SurfaceDevice`；`HeadlessDevice` → `ComputeReadback`；无参 `createDevice` 删除
- [BREAK] Native ABI：`kmp_wgpu_abi_version` → **2**；device/session create 带 feature mask
- [ADD] Sample：`DeviceBuffer` / `ComputePipeline` / `RenderPipeline` / `TextureSample` / `FinePresent` / `DeviceCaps` / `DeviceFeatures`
- 细节 → [ADR 0001–0008](docs/adr/) · [Roadmap](docs/roadmap-wgpu-primitives.md) · [guide](docs/guide.md)

### 分发渠道（0.6.1）

| 渠道 | 坐标 / 包 | 状态 |
|---|---|---|
| Maven Central | `io.github.sofarnobug:kmp-wgpu:0.6.1` · `kmp-wgpu-surface:0.6.1` | **已发**（2026-12-19） |
| git tag | `0.6.1`（含入库 xcframework） | **已推** |
| CocoaPods | `KmpWgpuNative` `0.6.1` | **Trunk 只读** → `:git` + `:tag => '0.6.1'` |
| ohpm | `@jlj/kmp-wgpu-native@0.6.1` | **已提交审核** |
| npm | `@sofarnobug/kmp-wgpu-native@0.6.1` | **已发** |
| GitHub Release | [0.6.1](https://github.com/SoFarNoBug/kmp-wgpu/releases/tag/0.6.1) | **已建** |

### 切片记事（原 tip Unreleased）

#### 0.6.1 · P5 扩展：按表开启（ADR 0008）

- [BREAK] 删除无参 `createDevice` / `createDeviceAsync`；改为必传 `requiredFeatures: Set<Feature>`（可 `emptySet()`）；Present 低层 `*Surfaces.create(..., requiredFeatures)` 对称
- [BREAK] Native ABI：`kmp_wgpu_device_create(mask)` / `session_create_*(…, mask)` / JNI·wasm 同形；`kmp_wgpu_abi_version` → **2**
- [ADD] 创建时把 `requiredFeatures` 写入 wgpu `required_features`；成功后 `features.containsAll(required)`；缺则 create 失败（文案含 `required feature not supported` + 名）
- [ADD] `DeviceFeaturesSample`（可移植开启成功 + 缺失项失败；六项全有则 SKIP）
- [NOTE] 糖不透传（内部 `emptySet()`）；不扩 Feature 枚举；无「用上」新 TextureFormat；无 optionalFeatures / Adapter
- [NOTE] H5 宿主须挂 `__kmpWgpu.createDevice(mask)` / `createSession(canvas, mask)`

#### 0.6 · P5 能力矩阵查询（ADR 0007）

- [ADD] `Feature` 精选枚举；`SupportedLimits`；`Device` / `SurfaceDevice`：`availableFeatures` / `hasFeature` / `features` / `limits`
- [ADD] native：创建时缓存 adapter features + device limits；查询 ABI；`createBuffer` / `createTexture` 超限预检（文案含 `limits exceeded`）
- [ADD] `DeviceCapsSample`

#### 0.5 · P4 最小细 Present（ADR 0006）

- [ADD] `GpuSurface.getCurrentTexture` / `present` / `preferredFormat` / `resetDriveMode`；`SurfaceTexture`；`SurfaceDevice.createCommandEncoder` + `PresentQueue`
- [ADD] `FinePresentSample`；与 Fullscreen 互斥可切换；`ModelPass` 分表 Session

#### 0.4 · P3 收齐（ADR 0005）

- [BREAK] Encoder 命令包 **ops version=4 唯一**
- [ADD] `CommandEncoder.copyBufferToTexture`；`TextureSampleSample` 主路径 B→T

#### 0.3 · P3 / P2（ADR 0004 / 0003）

- [ADD] Sampler / `writeTexture` / 嵌套 BGL；离屏 Render + `copyTextureToBuffer`

#### 0.2 · P1 / P0（ADR 0002 / 0001）

- [ADD] Compute 细 API；`createDevice` + `Buffer`；命名分表 `SurfaceDevice` / `ComputeReadback`

#### ModelPass

- [ADD] 四端 ModelPass：UV + baseColor RGBA + metallic/roughness + 多灯；surface 优先非 sRGB

---

## 0.1.0 — 2026-11-17 / 11-18

首发：ComputeReadback 回读 + FullscreenPass Present（四端）；故意 ABI break（无 liquid / scene / ClearTri）。

### 分发渠道（历史 · 粗块首发）

| 渠道 | 坐标 / 包 | 状态 |
|---|---|---|
| Maven Central | `io.github.sofarnobug:kmp-wgpu:0.1.0` · `kmp-wgpu-surface:0.1.0` | **已发** |
| git tag | `0.1.0`（含入库 xcframework） | **已推** |
| CocoaPods | `KmpWgpuNative` `0.1.0` | **trunk 已收** |
| ohpm | `@jlj/kmp-wgpu-native@0.1.1` | **已过审公开** |
| npm | `@sofarnobug/kmp-wgpu-native@0.1.0` | **已发** |
| GitHub Release | [0.1.0](https://github.com/SoFarNoBug/kmp-wgpu/releases/tag/0.1.0) | **已建** |

### 其它

- iOS Pod：最低部署 **15.0**；xcframework 仅 **arm64**（含 sim）
- 鸿蒙 ohpm `0.1.1`：相对 `0.1.0` 补 `dependencies: {}`；可走公开源
