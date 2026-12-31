# kmp-wgpu · 接入指南

给**已决定接入**的工程同学。产品定位与最小示例见根 [README.md](../README.md)。构建 / 发版 → [CONTRIBUTING](../CONTRIBUTING.md)。术语 → [CONTEXT.md](../CONTEXT.md)。切片 → [Roadmap](roadmap-wgpu-primitives.md)。

## 前置

1. **Kotlin Multiplatform**（或单端 Kotlin）宿主。
2. 按端打入 **native**（`.so` / xcframework / wasm）。只加 Maven、不带 native → create 失败或 `UnsatisfiedLinkError`。
3. **公开发 0.6.1 能力水位：**
   - 粗块：`ComputeReadback` · `FullscreenPass` · `ModelPass`
   - 细 API：**P0–P5 + 0.6.1**（caps 查询与按表开启 `requiredFeatures`；Native **ABI 2**）
4. **tip 0.8（未发渠道）**：含 0.7 depth/Instance + Engine-HDR（ops **v6** · ABI **3** 加法；ADR 0010）。本地联调用 `includeBuild` + 重编 tip native。
5. **相对 0.1.0 硬破**；Kotlin / native 须同波。Holm 等消费方**另单**抬依赖。

## 各端依赖清单

| 端 | Maven | Native | 接完标准 |
|---|---|---|---|
| **Android** | `kmp-wgpu` **0.6.1**（+ Present 时 `kmp-wgpu-surface`；tip 用本地） | `jniLibs/**/libkmp_wgpu_native.so`（arm64；渠道 ABI 2 / tip ABI 3） | 细 API / 糖 / Present；`backendId()` / `SurfaceDevice.backendId` 可读；Present **先 Vulkan 再 GL** |
| **iOS** | 同上（KN / KMP framework） | Pod `KmpWgpuNative` **`:git` + `:tag => '0.6.1'`** | `IosSurfaces` + Metal；开 **xcworkspace** |
| **鸿蒙** | 同上（ohosArm64） | ohpm `@jlj/kmp-wgpu-native@0.6.1` | XComponent → `OHNativeWindow` → `OhosSurfaces` / `ModelPass` |
| **H5** | 同上（JS） | npm `@sofarnobug/kmp-wgpu-native@0.6.1` | `JsSurfaces` / `ModelPass`；细 API / 糖 **仅 Async**；Model **仅 WebGPU** |

```kotlin
repositories { mavenCentral() }

dependencies {
    implementation("io.github.sofarnobug:kmp-wgpu:0.6.1")
    implementation("io.github.sofarnobug:kmp-wgpu-surface:0.6.1") // Present 时
}
```

### iOS

CocoaPods Trunk 对**新版本只读**；正确接法（与 kmp-draco 同形）：

```ruby
pod 'KmpWgpuNative', :git => 'https://github.com/SoFarNoBug/kmp-wgpu.git', :tag => '0.6.1'
```

必须用 `*.xcworkspace`。这条 Pod 会带上仓内 `kmp-wgpu-native/dist/ios/KmpWgpuNative.xcframework`。

### 鸿蒙

```bash
ohpm install @jlj/kmp-wgpu-native@0.6.1
```

渲染目标经 **XComponent** 取 `OHNativeWindow`。当前稳妥路径 **GLES + EGL**（Mate 60 Pro 实测 GLES3）。

### H5

```bash
npm i @sofarnobug/kmp-wgpu-native@0.6.1
```

将包内（或仓内 SoT `kmp-wgpu-native/npm/`）的 `kmp_wgpu_native.js` + `kmp_wgpu_native_bg.wasm` 放到可加载路径，并挂好 `window.__kmpWgpu` 胶水（含 `createDevice(mask)` / `createSession(canvas, mask)`）。**不要**再从已删除的 `kmp-wgpu/src/jsMain/resources/` 取副本。

### 包体积（native 大头）

体积主要来自 **`kmp-wgpu-native`**。本仓 0.6.1 约测（约 2026-12；未压缩）：

| 端 / 产物 | 约 |
|---|---|
| Android / 鸿蒙 arm64 `.so` | **~4.1～4.2 MB** |
| H5 `kmp_wgpu_native_bg.wasm` | **~2.4～2.5 MB** |
| iOS xcframework | 设备+sim，约百 MB 级目录 |

只加 Maven、不打 native → 包体几乎不增，但运行时不可用。

## 概念：分表路径（ADR 0001）

```text
细 API Device（无窗口）—— kmp-wgpu
  createDevice[Async]
  → Buffer / Compute / Render / Texture / Sampler / copy* / mapRead
  →（0.6）availableFeatures / limits

ComputeReadback 糖 —— kmp-wgpu
  createComputeReadback[Async] → computeReadback[Async] → destroy()

Present · FullscreenPass / 细 Present（0.5）—— kmp-wgpu-surface
  *Surfaces → GpuSurface（SurfaceDevice）
  → 糖 tick  或  getCurrentTexture → encode → present
  → 切换前 resetDriveMode()

Present · ModelPass —— 与 Fullscreen **分表**
  ModelPass.create → setMeshes / setBaseColorRgba / tick
```

**约定：** 一次 `tick` / `computeReadback` = 一轮完整 GPU 工作。`Device` · `ComputeReadback` · `SurfaceDevice` **三词勿混**。细 API `Device` **单线程亲和**（创建线程唯一可调）。

| 模块 | 包 |
|---|---|
| `kmp-wgpu` | `com.jlj.kmp.wgpu` |
| `kmp-wgpu-surface` | `com.jlj.kmp.wgpu.surface` |

---

## API · 运行时探测：`WgpuRuntime`

```kotlin
expect object WgpuRuntime {
    fun createInstance(): Instance
    fun isLibraryLoaded(): Boolean
    fun isAvailable(): Boolean
    fun blockedMessage(): String
}
```

| 方法 | 含义 |
|---|---|
| `isLibraryLoaded()` | native / wasm 胶水是否已加载 |
| `isAvailable()` | 库已加载且底层认为可用 |
| `blockedMessage()` | 不可用时的人话原因 |
| `createInstance()` | 拿到 `Instance`（Present 工厂内部也会调） |

失败应**可见**，不要静默换成别的图形栈。

---

## API · 细 API `Device` / `Buffer`（P0）

> **Breaking（P3）：** `writeBuffer` / `writeTexture` 挂在 **`Queue`**（近 WebGPU）。

```kotlin
createDevice(requiredFeatures): Device?   // 可 emptySet()；H5 → createDeviceAsync
createDeviceAsync(requiredFeatures) { result -> … }

device.createBuffer(sizeBytes, usage)
device.queue.writeBuffer(buffer, offset, bytes)
buffer.destroy()
device.destroy()
```

| 规则 | 说明 |
|---|---|
| 命名 | `Device` **仅**细 API；Present 用 `SurfaceDevice` |
| requiredFeatures | 必传；缺支持 → create 失败（文案含 `required feature not supported`）；成功 → `features.containsAll(required)` |
| 线程 | 创建线程亲和；跨线程 → `IllegalStateException` |
| 冒烟 | `DeviceBufferSample` · `DeviceFeaturesSample` |
| H5 | 宿主挂 `__kmpWgpu.createDevice(mask)` → `OffscreenDeviceSession.create(mask)` |

---

## API · 细 API Compute（P1）

业务不用 `computeReadback*`，按 WebGPU 心智自拼（ADR 0002）：

```kotlin
val module = device.createShaderModule(COMPUTE_SAMPLE_DOUBLE_WGSL)
val bgl = device.createBindGroupLayout(
    listOf(
        BindGroupLayoutEntry(0, ShaderStage.COMPUTE, BindGroupLayoutResource.Buffer(BufferBindingType.STORAGE_READ_ONLY)),
        BindGroupLayoutEntry(1, ShaderStage.COMPUTE, BindGroupLayoutResource.Buffer(BufferBindingType.STORAGE_READ_WRITE)),
    ),
)
val pl = device.createPipelineLayout(listOf(bgl))
val pipeline = device.createComputePipeline(pl, module, "main")
val bg = device.createBindGroup(bgl, listOf(BindGroupEntry.buffer(0, inBuf), BindGroupEntry.buffer(1, outBuf)))
val encoder = device.createCommandEncoder()
val pass = encoder.beginComputePass()
pass.setPipeline(pipeline)
pass.setBindGroup(0, bg)
pass.dispatchWorkgroups(workgroups)
pass.end()
encoder.copyBufferToBuffer(outBuf, staging, bytes)
device.queue.submit(encoder.finish())
val bytesOut = staging.mapRead()          // H5：mapReadAsync
```

| 规则 | 说明 |
|---|---|
| Layout | 显式嵌套 BGL + **必填 `visibility`** |
| 读回 | MAP_READ staging + `copyBufferToBuffer` + `mapRead` / `mapReadAsync` |
| Encoder | Kotlin 记清单，`queue.submit` 一次进 native |
| 冒烟 | `ComputePipelineSample` |
| 糖 | `ComputeReadback` 对外不变，内部走同一细 API |
| 同步 | `runSync` / `mapRead` **仅短样本**；大负载与 H5 用 Async |

---

## API · 细 API Render 离屏（P2）

自拼 `Texture` / `RenderPipeline` / `beginRenderPass` → `draw`/`drawIndexed` → `copyTextureToBuffer` → `mapRead`（ADR 0003；**不接 Present**）：

```kotlin
val tex = device.createTexture(
    TextureDescriptor(w, h, TextureFormat.RGBA8_UNORM, TextureUsage.RENDER_ATTACHMENT or TextureUsage.COPY_SRC),
)
val view = tex.createView()
val pipeline = device.createRenderPipeline(
    layout = device.createPipelineLayout(),
    vertexModule = vs,
    fragmentModule = fs,
    colorFormat = TextureFormat.RGBA8_UNORM,
    vertexBuffers = listOf(/* VertexBufferLayout；仅 Vertex step */),
)
val bpr = textureCopyBytesPerRow(w) // ≥ w*4 且 256 对齐
val staging = device.createBuffer(bpr.toLong() * h, BufferUsage.MAP_READ or BufferUsage.COPY_DST)
val enc = device.createCommandEncoder()
val pass = enc.beginRenderPass(view, LoadOp.CLEAR)
pass.setPipeline(pipeline)
pass.setVertexBuffer(0, vb)
pass.setIndexBuffer(ib, IndexFormat.UINT16)
pass.drawIndexed(3)
pass.end()
enc.copyTextureToBuffer(TexelCopyTextureInfo(tex), TexelCopyBufferInfo(staging, bytesPerRow = bpr), Extent3D(w, h))
device.queue.submit(enc.finish())
staging.mapRead() // H5：mapReadAsync
```

| 规则 | 说明 |
|---|---|
| Color | `RGBA8Unorm` / `RGBA8UnormSrgb`；`loadOp` Clear/Load |
| Depth（**0.7**） | `TextureFormat.DEPTH24_PLUS`；`beginRenderPass(..., depthStencilView=)`；`createRenderPipeline(..., depthStencil=)`；无 stencil 本波 |
| Vertex | `VertexStepMode.VERTEX` / **`INSTANCE`（0.7）** |
| copy | `TexelCopy*`；`bytesPerRow` 须 **256 倍数** |
| 冒烟 | `RenderPipelineSample` · `DepthRenderSample` · `InstanceDrawSample` |

---

## API · 0.7 Engine substrate（ADR 0009）

- 已含于 tip；历史切片 ops 曾为 **v5** / Native **ABI 3**。
- Depth：`TextureFormat.DEPTH24_PLUS`；`DepthStencilState`；`beginRenderPass(..., depthStencilView=)`。
- Instance：`VertexStepMode.INSTANCE`；`draw` / `drawIndexed` 的 `instanceCount`。
- 冒烟：`DepthRenderSample` · `InstanceDrawSample` · `DepthInstancePresentSample`。
- 新引擎主路径 → 另仓 **`kmp-scene-3d`**；`ModelPass`/`FullscreenPass` 糖保留兼容。

---

## API · 0.8 Engine-HDR（ADR 0010 · 当前 tip）

- Ops **version=6 唯一**（拒收 v5）；Native **ABI 3** 加法（`create_texture_ex` / `create_texture_view_ex` / Query；旧 `create_texture` 保留）。
- 格式：`RGBA16_FLOAT` / `DEPTH32_FLOAT` / `RG11B10_UFLOAT`；管线闸门允许 HDR 色 + DEPTH32 depthStencil。
- 纹理维：`TextureDescriptor.depthOrArrayLayers` + `viewDimension`（`D2` / `CUBE` / `D2_ARRAY`）；`createTextureEx` / `createTextureViewEx`。
- Encoder：`copyTextureToTexture`；`generateMipmap`（半尺寸 1:1 blit，**非滤波**）；`writeTimestamp`（需 `TIMESTAMP_QUERY`）。
- Query：`Device` / `SurfaceDevice` 的 `createQuerySet` / `resolveQuerySet`；`timestampPeriod`。
- Present：`SurfaceDevice.backendId`（平台 `surfaceBackendId`）。Android：**先 Vulkan，失败再 GL**（分后端单独尝试）。
- IDL 账本 → [idl-coverage.md](idl-coverage.md)；门禁 → [device-check-list-0.8.md](device-check-list-0.8.md)。

---

## API · 0.9 WebGPU 1.0 IDL（分支 `feat/wgpu-0.9-webgpu-idl`）

- 新包：`com.jlj.kmp.wgpu.idl`（生成类型 `IdlGenerated.kt` + 手写 `IdlObjects.kt`）。公开面按 [docs/idl/webgpu.idl](idl/webgpu.idl)（W3C CRD 2026-11-16）全量提供，覆盖率见 [idl-coverage.md](idl-coverage.md)。
- Feature：`FeatureSet` 同时支持枚举 `Feature` 与标准字符串查询；`GPUSupportedLimits` 36 字段；`GPUAdapterInfo` 含 subgroup 范围。
- 异步：每个 Promise 方法提供 `suspend` + `*Async(onDone)` 双轨，native 侧另有 `*Sync` 便捷面；回调默认投递各端主线程（`GPUCallbackScheduler`），`GPUAdapter.requestDevice(descriptor, scheduler)` 可覆盖。
- 画布：`GPUCanvasContext.configure / unconfigure / getConfiguration / getCurrentTexture` + 显式 `present()`；平台入口 `GPU.createCanvasContext(...)`（Android `Surface` / iOS `CAMetalLayer*` / Ohos `OHNativeWindow*`），`kmp-wgpu-surface` 的 `AndroidSurfaces/IosSurfaces/OhosSurfaces.createCanvasContext` 已转发。H5 当前诚实报错。
- 诚实失败：`importExternalTexture`（宿主外部映像源）、`copyExternalImageToTexture`、RenderBundle 内 debug/immediates（wgpu 30 限制）按标准语义报错。
- 样例：`Com.jlj.kmp.wgpu.idl.IdlComputeSample`、`IdlFeatureSamples`（caps、render clear、triangle pipeline、render bundle、error scope、external texture 失败路径、canvas 清屏 present）。

```kotlin
import com.jlj.kmp.wgpu.idl.*

val adapter = GPU.requestAdapterSync()
val device = adapter.requestDeviceSync()
val scene = IdlFeatureSamples.renderClearReadback() // Result<IntArray>
```

- 门禁 → [device-check-list-0.9.md](device-check-list-0.9.md)。

---

## API · 细 API 纹理采样（P3）与 B→T（0.4）

离屏采样（ADR 0004）。**tip Encoder ops 当前 version=6 唯一**（0.8；含 `copyBufferToTexture` / `copyTextureToTexture`）。`generateMipmap` 见上节（半尺寸 blit）。

```kotlin
// 主路径（0.4）：writeBuffer → copyBufferToTexture
val staging = device.createBuffer(pixels.size.toLong(), BufferUsage.COPY_SRC or BufferUsage.COPY_DST)
device.queue.writeBuffer(staging, 0, pixels)
val src = device.createTexture(
    TextureDescriptor(w, h, TextureFormat.RGBA8_UNORM, TextureUsage.TEXTURE_BINDING or TextureUsage.COPY_DST),
)
val enc = device.createCommandEncoder()
enc.copyBufferToTexture(
    TexelCopyBufferInfo(staging, bytesPerRow = textureCopyBytesPerRow(w)),
    TexelCopyTextureInfo(src),
    Extent3D(w, h),
)
// → Sampler + BindGroup → beginRenderPass 采样 → copyTextureToBuffer → mapRead

// 次路径：queue.writeTexture(...)
```

| 规则 | 说明 |
|---|---|
| API | **`CommandEncoder.copyBufferToTexture`**；**无** `Queue.copyBufferToTexture` |
| ops | 切片曾定 **v4**；**tip 为 v6**（拒收更早） |
| Bind | 分槽 TextureView + Sampler；BGL 嵌套 + visibility 必填 |
| 冒烟 | `TextureSampleSample`（主路径 B→T + `runWriteTexturePath` + 故意失败） |
| 非目标（P3 切片当时） | Present 上采样、storage texture、compute 采样；T→T / mip 见 **0.8** |

---

## API · ComputeReadback（糖）

| API | 说明 |
|---|---|
| `createComputeReadback` / `Async` | 无窗口粗块句柄（与 Present / 细 API **分表**） |
| `computeReadback` / `Async` | 一次：WGSL + `FloatArray` → `FloatArray` |
| `destroy()` | **幂等** |
| `COMPUTE_SAMPLE_DOUBLE_WGSL` | 默认可复现 `out[i]=in[i]*2`（与 Rust 双份，改一处须同步） |
| `ComputeReadbackSample` | 一键冒烟 |

| 端 | 同步 | 异步 |
|---|---|---|
| Android | 仅短样本 | 推荐大负载 |
| H5 | **无** | 必须 |
| iOS / 鸿蒙 | 有 | 可用 |

成败只信返回值 / `onDone`，勿用 sticky lastError 否决成功。**`onDone` 可能不在 UI 线程。**

---

## API · 细 Present（P4 / 0.5 · ADR 0006）

公开面主落 `kmp-wgpu-surface`。冒烟：`FinePresentSample.run(gpuSurface)`。

```kotlin
val frame = gpuSurface.getCurrentTexture()
val view = frame.createView()
val enc = surfaceDevice.createCommandEncoder()
val pass = enc.beginRenderPass(view, ...)
// draw ...
pass.end()
surfaceDevice.queue.submit(enc.finish())
gpuSurface.present(frame)
// 切回 Fullscreen 糖前：
gpuSurface.resetDriveMode()
```

| 规则 | 说明 |
|---|---|
| 挂载 | `SurfaceDevice` / `GpuSurface`；与离屏 `Device` **分表** |
| 帧循环 | 宿主外泵 |
| 互斥 | 与同 Session `FullscreenPass.tick` **不可同帧双开**；切换先 `resetDriveMode()`。`ModelPass` **分表** Session，不共享 `drive_mode` |
| configure | **仍仅宽高** |
| 非目标 | 完整 configure 字典、depth/MSAA swap、改糖签名、并表 |

---

## API · 能力查询与开启（P5 / 0.6–0.6.1 · ADR 0007/0008）

```kotlin
val device = createDevice(emptySet()) ?: return
val lim = device.limits
println(lim.maxTextureDimension2D)
println(device.hasFeature(Feature.TextureCompressionAstc)) // 机器是否支持（未必已启用）
println(device.features) // emptySet() 创建 ≈ 空
// 开启：createDevice(setOf(Feature.TextureCompressionAstc))
// 超限：createBuffer / createTexture → 消息含 "limits exceeded"
```

| 规则 | 说明 |
|---|---|
| `availableFeatures` | 创建时 adapter 快照（精选 `Feature`） |
| `features` | 已启用；`emptySet()` 创建空/近空；有 required 则 `containsAll` |
| `requiredFeatures` | 创建必传；缺支持 → create 失败 |
| `limits` | Device **夹紧后**精选字段 |
| 挂载 | `Device` 与 `SurfaceDevice` 同一套；分表不混句柄 |
| Sample | `DeviceCapsSample` · `DeviceFeaturesSample` |
| 非目标 | `optionalFeatures`、真 Adapter、全量 limits、错误码枚举 |

---

## API · Present 工厂与表面

| 端 | 对象 | 创建 | 错误 |
|---|---|---|---|
| Android | `AndroidSurfaces` | `create(…, requiredFeatures)` / `createFullscreenPass`（糖，内部 empty） / `createModelPass` | `lastCreateError()` |
| iOS | `IosSurfaces` | `create(metalLayer, w, h, requiredFeatures)`；`ModelPass.create(...)` | `lastCreateError()` |
| 鸿蒙 | `OhosSurfaces` | `create(nativeWindow, w, h, requiredFeatures)`；`ModelPass.create(...)` | `lastCreateError()` |
| H5 | `JsSurfaces` | `create(canvas, …, requiredFeatures, …)`（异步）；`ModelPass.create(...)`（仅 WebGPU） | `onError(message)` |

宽高内部 `coerceAtLeast(1)`。`SurfaceConfiguration` **仅宽高**。

### `GpuSurface`

| 成员 | 含义 |
|---|---|
| `surfaceDevice` | 绑定的 `SurfaceDevice` |
| `configuration` / `configure` | 当前宽高 / 更新并 resize |
| `getCurrentTexture` / `present` / `preferredFormat` / `resetDriveMode` | 细 Present（0.5） |

销毁走 `FullscreenPass.destroy()` / `surfaceDevice.destroy()`。

---

## API · `FullscreenPass`

```kotlin
class FullscreenPass(val gpuSurface: GpuSurface) {
    val surfaceDevice: SurfaceDevice
    fun resize(width: Int, height: Int)
    fun setFragmentShader(wgslFs: String): Boolean
    fun setPlaying(playing: Boolean)
    fun tick(dtSecs: Float): Boolean
    fun backendId(): String
    fun lastErrorCode(): String
    fun lastErrorMessage(): String
    fun drainErrors(): List<Pair<String, String>>
    fun destroy()
}
```

- 尚未 `setFragmentShader` 时，`tick` **只清屏**。
- 帧泵由**宿主**驱动（Choreographer / CADisplayLink / OnFrame / rAF）。
- 改 Rust 后须重跑 `kmp-wgpu-native/build-*.sh`。

---

## API · `ModelPass`（网格 Present）

与 `FullscreenPass` **分表**。上层负责 glTF→网格/贴图像素；本 API **只吃已展开数据**。

| 方法（概念） | 含义 |
|---|---|
| `create(...)` | 绑窗口 / canvas；H5 仅 WebGPU |
| `setMeshes(verts, indices)` | 交错 `pos3+nrm3+uv2`（stride 8 float）+ `u32` 索引 |
| `setBaseColorRgba` / `clearBaseColor` | baseColor（`Rgba8Unorm`） |
| `setFrame` / `setMaterial` / `setEye` / `setLights` | MVP、MR、眼位、最多 8 灯 |
| `tick` / `resize` / `backendId` / `lastError*` / `destroy` | 与 Fullscreen 同构 |

色域：surface **优先非 sRGB**；baseColor `Rgba8Unorm`（对齐 GLES 观感）。

---

## API · 类型水位（0.6.1）

| 类型 | 状态 |
|---|---|
| `Device` / `Queue` / `Buffer` | **有**（P0） |
| `ShaderModule` / BGL / `ComputePipeline` / `BindGroup` / `CommandEncoder` | **有**（P1） |
| `Texture` / `TextureView` / `RenderPipeline` | **有**（P2 离屏） |
| `Sampler` / `TexelCopy*` / `copyBufferToTexture` | **有**（P3 / 0.4） |
| `GpuSurface` 细 Present | **有**（0.5） |
| `Feature` / `SupportedLimits` | **有**（0.6 查询） |
| `Instance` / `Adapter` | 壳；Present 经工厂创建 |
| `WgpuHandle` | expect：Android `Long`；H5 为 session 等 |

---

## 后端怎么查

```kotlin
pass.backendId()
surfaceDevice.backendId   // tip 0.8 Present
WgpuRuntime.isAvailable()
WgpuRuntime.blockedMessage()
```

不要假设 Android=Vulkan、鸿蒙=Vulkan。Android Present tip：**先试 Vulkan，失败再 GL**。

---

## 接入避坑

| 坑 | 现象 | 怎么避 |
|---|---|---|
| 只加 Maven、忘 native | create 失败 / UnsatisfiedLinkError | 补 `.so` / Pod / ohpm / wasm |
| 0.6.1 Kotlin 配 0.1 native / 旧 Pod | 缺符号 / ABI 错乱 | 四端同波 0.6.1；iOS 用 `:git`+`:tag` |
| tip 0.8 Kotlin 配渠道 0.6.1 native | 缺 `create_texture_ex` / ops v6 拒收 | tip 须同波重编 native / `includeBuild` |
| H5 用同步 API | 不可用 | 一律 `*Async` |
| Android 主线程大 compute | 卡顿 / ANR | 短样本同步；大负载 Async |
| 回调里直接改 UI | 线程错误 | `onDone` 可能不在调用线程 |
| 跨线程调细 API `Device` | `IllegalStateException` | 创建线程唯一可调 |
| 对 ComputeReadback 调 `tick` | 未定义 | 分表 |
| Fullscreen 上调 `setMeshes` | 未定义 | ModelPass 另表 |
| ModelPass 塞 glb/PNG 字节 | 无此 API | 上层解码后再喂 |
| Model 比 GLES 偏暗 | 色域错 | 非 sRGB surface + `Rgba8Unorm`；重编 native |
| H5 Model 无 WebGPU | create 失败 | 诚实失败；勿用 WebGL 冒充 |
| Encoder 仍发包旧 version | 拒收 | tip ops **v6**（渠道 0.6.1 为 v4） |
| iOS 开裸 `xcodeproj` | 链不上 | 开 **xcworkspace** |
| 改了 Rust 只编 Kotlin | 旧 `.so` 行为 | 重跑 `build-*.sh` |
| 只要 Kuikly 页内岛 | 接错层 | 用 [Holm](https://github.com/SoFarNoBug/KuiklyHolm)（其 wgpu 轨再依赖本库） |

## 仓库指路

| 路径 | 角色 |
|---|---|
| [`sample/`](../sample/) | 冒烟说明 |
| [`kmp-wgpu/`](../kmp-wgpu/) | 细 API + ComputeReadback |
| [`kmp-wgpu-surface/`](../kmp-wgpu-surface/) | Present |
| [`kmp-wgpu-native/`](../kmp-wgpu-native/) | Rust · 各端产物 |
| [roadmap](roadmap-wgpu-primitives.md) | 切片 SoT |
| [device-check-list-0.8](device-check-list-0.8.md) | tip 0.8 门禁 |
| [idl-coverage](idl-coverage.md) | IDL 账本 |
| [adr/](adr/) | ADR 索引 |
| 根 [README](../README.md) | 路人 |
| [CONTRIBUTING](../CONTRIBUTING.md) | 维护 / 发版 |
