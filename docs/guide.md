# kmp-wgpu 接入指南（0.9）

写给**要接入本库的人（以及宿主项目的编码 AI）**：本库都有哪些 API、每类 API 怎么用、平台入口和 H5 宿主怎么接。
按任务直接抄代码 → [ai-cookbook.md](ai-cookbook.md)；逐字段精确签名 → [api-reference.md](api-reference.md)（生成物）。本文代码省略 import，类型都在 `com.jlj.kmp.wgpu` / `com.jlj.kmp.wgpu.surface`。

## 1. 依赖与平台产物

```kotlin
// 标准对象（WebGPU 心智）
implementation("io.github.sofarnobug:kmp-wgpu:0.9.0")
// 可选：窗口入口 + 三个糖
implementation("io.github.sofarnobug:kmp-wgpu-surface:0.9.0")
```

原生运行时按端随产物分发，**无需手写 JNI / C 绑定**：

| 平台 | 原生产物 | 说明 |
|---|---|---|
| Android | `libkmp_wgpu_native.so`（arm64-v8a） | 随 AAR 的 jniLibs 打包；`AndroidSurfaces` 自动 `System.loadLibrary` |
| iOS | `KmpWgpuNative.xcframework`（真机 + 模拟器） | KMP cinterop 自动链接 |
| HarmonyOS | `libkmp_wgpu_native.so`（arm64） | 放 `entry/libs/arm64-v8a/`（或走 ohpm 包）；KMP 侧用 `ohosInclude` |
| H5 | `kmp_wgpu_native.js` + `kmp_wgpu_native_bg.wasm` | 由宿主页面加载并暴露 `window.__kmpWgpu`，见 §7 |

**先选入口**：只需无窗口算力/回读 → 糖 `ComputeReadback`；只要全屏片元/简单网格上屏 → 糖 `FullscreenPass` / `ModelPass`；其余（引擎、复杂管线、多 Pass、自定义渲染）→ 标准接口。引擎类项目不要用糖，直接走标准接口。

## 2. API 全景

| 对象 | 包 | 作用 |
|---|---|---|
| `GPU` | `com.jlj.kmp.wgpu` | 静态入口：`requestAdapter()` |
| `GPUAdapter` | 同上 | 能力查询 + `requestDevice()` |
| `GPUDevice` | 同上 | **唯一资源/命令工厂**：建 buffer/texture/sampler/shader/bindGroup/pipeline/encoder/querySet；错误作用域；`queue` |
| `GPUQueue` | 同上 | `submit`、`writeBuffer`、`writeTexture`、`onSubmittedWorkDone` |
| `GPUBuffer` | 同上 | 线性内存：`mapAsync` / `getMappedRange` / `unmap` |
| `GPUTexture` / `GPUTextureView` / `GPUSampler` | 同上 | 纹理、视图、采样器 |
| `GPUShaderModule` | 同上 | WGSL 模块 + `getCompilationInfo` |
| `GPUBindGroupLayout` / `GPUBindGroup` / `GPUPipelineLayout` | 同上 | 绑定布局与绑定组 |
| `GPUComputePipeline` / `GPURenderPipeline` | 同上 | 计算/渲染管线，`getBindGroupLayout(index)` |
| `GPUQuerySet` | 同上 | 遮挡/时间戳查询 |
| `GPUCommandEncoder` | 同上 | 录命令；`finish()` 后交 `queue.submit` |
| `GPUComputePassEncoder` / `GPURenderPassEncoder` | 同上 | Pass 内命令（共用一个录制器） |
| `GPURenderBundleEncoder` / `GPURenderBundle` | 同上 | 预录渲染命令包，可复用 |
| `GPUCanvasContext` | 同上 | 画布：`configure` / `getCurrentTexture` / `present`（平台入口创建） |
| `GPUError` 系（`GPUValidationError` 等） | 同上 | 错误作用域/未捕获错误；异常类 `GpuException` |
| `AndroidSurfaces` / `IosSurfaces` / `OhosSurfaces` / `JsSurfaces` | `com.jlj.kmp.wgpu.surface` | 四端窗口入口 + 糖工厂 |
| `ComputeReadback` / `FullscreenPass` / `ModelPass` | `com.jlj.kmp.wgpu.surface` | 三个糖 |

异步规则：WebGPU 的 Promise 操作在本库一律是 **`suspend`**（`requestAdapter`/`requestDevice`/`mapAsync`/`popErrorScope`/`lost`/`getCompilationInfo`/`onSubmittedWorkDone`/`create*PipelineAsync`），没有回调式 `*Async`，也没有公开 `*Sync`。所有类型不透明句柄都可用 `.handle` 给底层扩展使用。

## 3. 设备初始化

```kotlin
suspend fun init(): GPUDevice {
    val adapter = GPU.requestAdapter() ?: throw GpuException("没有可用的 GPU 适配器")
    val device = adapter.requestDevice(
        GPUDeviceDescriptor(
            label = "my-device",
            requiredFeatures = emptyList(),          // 例：listOf(Feature.TEXTURE_COMPRESSION_BC)
            requiredLimits = mapOf("maxTextureDimension2D" to 4096),
        ),
    )
    device.onuncapturederror = { err -> println("uncaptured: ${err.message}") }
    device.onlost = { info -> println("device lost: ${info.reason} ${info.message}") }
    return device
}
```

- 能力查询：`adapter.features`（`FeatureSet`，可当 `Set<String>` 用，也可按 `Feature` 枚举查）、`adapter.limits`（`GPUSupportedLimits`，36 个属性如 `maxTextureDimension2D`）、`adapter.info`（`GPUAdapterInfo`：`backend` / `vendor` / `device` / `description` / `subgroupMinSize` / `subgroupMaxSize`）。
- 设备创建后 `device.features` / `device.limits` / `device.adapterInfo` 反映实际生效值；`device.timestampPeriodNs` 是扩展（见 §8）。
- `device.destroy()` 释放设备；**不要**在热路径重复 `requestAdapter`/`requestDevice`。
- `device.lost()` 是非阻塞 `suspend` 查询；回调通知走 `onlost`（事件泵在每次 GPU 调用后派发）。

## 4. 资源

### 4.1 Buffer

```kotlin
val buf = device.createBuffer(
    GPUBufferDescriptor(size = 16, usage = GPUBufferUsage.MAP_READ or GPUBufferUsage.COPY_DST),
)
device.queue.writeBuffer(buf, 0, byteArrayOf(/* ... */))
// 回读：
buf.mapAsync(GPUMapMode.READ)
val bytes: ByteArray = buf.getMappedRange() // 副本；可传 offset/size
buf.unmap()
buf.destroy()
```

- `usage` 用 `GPUBufferUsage` 位旗：`MAP_READ` / `MAP_WRITE` / `COPY_SRC` / `COPY_DST` / `INDEX` / `VERTEX` / `UNIFORM` / `STORAGE` / `INDIRECT` / `QUERY_RESOLVE`。
- `mapAsync(mode, offset = 0, size = null)` 返回 `Unit`；`getMappedRange(offset, size)` 返回 **`ByteArray` 副本**（与浏览器 WebGPU 的实时视图不同）；读完 `unmap()`。`buf.mapState` 可查状态。

### 4.2 Texture / TextureView / Sampler

```kotlin
val tex = device.createTexture(
    GPUTextureDescriptor(
        size = GPUExtent3D(width, height, 1),
        format = GPUTextureFormat.RGBA8UNORM,
        usage = GPUTextureUsage.TEXTURE_BINDING or GPUTextureUsage.COPY_DST,
        mipLevelCount = 1,
        sampleCount = 1,
    ),
)
val view = tex.createView() // 可传 GPUTextureViewDescriptor（mip/array 层、dimension、aspect、swizzle）
device.queue.writeTexture(
    GPUTexelCopyTextureInfo(tex),
    rgbaBytes,
    GPUTexelCopyBufferLayout(bytesPerRow = textureCopyBytesPerRow(width)), // 256 对齐
    GPUExtent3D(width, height, 1),
)
val sampler = device.createSampler(
    GPUSamplerDescriptor(magFilter = GPUFilterMode.LINEAR, minFilter = GPUFilterMode.LINEAR),
)
tex.destroy(); view.destroy()
```

- `GPUTexture` 暴露 `width/height/depthOrArrayLayers/mipLevelCount/sampleCount/dimension/format/usage/textureBindingViewDimension`。
- `usage` 用 `GPUTextureUsage`：`COPY_SRC` / `COPY_DST` / `TEXTURE_BINDING` / `STORAGE_BINDING` / `RENDER_ATTACHMENT`。作为 render target 必须有 `RENDER_ATTACHMENT`，被 `copyTextureToBuffer` 读必须有 `COPY_SRC`。
- `SamplerDescriptor` 字段：`addressModeU/V/W`、`magFilter/minFilter/mipmapFilter`、`lodMinClamp/lodMaxClamp`、`compare`（阴影比较采样）、`maxAnisotropy`。

### 4.3 Shader 模块

```kotlin
val module = device.createShaderModule(GPUShaderModuleDescriptor(code = wgslText))
val info = module.getCompilationInfo() // suspend
info.messages.forEach { println("${it.type} ${it.lineNum}:${it.linePos} ${it.message}") }
```

### 4.4 绑定布局 / 绑定组 / 管线布局

```kotlin
val bgl = device.createBindGroupLayout(
    GPUBindGroupLayoutDescriptor(
        entries = listOf(
            GPUBindGroupLayoutEntry(
                binding = 0, visibility = GPUShaderStage.COMPUTE,
                buffer = GPUBufferBindingLayout(type = GPUBufferBindingType.READ_ONLY_STORAGE),
            ),
            GPUBindGroupLayoutEntry(
                binding = 1, visibility = GPUShaderStage.FRAGMENT,
                texture = GPUTextureBindingLayout(sampleType = GPUTextureSampleType.FLOAT),
            ),
            GPUBindGroupLayoutEntry(
                binding = 2, visibility = GPUShaderStage.FRAGMENT,
                sampler = GPUSamplerBindingLayout(type = GPUSamplerBindingType.FILTERING),
            ),
        ),
    ),
)
val bindGroup = device.createBindGroup(
    GPUBindGroupDescriptor(
        layout = bgl,
        entries = listOf(
            GPUBindGroupEntry(0, GPUBufferBinding(storageBuf, offset = 0)),
            GPUBindGroupEntry(1, texView),
            GPUBindGroupEntry(2, sampler),
        ),
    ),
)
val pipelineLayout = device.createPipelineLayout(
    GPUPipelineLayoutDescriptor(bindGroupLayouts = listOf(bgl)),
)
```

- `GPUBindGroupEntry.resource` 是三种可绑定资源之一：`GPUBufferBinding(buffer, offset, size)` / `GPUTextureView` / `GPUSampler`（`GPUBindingResource` 标记接口）。
- `GPUBufferBindingLayout.type`：`UNIFORM` / `STORAGE` / `READ_ONLY_STORAGE`；`GPUTextureBindingLayout` 另有 `viewDimension`（`D2D` / `D2D_ARRAY` / `CUBE`）与 `multisampled`；`storageTexture` 用 `GPUTextureBindingLayout` 同级的 `GPUBindGroupLayoutEntry.storageTexture`（`GPUStorageTextureBindingLayout`，`WRITE_ONLY` 等）。
- `visibility` 是 `GPUShaderStage` 位旗（`VERTEX` / `FRAGMENT` / `COMPUTE`）。`GPUShaderStage` 之外的 0.9 扩展没变。
- 不想手写 layout 时，管线 `layout = null` 用自动布局，再通过 `pipeline.getBindGroupLayout(index)` 取回布局建 bindGroup。

## 5. 管线

### 5.1 Compute pipeline

```kotlin
val compute = device.createComputePipeline(
    GPUComputePipelineDescriptor(
        label = "doubling",
        layout = pipelineLayout,          // 或 null = auto
        compute = GPUProgrammableStage(module = module, entryPoint = "main"),
    ),
)
// 另有 suspend fun createComputePipelineAsync(descriptor)
```

### 5.2 Render pipeline

```kotlin
val pipeline = device.createRenderPipeline(
    GPURenderPipelineDescriptor(
        label = "triangle",
        layout = null,
        vertex = GPUVertexState(
            module = module, entryPoint = "vs_main",
            buffers = listOf(
                GPUVertexBufferLayout(
                    arrayStride = 32,
                    stepMode = GPUVertexStepMode.VERTEX,
                    attributes = listOf(
                        GPUVertexAttribute(GPUVertexFormat.FLOAT32X3, offset = 0, shaderLocation = 0),
                        GPUVertexAttribute(GPUVertexFormat.FLOAT32X3, offset = 12, shaderLocation = 1),
                    ),
                ),
            ),
        ),
        primitive = GPUPrimitiveState(topology = GPUPrimitiveTopology.TRIANGLE_LIST, cullMode = GPUCullMode.NONE),
        depthStencil = GPUDepthStencilState(
            format = GPUTextureFormat.DEPTH24PLUS,
            depthWriteEnabled = true,
            depthCompare = GPUCompareFunction.LESS,
        ),
        multisample = GPUMultisampleState(count = 1),
        fragment = GPUFragmentState(
            module = module, entryPoint = "fs_main",
            targets = listOf(
                GPUColorTargetState(
                    format = GPUTextureFormat.BGRA8UNORM,
                    blend = GPUBlendState(
                        color = GPUBlendComponent(GPUBlendOperation.ADD, GPUBlendFactor.SRC_ALPHA, GPUBlendFactor.ONE_MINUS_SRC_ALPHA),
                        alpha = GPUBlendComponent(GPUBlendOperation.ADD, GPUBlendFactor.ONE, GPUBlendFactor.ONE_MINUS_SRC_ALPHA),
                    ),
                ),
            ),
        ),
    ),
)
// 另有 suspend fun createRenderPipelineAsync(descriptor)
```

- `fragment.targets` 的 `format` 必须与渲染目标纹理格式一致；`depthStencil.format` 与深度附件一致；`multisample.count`（1/4）与附件 `sampleCount` 一致。
- `vertex.buffers` 可为空（用 `@builtin(vertex_index)`）；每项含 `arrayStride`、`stepMode`（`VERTEX`/`INSTANCE`）、`attributes`（`format`/`offset`/`shaderLocation`）。
- 完整可运行最小例：`samples/TriangleSample.kt`；MSAA+混合+深度：`samples/BlendMsaaDepthSample.kt`。

## 6. 命令录制

`GPUCommandEncoder` 的方法在 Kotlin 侧**只录命令**（本地缓冲区），`finish()` 时通过 `OP_BATCH` 一次提交整帧给原生层，再返回 `GPUCommandBuffer`；`device.queue.submit(cmdBuffer)` 真正入队。Pass 编码器与 encoder 共用同一个录制器，所以 `beginRenderPass` 返回的 pass 方法同样是录命令。尽量每帧只 `finish()` 一次，不要逐条命令 `submit`。

### 6.1 计算 Pass

```kotlin
val encoder = device.createCommandEncoder()
val pass = encoder.beginComputePass(GPUComputePassDescriptor(label = "compute"))
pass.setPipeline(computePipeline)
pass.setBindGroup(0, bindGroup)             // 可带 dynamicOffsets: List<Int>
pass.dispatchWorkgroups(workgroupCountX)    // 可传 x, y=1, z=1
pass.dispatchWorkgroupsIndirect(indirectBuffer, indirectOffset) // 可选
pass.end()
device.queue.submit(encoder.finish())
```

- `GPUComputePassEncoder`：`setPipeline`、`setBindGroup`、`dispatchWorkgroups(x,y,z)`、`dispatchWorkgroupsIndirect(buffer, offset)`、`setImmediates(rangeOffset, data, dataOffset, dataSize)`、`pushDebugGroup`/`popDebugGroup`/`insertDebugMarker`、`end`。
- `GPUComputePassDescriptor.timestampWrites` 可给 pass 首尾写时间戳（`GPUComputePassTimestampWrites(querySet, beginningOfPassWriteIndex, endOfPassWriteIndex)`）。

### 6.2 渲染 Pass

```kotlin
val pass = encoder.beginRenderPass(
    GPURenderPassDescriptor(
        label = "main",
        colorAttachments = listOf(
            GPURenderPassColorAttachment(
                view = targetView,
                clearValue = GPUColor(0.05, 0.05, 0.08, 1.0),
                loadOp = GPULoadOp.CLEAR,     // 或 GPULoadOp.LOAD 保留旧内容（clearValue 可空）
                storeOp = GPUStoreOp.STORE,
                // resolveTarget = msaaResolvedView, // MSAA 解析目标（可选）
            ),
        ),
        depthStencilAttachment = GPURenderPassDepthStencilAttachment(
            view = depthView,
            depthClearValue = 1f,
            depthLoadOp = GPULoadOp.CLEAR,
            depthStoreOp = GPUStoreOp.STORE,
        ),
        occlusionQuerySet = querySet,   // 可选
        // timestampWrites = GPURenderPassTimestampWrites(querySet, 0, 1), // 可选
    ),
)
pass.setPipeline(pipeline)
pass.setBindGroup(0, frameBindGroup)
pass.setVertexBuffer(0, vertexBuffer)
pass.setIndexBuffer(indexBuffer, GPUIndexFormat.UINT32)
pass.drawIndexed(indexCount)
pass.end()
device.queue.submit(encoder.finish())
```

`GPURenderPassEncoder` 方法：`setPipeline`、`setBindGroup(index, bindGroup, dynamicOffsets)`、`setViewport(x,y,width,height,minDepth,maxDepth)`、`setScissorRect(x,y,width,height)`、`setBlendConstant(color)`、`setStencilReference(reference)`、`beginOcclusionQuery(index)` / `endOcclusionQuery()`、`executeBundles(list)`、`setVertexBuffer(slot, buffer, offset, size)`、`setIndexBuffer(buffer, indexFormat, offset, size)`、`draw(vertexCount, instanceCount=1, firstVertex=0, firstInstance=0)`、`drawIndexed(indexCount, instanceCount=1, firstIndex=0, baseVertex=0, firstInstance=0)`、`drawIndirect(buffer, offset)`、`drawIndexedIndirect(buffer, offset)`、`setImmediates(...)`、debug 标记、`end()`。

颜色/深度附件描述符字段：`colorAttachments: List<GPURenderPassColorAttachment?>`（每项 `view`、`depthSlice`、`resolveTarget`、`clearValue`、`loadOp`、`storeOp`）；`depthStencilAttachment`（`view`、`depthClearValue`、`depthLoadOp`、`depthStoreOp`、`depthReadOnly`、`stencilClearValue`、`stencilLoadOp`、`stencilStoreOp`、`stencilReadOnly`）。

### 6.3 Render Bundle

```kotlin
val bundleEnc = device.createRenderBundleEncoder(
    GPURenderBundleEncoderDescriptor(colorFormats = listOf(GPUTextureFormat.RGBA8UNORM)),
)
bundleEnc.setPipeline(pipeline)
bundleEnc.setVertexBuffer(0, vb)
bundleEnc.draw(3)
val bundle = bundleEnc.finish()
// 记录阶段：
renderPass.executeBundles(listOf(bundle))
```

`GPURenderBundleEncoder`：`setPipeline`、`setBindGroup`、`setVertexBuffer`、`setIndexBuffer`、`draw`、`drawIndexed`、`drawIndirect`、`drawIndexedIndirect`、`setImmediates`、debug 标记、`finish()` → `GPURenderBundle`。`descriptor` 需声明 `colorFormats`（可选 `depthStencilFormat`、`sampleCount`、`depthReadOnly`、`stencilReadOnly`）。

### 6.4 拷贝 / 清空 / Query

```kotlin
encoder.copyBufferToBuffer(src, srcOffset, dst, dstOffset, size)   // 也可 copyBufferToBuffer(src, dst, size)
encoder.copyBufferToTexture(srcInfo, dstInfo, copySize)
encoder.copyTextureToBuffer(srcInfo, dstInfo, copySize)
encoder.copyTextureToTexture(srcInfo, dstInfo, copySize)
encoder.clearBuffer(buffer, offset = 0, size = null)
encoder.resolveQuerySet(querySet, firstQuery = 0, queryCount = 1, destination = resolveBuf, destinationOffset = 0)
```

- `GPUTexelCopyBufferInfo(buffer, offset=0, bytesPerRow=null, rowsPerImage=null)`；`GPUTexelCopyTextureInfo(texture, mipLevel=0, origin=GPUOrigin3D(), aspect=ALL)`；`copySize: GPUExtent3D`。
- Query：`device.createQuerySet(GPUQuerySetDescriptor(type = GPUQueryType.OCCLUSION 或 TIMESTAMP, count))`；遮挡 query 在 RenderPass 里配对 `beginOcclusionQuery`/`endOcclusionQuery`，时间戳可写在 pass 的 `timestampWrites`；两者都用 `resolveQuerySet` 写入 `QUERY_RESOLVE | COPY_SRC` buffer 再 `copyBufferToBuffer` + `mapAsync` 读（完整例：`samples/QuerySample.kt`）。
- 注意：0.9 IDL 没有 `CommandEncoder.writeTimestamp`；用 pass 级 `timestampWrites`，或读取 `device.timestampPeriodNs` 把时间戳 tick 换算为纳秒。

### 6.5 Queue

```kotlin
device.queue.submit(commandBuffer)                  // 也可 submit(listOf(cb1, cb2))
device.queue.writeBuffer(buffer, bufferOffset, bytes, dataOffset = 0, size = null)
device.queue.writeTexture(destination, bytes, GPUTexelCopyBufferLayout(bytesPerRow = ...), extent)
device.queue.onSubmittedWorkDone()                  // suspend：等待已提交工作全部完成
```

`copyExternalImageToTexture` 在 0.9 明确抛 `GpuException`（诚实失败，先把图片上传为普通纹理）。

## 7. 错误处理

```kotlin
device.pushErrorScope(GPUErrorFilter.VALIDATION)
// ... 可能触发校验错误的调用，例如 createRenderPipeline(...)
val err: GPUError? = device.popErrorScope() // suspend
when (err) {
    null -> println("ok")
    is GPUValidationError -> println("validation: ${err.message}")
    is GPUOutOfMemoryError -> println("oom: ${err.message}")
    is GPUInternalError -> println("internal: ${err.message}")
    else -> println("error: ${err.message}")
}
```

- **同步失败**（无适配器、参数非法、原生 panic 等）：抛公开 `GpuException`，消息格式「`操作` 失败: 原生错误（怎么改）」。原生 panic 细节会带出（`native panic ...`）。
- **WebGPU 字段级校验错误**：按 WebGPU 语义通过 `pushErrorScope` / `popErrorScope` 捕获为 `GPUValidationError` / `GPUOutOfMemoryError` / `GPUInternalError`（`GPUErrorFilter`：`VALIDATION` / `OUT_OF_MEMORY` / `INTERNAL`）。未进作用域的错误投递到 `device.onuncapturederror`。
- 设备丢失：`device.lost()`（非阻塞，未丢返回 null）/ `device.onlost`（`GPUDeviceLostInfo(reason, message)`）。
- 管线/着色器编译诊断：`GPUShaderModule.getCompilationInfo()` 返回 `GPUCompilationInfo.messages`（`type`/`lineNum`/`linePos`/`offset`/`length`/`message`）。
- 明确不支持的能力（`importExternalTexture`、`copyExternalImageToTexture` 等）会抛 `GpuException` 或给出明确错误，不会静默成功。

## 8. 非标准扩展（`GpuExtensions.kt`）

| 扩展 | 用法 |
|---|---|
| `textureCopyBytesPerRow(width, bytesPerPixel = 4)` | 256 字节对齐的 `bytesPerRow`，回读/上传纹理时直接用 |
| `GPUDevice.timestampPeriodNs` | 每个时间戳 tick 的纳秒数（`Double`） |
| `GPU.isAvailable()` | 0.9 原生/wasm 运行时是否可用 |
| `GPU.blockedMessage()` | 不可用时的原因（可用时为空串） |
| `GPUCanvasContext.preferredFormat(device)` | 该画布 + 设备首选 swapchain 格式（**原生画布用它，不要假设一定是 BGRA8UNORM**） |
| `GPUCanvasContext.resizeCanvas(w, h)` | 改变画布像素尺寸（原生层同步 re-configure，`configure` 之前或糖内部用） |
| `nativeCanvasContext(handle, w, h)` | 低层桥（仅 surface 平台入口内部用，应用勿调） |

## 9. 画布与上屏

平台入口只在 `kmp-wgpu-surface`：

| 平台 | 工厂 | 传入 |
|---|---|---|
| Android | `AndroidSurfaces.createCanvasContext(surface, width, height)` | `android.view.Surface` |
| iOS | `IosSurfaces.createCanvasContext(metalLayer, width, height)` | `CAMetalLayer*`（`COpaquePointer`） |
| HarmonyOS | `OhosSurfaces.createCanvasContext(nativeWindow, width, height)` | `OHNativeWindow*`（`COpaquePointer`） |
| H5 | `JsSurfaces.createCanvasContext(canvas, width, height)` | `org.w3c.dom.HTMLCanvasElement` |

```kotlin
suspend fun drawOnce(surface: android.view.Surface, width: Int, height: Int) {
    val device = GPU.requestAdapter()!!.requestDevice()
    val ctx = AndroidSurfaces.createCanvasContext(surface, width, height)
    val format = ctx.preferredFormat(device)       // 必需：各端用各自首选格式
    ctx.configure(
        GPUCanvasConfiguration(
            device = device,
            format = format,
            usage = GPUTextureUsage.RENDER_ATTACHMENT, // 默认即此值
            alphaMode = GPUCanvasAlphaMode.OPAQUE,
        ),
    )
    // 每帧：
    val frame = ctx.getCurrentTexture()             // 返回 GPUTexture；createView() 后作 render pass 附件
    val view = frame.createView()
    val enc = device.createCommandEncoder()
    val pass = enc.beginRenderPass(GPURenderPassDescriptor(
        colorAttachments = listOf(GPURenderPassColorAttachment(
            view = view, clearValue = GPUColor(0.05f.toDouble(), 0.05, 0.08, 1.0),
            loadOp = GPULoadOp.CLEAR, storeOp = GPUStoreOp.STORE,
        )),
    ))
    pass.end()
    device.queue.submit(enc.finish())
    ctx.present()                                  // 上屏并结束本帧
}
```

`GPUCanvasContext` 方法：`configure(GPUCanvasConfiguration)`、`unconfigure()`、`getConfiguration(): GPUCanvasConfiguration?`、`getCurrentTexture(): GPUTexture`、`present()`；属性 `width`/`height`/`handle`。`GPUCanvasConfiguration` 字段：`device`（必填）、`format`（必填）、`usage`（默认 `0x10` = RENDER_ATTACHMENT）、`viewFormats`、`colorSpace`、`toneMapping`、`alphaMode`（默认 `OPAQUE`，另有 `PREMULTIPLIED`）。

约束：

- **每帧顺序固定**：`getCurrentTexture()` → 录制并 `submit` → `present()`。`present()` 之前不能再 `getCurrentTexture()`（否则原生层报 `previous frame not presented yet`）。
- 尺寸变化：`ctx.resizeCanvas(w, h)` 后重新 `ctx.configure(...)`（或改完尺寸再 configure）；糖的 `resize(w,h)` 已封装。
- Android 部分 Surface 只支持 `Inherit` alpha 模式：`configure` 会按 surface 能力自动回退 `alphaMode`/`presentMode`；格式不支持会直接报错。
- 画布纹理的 `usage` 须在 `GPUCanvasConfiguration.usage` 中声明（如需要 `COPY_SRC` 才能读屏）。

## 10. 三个糖（`com.jlj.kmp.wgpu.surface`）

### 10.1 ComputeReadback（无窗口算力回读）

```kotlin
val rb = createComputeReadback() ?: error("no GPU adapter")
val result: Result<FloatArray> = rb.computeReadback(
    shaderWgsl = COMPUTE_SAMPLE_DOUBLE_WGSL,   // 或自己的 WGSL
    input = floatArrayOf(1f, 2f, 3f, 4f),
    workgroupCountX = 1,
)
rb.destroy()
```

- `suspend fun createComputeReadback(): ComputeReadback?`（实现见 `ComputeReadback.kt`）；`GPUBuffer`/内部设备由糖管理。
- `suspend fun ComputeReadback.computeReadback(shaderWgsl, input: FloatArray, workgroupCountX: Int): Result<FloatArray>`。WGSL 约定：binding 0 = `var<storage, read> array<f32>` 输入，binding 1 = `var<storage, read_write> array<f32>` 输出；默认示例 `COMPUTE_SAMPLE_DOUBLE_WGSL`（`out[i] = in[i] * 2.0`，`@workgroup_size(64)`）。
- 方法：`destroy()`、`isAlive`、`handle`。失败以 `Result.failure` 返回，不抛给调用方。

### 10.2 FullscreenPass（全屏片元）

```kotlin
val pass = AndroidSurfaces.createFullscreenPass(surface, w, h) ?: error("create failed")
pass.setFragmentShader("""
@fragment fn fs_main(@location(0) uv: vec2f) -> @location(0) vec4f {
    return vec4f(uv, 0.5 + 0.5 * sin(u.time), 1.0);
}
""")
// 宿主帧循环：
pass.tick(dtSeconds)        // 内部 getCurrentTexture → 全屏三角绘制 → submit → present
pass.resize(newW, newH)
pass.drainErrors()          // List<Pair<code, message>>
pass.destroy()
```

- 工厂：`suspend fun {Android,Ios,Ohos,Js}Surfaces.createFullscreenPass(原生目标, w, h): FullscreenPass?`。
- 自定义片元着色器签名固定：`@fragment fn fs_main(@location(0) uv: vec2f) -> @location(0) vec4f`；可使用内置 `u`（group(0) binding 0，`FrameUniforms { time: f32, ... resolution: vec2f }`，见 `FRAME_UNIFORMS_WGSL`）。传空串清除自定义着色器（只清屏）。
- 方法：`setFragmentShader(wgsl): Boolean`、`setPlaying(Boolean)`、`tick(dtSecs): Boolean`、`resize(w,h)`、`drainErrors()`、`lastErrorCode()`/`lastErrorMessage()`、`backendId()`、`destroy()`。

### 10.3 ModelPass（网格 + baseColor 贴图 + 光照）

```kotlin
val mp = ModelPass.create(surface, w, h) ?: error("create failed")
mp.setMeshes(verts /* pos3+nrm3+uv2 交错，每顶点 8 float */, indices /* UInt32 */)
mp.setFrame(mvp16, color4, lit = true, lightDir3)
mp.setMaterial(metallic = 0.2f, roughness = 0.5f)
mp.setEye(eye3)
mp.setBaseColorRgba(rgbaBytes, texW, texH)   // 或 clearBaseColor()
mp.tick(dtSeconds)                          // 帧循环
mp.destroy()
```

- 工厂：`suspend fun {Android,Ios,Ohos,Js}Surfaces.createModelPass(原生目标, w, h): ModelPass?` 或 `suspend fun ModelPass.Companion.create(原生目标, w, h): ModelPass?`。
- 方法：`setMeshes(verts, indices): Boolean`（空数组清空网格）、`setFrame(mvp, color, lit, lightDir)`、`setMaterial(metallic, roughness)`、`setEye(eye)`、`setLights(dirs, colors, intensities)`（最多 8 盏，dirs/colors 每灯 3 float）、`setBaseColorRgba(rgba, w, h): Boolean`、`clearBaseColor()`、`setPlaying`、`tick(dtSecs): Boolean`、`resize`、`backendId()`、错误查询、`destroy()`。
- `FullscreenPass` 与 `ModelPass` **各自独立持有设备与画布**（互不共享）；同一个原生窗口不要同时建两个。
- 糖都自带错误缓存（`lastErrorCode`/`lastErrorMessage`/`drainErrors`），不抛出毁帧异常；创建失败时工厂返回 `null` 并可通过 `*Surfaces.lastCreateError()` 看原因。

## 11. H5 接入（Web / wasm）

1. 页面加载 `kmp_wgpu_native.js`（由 `.wasm` 同目录加载 `kmp_wgpu_native_bg.wasm`），在 `wasm_bindgen(...)` 完成后暴露：

```js
window.__kmpWgpu = {
  ready: true,
  abiVersion: () => wasm_bindgen.kmp_wgpu_abi_version(),             // 需要 >= 4
  hasWgpu: () => wasm_bindgen.kmp_wgpu_has_wgpu(),                   // 1 表示有 wgpu 后端
  idlCall: (op, bytes) => /* Int8Array，同步 op */,
  idlCallAsync: (op, bytes) => /* Promise<Int8Array>，异步 op */,
  idlCanvasCreate: (canvas, w, h) => Number(wasm_bindgen.kmp_wgpu_idl_canvas_create_web(canvas, w, h)),
}
```

2. Kotlin/JS 的 `ByteArray` 与 `wasm_bindgen` 的 `Uint8Array` 互转：宿主页面按下面写法包一层即可（Kotlin `ByteArray` 在 JS 侧对外是 `Int8Array`）：
```js
const toU8 = (a) => (a instanceof Uint8Array) ? a : new Uint8Array(a.buffer, a.byteOffset, a.byteLength)
const toI8 = (u8) => { const out = new Int8Array(u8.length); for (let i = 0; i < u8.length; i++) out[i] = u8[i] | 0; return out }
idlCall: (op, a) => toI8(wasm_bindgen.kmp_wgpu_idl_call(op | 0, toU8(a))),
idlCallAsync: (op, a) => wasm_bindgen.kmp_wgpu_idl_call_async(op | 0, toU8(a)).then(toI8),
```
3. 哪些 op 走异步：`1` requestAdapter、`2` requestDevice、`12` buffer mapAsync、`28` getCompilationInfo、`51` popErrorScope、`63` onSubmittedWorkDone；其余走同步 `idlCall`。
4. 画布：`JsSurfaces.createCanvasContext(canvas, w, h)`（HTMLCanvasElement，由传入的 canvas 创建 WebGPU/GL surface）；之后同 §9 的 configure/getCurrentTexture/present 流程。
5. wasm 后端为 `BROWSER_WEBGPU | GL`（优先 WebGPU，回退 WebGL2）；`hasWgpu()` 为 0 时 Kotlin 侧 `GPU.isAvailable()` 为 false，报 `原生运行时不可用` 并可用 `GPU.blockedMessage()` 看原因。

## 12. 平台说明与排错

- **Android**：Vulkan 后端；旧 Exynos/Mali（`HARDWARE/BOARD` 含 exynos/universal9610）自动 GL 优先。`preferredFormat` 以 `ctx.preferredFormat(device)` 为准。
- **iOS**：Metal；`IosSurfaces` 接收 `CAMetalLayer*`，图层需设置 `device` / `pixelFormat`（`bgra8Unorm` 等）与 `drawableSize`。
- **HarmonyOS**：IDL 实例固定 GLES（Vulkan 在部分华为驱动会崩）；传 `XComponent` 的 `OHNativeWindow*`。
- **H5**：见 §11；无阻塞路径，全部 `suspend`。

排错清单：

1. `GpuException: ... 原生运行时不可用` → 对应端原生产物未打包/版本旧：重编并同步产物（见 [CONTRIBUTING.md](../CONTRIBUTING.md)）；H5 看 `window.__kmpWgpu.error`。
2. 画面黑/没画出东西 → 先 `pushErrorScope(VALIDATION)` 包住管线创建与 draw；检查 `fragment.targets[*].format` 与附件一致、MSAA 附件 `sampleCount` 与管线 `multisample.count` 一致、管线 `layout`/bindGroup 匹配、`multisample.mask` 非 0。
3. 纹理回读/上传报错 → `bytesPerRow` 必须 256 对齐（用 `textureCopyBytesPerRow(width)`）；检查 `usage` 位旗（`COPY_SRC`/`COPY_DST`/`RENDER_ATTACHMENT`）与 `copySize`。
4. `getCurrentTexture ... previous frame not presented yet` → 上帧没 `present()`；或尺寸改变后没重新 `configure`。
5. 管线/着色器错误无异常 → 用 `getCompilationInfo()` 看 WGSL 诊断；WebGPU 校验错误是异步的，必须用错误作用域捕获。
6. 更多行为与设计依据：[CONTEXT.md](../CONTEXT.md) · [ADR 0012](../docs/adr/0012-api-surface-consolidation-and-ai-friendly-0.9.md) · [docs/device-check-list-0.9.md](device-check-list-0.9.md)。
