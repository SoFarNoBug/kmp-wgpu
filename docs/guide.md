# kmp-wgpu · 接入指南

给**已决定接入**的工程同学。产品定位与最小示例见根 [README.md](../README.md)。构建 / 发版 → [开发者文档](../CONTRIBUTING.md)。

## 前置

1. **Kotlin Multiplatform**（或单端 Kotlin）宿主。
2. 按端打入 **native**（`.so` / xcframework / wasm）。只加 Maven、不带 native → create 失败或 `UnsatisfiedLinkError`。
3. 粗块：ComputeReadback、**FullscreenPass**、**ModelPass**；细 API：**P0** Buffer、**P1** Compute、**P2** 离屏 Render、**P3**/0.4 纹理与 B→T、**0.5** P4 最小细 Present（ADR 0006）、**0.6** P5 caps 查询（ADR 0007）。

## 各端依赖清单

| 端 | Maven | Native | 接完标准 |
|---|---|---|---|
| **Android** | `kmp-wgpu`（+ Present 时 `kmp-wgpu-surface`） | `jniLibs/**/libkmp_wgpu_native.so`（当前臂：arm64） | `createDevice` / ComputeReadback；`FullscreenPass` / `ModelPass`；`backendId()` 可读 |
| **iOS** | 同上（进 KN / KMP framework） | CocoaPods `KmpWgpuNative` **0.1.0**（trunk 已收；CDN 可能滞后） | `IosSurfaces` + Metal；`ModelPass`；开 **xcworkspace** |
| **鸿蒙** | 同上（ohosArm64） | ohpm `@jlj/kmp-wgpu-native@0.1.1`（**已发**） | XComponent → `OHNativeWindow` → `OhosSurfaces` / `ModelPass`；外泵 OnFrame |
| **H5** | 同上（JS） | npm `@sofarnobug/kmp-wgpu-native@0.1.0`（**已发**；Model 须较新 wasm） | `JsSurfaces` / `ModelPass`；Device/ComputeReadback **仅 Async**；Model **仅 WebGPU** |

```kotlin
repositories { mavenCentral() }

dependencies {
    implementation("io.github.sofarnobug:kmp-wgpu:0.1.0")
    // Present 时再加：
    implementation("io.github.sofarnobug:kmp-wgpu-surface:0.1.0")
}
```

### iOS

```ruby
pod 'KmpWgpuNative', '0.1.0'
```

必须用 `*.xcworkspace`。Kotlin framework 需能链到 vendored xcframework。

### 鸿蒙

```bash
ohpm install @jlj/kmp-wgpu-native@0.1.1
```

渲染目标经 **XComponent** 取 `OHNativeWindow`。当前稳妥路径是 **GLES + EGL**（Mate 60 Pro 实测 GLES3）；Vulkan 需专门适配，见根 README 后端表与本仓 `ohos_c_api.rs` 注释。

### H5

```bash
npm i @sofarnobug/kmp-wgpu-native@0.1.0
```

将 `kmp_wgpu_native.js` + `kmp_wgpu_native_bg.wasm` 放到可加载路径，并挂好 `window.__kmpWgpu` 胶水（对照 Demo / H5 壳）。

### 包体积（native 大头）

体积主要来自 **`kmp-wgpu-native`**，不是 Kotlin 薄脸。本仓现有产物实测（2026-11-18；未压缩单文件）：

| 端 / 产物 | 约 |
|---|---|
| Android / 鸿蒙 arm64 `libkmp_wgpu_native.so` | **~4.0～4.05 MB** |
| H5 `kmp_wgpu_native_bg.wasm` | **~2.4～2.5 MB**（含 ModelPass 后略增） |
| iOS xcframework | 以实秤为准，同属数 MB 级 |

只加 Maven、不打 native → 包体几乎不增，但运行时不可用。多 ABI 近似按份数叠加。

## 概念：四条路径（分表 · ADR 0001）

```text
细 API Device（无窗口主路径）—— 包 kmp-wgpu
  createDevice[Async]
  → createBuffer / queue.writeBuffer / destroy
  →（P1+）自拼 Compute / Render /（P3）Sampler + writeTexture …

ComputeReadback 糖（无窗口粗块）—— 包 kmp-wgpu
  createComputeReadback[Async]
  → computeReadback[Async](WGSL, FloatArray)
  → Result<FloatArray> → destroy()

Present · FullscreenPass —— 再加 kmp-wgpu-surface
  *Surfaces.create(...) → GpuSurface（持有 SurfaceDevice）
    → FullscreenPass
    → setFragmentShader(WGSL)
    → 每帧 tick(dt)   ← 宿主外泵

Present · ModelPass —— 与 Fullscreen **分表**
  ModelPass.create(窗口…)
    → setMeshes / setBaseColorRgba / setFrame …
    → 每帧 tick(dt)   ← 宿主外泵
```

**粗粒度约定：** 一次 `tick` / 一次 `computeReadback` = 一次完整 GPU 回合。细 API `Device` 可自拼更细步骤（P0 先 Buffer）。

**分表：** 细 API `Device` · `ComputeReadback` · `SurfaceDevice`（Present）**三词勿混**。勿对 ComputeReadback 调 `tick`；勿对 Fullscreen 调 `setMeshes`；勿对 `SurfaceDevice` 调 `createBuffer`。

**线程：** 细 API `Device` **单线程亲和**（创建线程唯一可调；违例抛错）。

包名：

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
| `isAvailable()` | 库已加载且底层认为可用（否则勿硬 create） |
| `blockedMessage()` | 不可用时的人话原因（缺 `.so`、`has_wgpu=0` 等） |
| `createInstance()` | 拿到 `Instance`（v1 多与库就绪绑定；Present 工厂内部也会调） |

失败应**可见**，不要静默换成别的图形栈。

---

## API · 细 API `Device` / `Buffer`（P0）

> **Breaking（P3 / ADR 0004）：** `writeBuffer` / `writeTexture` 挂在 **`Queue`**（近 WebGPU），不再是 `Device.writeBuffer`。

```kotlin
createDevice(): Device?                    // H5 无同步 → createDeviceAsync
createDeviceAsync { result -> … }

device.createBuffer(sizeBytes, usage)     // BufferUsage 位或
device.queue.writeBuffer(buffer, offset, bytes)
buffer.destroy()
device.destroy()
```

| 规则 | 说明 |
|---|---|
| 命名 | `Device` **仅**细 API；Present 用 `SurfaceDevice` |
| 线程 | 创建线程亲和；跨线程 → `IllegalStateException` |
| 冒烟 | `DeviceBufferSample.runSync()` / `runAsync` |
| H5 | 宿主须挂 `__kmpWgpu.createDevice` → `OffscreenDeviceSession.create()` |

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
| Layout | 须显式嵌套 BGL + **必填 `visibility`**（P3 / ADR 0004） |
| 读回 | 自备 MAP_READ staging + `copyBufferToBuffer` + `mapRead` / `mapReadAsync` |
| Encoder | Kotlin 侧记清单，`queue.submit` 一次进 native |
| 冒烟 | `ComputePipelineSample.runSync()` / `runAsync` |
| 糖 | `ComputeReadback` 对外不变，内部走同一细 API |
| 同步 | `runSync` / `mapRead` 仅**短样本**；大负载与 H5 用 Async |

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
    vertexBuffers = listOf(/* VertexBufferLayout；P2 仅 Vertex step */),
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
| Color | `RGBA8Unorm` / `RGBA8UnormSrgb`；`loadOp` Clear/Load；无 depth |
| Vertex | P2 **仅 Vertex** step（Instance 未接） |
| copy | `TexelCopy*`；`bytesPerRow` 须 **256 倍数**；默认 `textureCopyBytesPerRow` |
| 冒烟 | `RenderPipelineSample.runSync()` / `runAsync`；失败路径 `runFailurePath()` |
| 同步 | 同 Compute：短样本才 `runSync` |

---

## API · 细 API 纹理采样（P3）

离屏采样贴图（ADR 0004；**不接 Present**；无 generateMipmap）。**0.3** 主上传为 `queue.writeTexture`；**0.4 收齐**见下节（ADR 0005）。

```kotlin
val src = device.createTexture(
    TextureDescriptor(w, h, TextureFormat.RGBA8_UNORM, TextureUsage.TEXTURE_BINDING or TextureUsage.COPY_DST, mipLevelCount = 1),
)
device.queue.writeTexture(TexelCopyTextureInfo(src), pixels, TexelCopyBufferLayout(bytesPerRow = textureCopyBytesPerRow(w)), Extent3D(w, h))
val sampler = device.createSampler(SamplerDescriptor(/* filter / address / lod / compare */))
val bgl = device.createBindGroupLayout(
    listOf(
        BindGroupLayoutEntry(0, ShaderStage.FRAGMENT, BindGroupLayoutResource.Texture()),
        BindGroupLayoutEntry(1, ShaderStage.FRAGMENT, BindGroupLayoutResource.Sampler()),
    ),
)
val bg = device.createBindGroup(bgl, listOf(BindGroupEntry.texture(0, src.createView()), BindGroupEntry.sampler(1, sampler)))
// beginRenderPass → setBindGroup → draw → copyTextureToBuffer → mapRead
```

| 规则 | 说明 |
|---|---|
| 上传（0.3） | `queue.writeTexture`（矩形 + TexelCopy*） |
| Sampler | 近完整 `SamplerDescriptor`；mip 链可建可写，无库内 generateMipmap |
| Bind | 分槽 TextureView + Sampler；BGL 嵌套 + visibility 必填 |
| ops（0.3） | **version=3**（扩展 copyTextureToBuffer 载荷） |
| 冒烟（0.3） | `TextureSampleSample.runSync()` / `runAsync`；`runFailureMissingBinding` / `runFailureBadFormat` |
| 线程 | `runSync` / 同步 `mapRead` **仅短样本**；H5 与宿主默认 `runAsync`（勿把冷启动 adapter / 大 RT 塞 UI 线程） |

---

## API · 细 API buffer→texture（P3 收齐 / 0.4）

离屏 buffer→texture 上传（ADR 0005；**不接 Present**；**P4 → 0.5**）：

```kotlin
val staging = device.createBuffer(pixels.size.toLong(), BufferUsage.COPY_SRC or BufferUsage.COPY_DST)
device.queue.writeBuffer(staging, 0, pixels)
val enc = device.createCommandEncoder()
enc.copyBufferToTexture(
    TexelCopyBufferInfo(staging, bytesPerRow = textureCopyBytesPerRow(w)),
    TexelCopyTextureInfo(src),
    Extent3D(w, h),
)
// → beginRenderPass 采样 → copyTextureToBuffer → mapRead
```

| 规则 | 说明 |
|---|---|
| API | **`CommandEncoder.copyBufferToTexture`**（IDL）；**无** `Queue.copyBufferToTexture` |
| ops | **version=4 唯一**（相对 P3 的 v3 为破改） |
| Sample | `TextureSampleSample.runSync`/`runAsync` 主路径 B→T；`runWriteTexturePath` 回归；`runFailureBadBytesPerRow` / `runFailureMissingCopyDst` |
| 非目标 | Present、T→T、改 T→B、mip、storage、compute 采样、新格式、改包边界 |
| 线程 | 同 P3：`runSync`/`mapRead` 仅短样本；H5 用 `runAsync` |

---

## API · ComputeReadback（`kmp-wgpu`）

### `ComputeReadback`

| 成员 | 含义 |
|---|---|
| `handle` | 平台句柄（与 Present Session **分表**） |
| `isAlive` | 是否尚未 `destroy` |
| `destroy()` | **幂等**：二次及以后 no-op |

### 创建

| API | 同步/异步 | 说明 |
|---|---|---|
| `createComputeReadback(): ComputeReadback?` | 同步 | Android：短样本可用；**H5 无同步路径** → 请用 Async |
| `createComputeReadbackAsync(onDone: (Result<ComputeReadback>) -> Unit)` | 异步 | Android：后台线程后回调；H5：Promise。**`onDone` 可能不在 UI 线程** |

### 粗块回读

```kotlin
fun ComputeReadback.computeReadback(
    shaderWgsl: String,
    input: FloatArray,
    workgroupCountX: Int,
): Result<FloatArray>

fun ComputeReadback.computeReadbackAsync(
    shaderWgsl: String,
    input: FloatArray,
    workgroupCountX: Int,
    onDone: (Result<FloatArray>) -> Unit,
)
```

| 参数 | 含义 |
|---|---|
| `shaderWgsl` | WGSL **compute** 着色器全文 |
| `input` | 输入 `f32` 数组（进 storage buffer） |
| `workgroupCountX` | X 维 workgroup 数量（须覆盖 `input.size`；见样本助手） |
| 返回 / `onDone` | `Result<FloatArray>`：成功为输出数组；失败看 `exception`。**成败只信返回值**，勿用 sticky lastError 否决成功 |

| 端 | 同步 `computeReadback` | 异步 |
|---|---|---|
| Android | 有（**仅短样本**；大负载易卡主线程） | 线程池 `kmp-wgpu-compute` |
| H5 | **无** | 必须 `*Async` |
| iOS / 鸿蒙 | 随绑定提供 | 可用 |

### 示例与常量

| 符号 | 含义 |
|---|---|
| `COMPUTE_SAMPLE_DOUBLE_WGSL` | 默认可复现：`out[i] = in[i] * 2`（`@workgroup_size(64)`）。与 Rust `SAMPLE_DOUBLE_WGSL` **双份**，改一处须同步 |
| `ComputeReadbackSample.defaultInput()` | 默认输入数组 |
| `ComputeReadbackSample.workgroupsFor(inputSize)` | 按 64 对齐算 `workgroupCountX` |
| `ComputeReadbackSample.run(input, onDone)` | 一键：Async 创建 → 跑样本 → `destroy` → 回调（Demo 须自行回 UI 线程） |

```kotlin
import com.jlj.kmp.wgpu.COMPUTE_SAMPLE_DOUBLE_WGSL
import com.jlj.kmp.wgpu.ComputeReadbackSample
import com.jlj.kmp.wgpu.createComputeReadbackAsync
import com.jlj.kmp.wgpu.computeReadbackAsync

ComputeReadbackSample.run { result ->
    result.onSuccess { out -> /* 使用 out */ }
        .onFailure { err -> /* 处理失败 */ }
}

createComputeReadbackAsync { created ->
    val device = created.getOrElse { return@createComputeReadbackAsync }
    device.computeReadbackAsync(
        shaderWgsl = COMPUTE_SAMPLE_DOUBLE_WGSL,
        input = floatArrayOf(1f, 2f, 3f, 4f),
        workgroupCountX = 1,
    ) { result ->
        device.destroy()
        // onDone 可能不在 UI 线程
    }
}
```

---

## API · 细 Present（P4 最小 / 0.5 · 定案）

**ADR 0006**（已实现；公开面主落 `kmp-wgpu-surface`）。冒烟：`FinePresentSample.run(gpuSurface)`。

```kotlin
// 宿主外泵每帧：
val frame = gpuSurface.getCurrentTexture() // 近 IDL 帧纹理
val view = frame.createView()
val enc = surfaceDevice.createCommandEncoder() // Present 表；勿与离屏 Device 混句柄
val pass = enc.beginRenderPass(view, ...)
// draw ...
pass.end()
surfaceDevice.queue.submit(enc.finish()) // PresentQueue
gpuSurface.present(frame)
// 切回 Fullscreen 糖前：
gpuSurface.resetDriveMode()
```

| 规则 | 说明 |
|---|---|
| 挂载 | `SurfaceDevice` / `GpuSurface`；与离屏 `Device` **分表** |
| 帧循环 | 宿主外泵；getCurrentTexture → encode → submit → present |
| 互斥 | 与同 Session `FullscreenPass.tick` **不可同帧双开**；切换先 `resetDriveMode()`（→ Idle）。`ModelPass` 为**分表** Session，不共享 drive_mode |
| configure | **仍仅宽高**；format 库按 caps 选，业务可读当前 format |
| Sample | 库内细 Present 冒烟 + Fullscreen 回归；`sample/README` 说明 |
| 非目标 | 完整 configure 字典、depth/MSAA swap、改糖签名、并表、P5 |

---

## API · 能力查询（P5 / 0.6 · ADR 0007）

```kotlin
val device = createDevice() ?: return
val lim = device.limits
println(lim.maxTextureDimension2D)
println(device.hasFeature(Feature.TextureCompressionAstc)) // 机器是否支持（未必已启用）
println(device.features) // 本波已启用 ≈ 空
// 超限：
// createBuffer(size > lim.maxBufferSize) → 失败，消息含 "limits exceeded"
```

| 规则 | 说明 |
|---|---|
| `availableFeatures` | 创建时 adapter 快照（精选 `Feature`） |
| `features` | 已启用；0.6 占位，集合空/近空 |
| `limits` | Device **夹紧后**精选字段；与超限失败对齐 |
| 挂载 | `Device` 与 `SurfaceDevice` 同一套；分表不混句柄 |
| 超限 | `createBuffer` / `createTexture` 预检；文案含 `limits exceeded` |
| Sample | `DeviceCapsSample` |
| 非目标 | requestDevice / 开启 feature、真 Adapter、全量 limits、错误码枚举 |

---

## API · Present：工厂与表面（`kmp-wgpu-surface`）

### 各端工厂

| 端 | 对象 | 创建 | 错误 |
|---|---|---|---|
| Android | `AndroidSurfaces` | `create` / **`createFullscreenPass`** / **`createModelPass`**（或 `ModelPass.create`） | `lastCreateError(): String` |
| iOS | `IosSurfaces` | `create(metalLayer, w, h)`；**`ModelPass.create(metalLayer, w, h)`** | `lastCreateError()` |
| 鸿蒙 | `OhosSurfaces` | `create(nativeWindow, w, h)`；**`ModelPass.create(...)`** | `lastCreateError()` |
| H5 | `JsSurfaces` | **`create(canvas, …)`**（异步）；**`ModelPass.create(canvas, …, onSuccess, onError)`**（仅 WebGPU） | 失败走 `onError(message)` |

宽高内部会 `coerceAtLeast(1)`。create 返回 `null` / 走 `onError` 时先读 `lastCreateError()` 或错误回调，再查 `WgpuRuntime.blockedMessage()`。

iOS / 鸿蒙没有 `createFullscreenPass` 快捷方法时，用：

```kotlin
val gpu = IosSurfaces.create(metalLayer, w, h)
    ?: error(IosSurfaces.lastCreateError())
val pass = FullscreenPass(gpu)
```

### `SurfaceConfiguration`

```kotlin
data class SurfaceConfiguration(
    val width: Int,
    val height: Int,
)
```

v1 仅宽高（近 wgpu SurfaceConfiguration 子集）。

### `GpuSurface`

| 成员 | 含义 |
|---|---|
| `surfaceDevice` | 绑定的 `SurfaceDevice`（与表面同生同灭） |
| `configuration` | 当前宽高配置 |
| `configure(config)` | 更新宽高并 `resize` 到底层；宽高至少为 1 |

Present Session 在 create 时已绑窗口 / canvas；销毁走 `FullscreenPass.destroy()` / `surfaceDevice.destroy()`。

---

## API · `FullscreenPass`

业务 Present 的主入口（包 `com.jlj.kmp.wgpu.surface`）。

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

| 方法 | 含义 |
|---|---|
| `resize(w, h)` | 改绘制缓冲尺寸（委托 `gpuSurface.configure`） |
| `setFragmentShader(wgslFs)` | 热换 **WGSL 片元**。成功 `true`；失败 `false`，再读 `lastError*` / `drainErrors` |
| `setPlaying(playing)` | 暂停 / 恢复底层播放语义（宿主仍可停自己的外泵） |
| `tick(dtSecs)` | **一轮**完整 Present（encode + submit + present）。`dtSecs` 为帧间隔秒。成功 `true` |
| `backendId()` | 运行时真实后端字符串（如 Vulkan / GL / Metal / BrowserWebGpu 一类）；**以返回值为准**，勿写死端=某 API |
| `lastErrorCode()` / `lastErrorMessage()` | 最近一次错误码 / 文案 |
| `drainErrors()` | 取出并清空积压错误列表 `(code, message)` |
| `destroy()` | 销毁底层 Session（含 `SurfaceDevice`） |

约定：

- **尚未** `setFragmentShader` 时，`tick` **只清屏**（合法空状态）。
- 帧泵由**宿主**驱动：Choreographer / CADisplayLink / XComponent OnFrame / `requestAnimationFrame`。
- 改 Rust 后须重跑 `kmp-wgpu-native/build-*.sh`；Gradle **不**自动编 Rust。

```kotlin
import com.jlj.kmp.wgpu.surface.AndroidSurfaces

val pass = AndroidSurfaces.createFullscreenPass(surface, w, h)
    ?: error(AndroidSurfaces.lastCreateError())

if (!pass.setFragmentShader(wgslFs)) {
    // pass.lastErrorCode() / lastErrorMessage() / drainErrors()
}
pass.tick(dtSecs)
println(pass.backendId())
pass.destroy()
```

片元最小形态示例：

```wgsl
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4f {
    return vec4f(0.2, 0.55, 0.9, 1.0)
}
```

（顶点侧由库固定全屏 VS；具体入参名以当前 native 管线约定为准，对照 Demo / 样本。）

---

## API · `ModelPass`（网格 Present）

与 `FullscreenPass` **分表**的网格 Present（包 `com.jlj.kmp.wgpu.surface`）。上层（如 Holm）负责 glTF→网格/贴图像素；本 API **只吃已展开数据**。

| 方法（概念） | 含义 |
|---|---|
| `create(...)` | 绑窗口 / canvas；H5 仅 WebGPU，否则 `onError` |
| `setMeshes(verts, indices)` | 交错 `pos3+nrm3+uv2`（stride 8 float）+ `u32` 索引；空数组清网格 |
| `setBaseColorRgba(rgba, w, h)` / `clearBaseColor()` | 上传 / 清除 baseColor（`Rgba8Unorm`；对齐 GLES `GL_RGBA`） |
| `setFrame` / `setMaterial` / `setEye` / `setLights` | MVP、色、金属/粗糙、眼位、最多 8 灯 |
| `setPlaying` / `tick` / `resize` / `backendId` / `lastError*` / `drainErrors` / `destroy` | 与 Fullscreen 同构的泵帧与错误面 |

色域约定（与 Fullscreen 一致、对齐 GLES 观感）：

- Surface format：**优先非 sRGB**
- baseColor / 白占位纹理：`Rgba8Unorm`（**不要**再优先 sRGB + `UnormSrgb` 冒充对齐 GLES）
- 真线性 glTF 色管另单

```kotlin
val pass = ModelPass.create(surface, width, height) ?: error("ModelPass create failed")
pass.setMeshes(verts, indices)          // verts: FloatArray len % 8 == 0
pass.setBaseColorRgba(rgba, texW, texH)
pass.setMaterial(metallic = 0.1f, roughness = 0.6f)
pass.setPlaying(true)
pass.tick(dtSecs)
```

H5：无 WebGPU → create 失败（诚实 `BLOCKED` 语义由上层映射）；须使用含 Model 绑定的较新 `kmp_wgpu_native` wasm。

---

## API · 类型壳（细 API 分期；P0 已交付 Device/Buffer）

包 `com.jlj.kmp.wgpu` 里还有近 wgpu 的概念壳。**0.2 P0** 起：细 API `Device`/`Buffer` 已可用；粗块热路径仍是 `ComputeReadback` / `FullscreenPass` / `ModelPass`：

| 类型 | 状态 |
|---|---|
| `Device` / `Queue` / `Buffer` | **P0 有**（无窗口；create / write / destroy；单线程亲和） |
| `ShaderModule` / `BindGroupLayout` / `ComputePipeline` / `BindGroup` / `CommandEncoder` | **P1 有**（compute；清单批提交） |
| `Instance` / `Adapter` | 壳；Present 经 surface 工厂创建 |
| `RenderPipeline` / `Texture` / `TextureView` | **P2+**：离屏 color RT + draw；P3 起可采样绑定 + Sampler（ADR 0003/0004） |
| `WgpuHandle` | expect：Android `Long`；H5 为 dynamic session 等 |

需要自拼 Compute / 逐条 draw 时：见 [roadmap](roadmap-wgpu-primitives.md)；勿在粗块 API 上硬拧。

---

## 后端怎么查

永远信任运行时：

```kotlin
pass.backendId()
WgpuRuntime.isAvailable()
WgpuRuntime.blockedMessage()
```

不要假设 Android=Vulkan、鸿蒙=Vulkan。说明见根 README「各端 · 实际渲染后端」。

---

## 接入避坑

| 坑 | 现象 | 怎么避 |
|---|---|---|
| 只加 Maven、忘 native | create 失败 / UnsatisfiedLinkError | 按上表补 `.so` / Pod / ohpm / wasm |
| H5 用同步 `createDevice` / ComputeReadback | 不可用 | 一律 `*Async` |
| Android 主线程大 compute | 卡顿 / ANR 风险 | 短样本同步；大负载 Async |
| 回调里直接改 UI | 线程错误 | `onDone` 可能不在调用线程 |
| 对 ComputeReadback 调 `tick` | 未定义 | 分表，各用各的 API |
| 跨线程调细 API `Device` | `IllegalStateException` | 创建线程唯一可调 |
| Fullscreen 上调 `setMeshes` | 未定义 | ModelPass 另表创建 |
| ModelPass 塞 glb/PNG 字节 | 无此 API | 上层解码后再 `setMeshes` / `setBaseColorRgba` |
| Model 比 GLES 明显偏暗 | 曾优先 sRGB + `UnormSrgb` | 非 sRGB surface + `Rgba8Unorm`；重编 native |
| H5 Model 无 WebGPU | create 失败 | 诚实失败；勿用 WebGL 冒充 |
| 期望自拼 Compute / 逐条 draw | P0 仅 Buffer | 见 Roadmap P1+；粗块仍可用 |
| iOS 开裸 `xcodeproj` | 链不上 | 开 **xcworkspace** |
| 改了 Rust 只编 Kotlin | 旧 `.so` 行为 | 重跑 `build-*.sh`（含 wasm） |
| 鸿蒙当 Vulkan 必成 | 建 surface 失败 | 当前主路径 GLES；查 `backendId()` |
| 只要 Kuikly 页内岛 | 接错层 | 用 [Holm](https://github.com/SoFarNoBug/KuiklyHolm)（其 wgpu 轨再依赖本库） |

## 仓库指路

| 路径 | 角色 |
|---|---|
| [`sample/`](../sample/) | 独立冒烟说明 |
| [`kmp-wgpu/`](../kmp-wgpu/) | Kotlin 原语（细 API Device · ComputeReadback） |
| [`kmp-wgpu-surface/`](../kmp-wgpu-surface/) | Surface + FullscreenPass + ModelPass |
| [`kmp-wgpu-native/`](../kmp-wgpu-native/) | Rust · 各端产物（Fullscreen / Model 分表） |
| 根 [README.md](../README.md) | 路人 |
| [CONTRIBUTING.md](../CONTRIBUTING.md) | 维护 / 发版 |
