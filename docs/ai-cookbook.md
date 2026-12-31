# kmp-wgpu 0.9 · 宿主编码 AI 任务手册（按任务抄）

给**接入/依赖本库的编码 AI** 按任务抄的模板；API 总览与逐类用法看 [guide.md](guide.md)，逐字段签名看 [api-reference.md](api-reference.md)。

先选入口：
- 只需无窗口算力 / 回读：**糖** `ComputeReadback`（`com.jlj.kmp.wgpu.surface`）。
- 需要窗口（全屏片元 / 网格）：**糖** `*Surfaces.createFullscreenPass` / `ModelPass.create`。
- 其余一律用 **标准接口**（`com.jlj.kmp.wgpu`），写 WebGPU 心智。

所有代码块都对应 `kmp-wgpu/src/commonMain/kotlin/com/jlj/kmp/wgpu/samples/` 下可编译样例（`./tools/check.sh` 会核对）。

## 硬约束速记

- 异步只有 `suspend`；没有 `*Sync`、没有回调式 `*Async(onDone)`。
- `GPU.requestAdapter()` 可空；`adapter.requestDevice()` 可能抛 `GpuException`。
- `mapAsync(...)` 返回 `Unit`，数据用 `getMappedRange()`（副本），读完 `unmap()`。
- 校验错误用 `pushErrorScope` / `popErrorScope`，别指望普通调用直接抛。
- 画布：`val ctx = AndroidSurfaces.createCanvasContext(surface, w, h)`（iOS/鸿蒙/JS 同理），`ctx.configure(...)` → 渲染 → `ctx.present()`。
- `GPUCommandEncoder` 录完命令后 `finish()` 才一次提交整帧；期间每条命令只是本地记录。

## 1. 设备与能力查询

<!-- sample: ComputeSample -->
```kotlin
suspend fun createDevice(): GPUDevice {
    val adapter = GPU.requestAdapter() ?: throw GpuException("没有可用的 GPU 适配器")
    val device = adapter.requestDevice()
    println("${device.adapterInfo.backend} ${device.limits.maxTextureDimension2D} ${device.timestampPeriodNs}")
    return device
}
```
避坑：不要在热路径重复 requestAdapter/requestDevice；`device.features` 是 `FeatureSet`（枚举 + 字符串双视图）。

## 2. Compute 回读（compute = 1）

<!-- sample: ComputeSample -->
```kotlin
// 完整可编译版本：samples/ComputeSample.kt
val out = ComputeSample.run(device, floatArrayOf(1f, 2f, 3f, 4f))
// out == [2, 4, 6, 8]
```
或用糖：`val rb = createComputeReadback(); val r = rb?.computeReadback(wgsl, input, workgroups)`。
避坑：storage buffer 的 usage 必须含 `STORAGE`；copy 源加 `COPY_SRC`，回读 buffer 加 `MAP_READ | COPY_DST`；回读 size 与数据一致。

## 3. 清屏并回读（render clear = 2）

<!-- sample: ClearSample -->
```kotlin
// 完整可编译版本：samples/ClearSample.kt
val pixel = ClearSample.run(device) // [255, 64, 0, 255]
```
避坑：readback 的 `bytesPerRow` 必须 256 对齐（`textureCopyBytesPerRow(width)`）；`copyTextureToBuffer` 的 texture usage 要有 `COPY_SRC`。

## 4. 画一个三角形（render pipeline = 3）

<!-- sample: TriangleSample -->
```kotlin
// 完整可编译版本：samples/TriangleSample.kt
val pixel = TriangleSample.run(device) // [0, 255, 0, 255]
```
避坑：顶点着色器可不绑顶点缓冲（用 `@builtin(vertex_index)`）；`layout = null` 用自动布局；target 的 `format` 必须等于附件纹理 format。

## 5. 混合 + MSAA + 深度（= 4）

<!-- sample: BlendMsaaDepthSample -->
```kotlin
// 完整可编译版本：samples/BlendMsaaDepthSample.kt
val pixel = BlendMsaaDepthSample.run(device) // [0, 255, 0, 255]
```
避坑：MSAA 的 color/depth 纹理与管线 `multisample.count` 必须一致；要读结果必须给 color attachment 配 `resolveTarget`；`depthStoreOp = DISCARD` 合法但 `STORE` 也可以。

## 6. 纹理采样（= 5）

<!-- sample: TextureSample -->
```kotlin
// 完整可编译版本：samples/TextureSample.kt
val pixel = TextureSample.run(device) // 1x1 白纹理被采样后为 [255, 255, 255, 255]
```
避坑：`BGL` 里 texture 的 `sampleType` 与 sampler 的 `binding type`（FILTERING vs NON_FILTERING）要匹配；`writeTexture` 的 `bytesPerRow` 在高度 >1 时必须 256 对齐。

## 7. 遮挡查询（Query = 6）

<!-- sample: QuerySample -->
```kotlin
// 完整可编译版本：samples/QuerySample.kt
val samples = QuerySample.run(device) // occlusion 通过样本数（>0）
```
避坑：`renderPass.occlusionQuerySet` 要在 `beginRenderPass` 时传入；`resolveQuerySet` 的目标 buffer usage 要有 `QUERY_RESOLVE | COPY_SRC`；结果 8 字节/查询。

## 8. RenderBundle（= 7）

<!-- sample: RenderBundleSample -->
```kotlin
// 完整可编译版本：samples/RenderBundleSample.kt
val pixel = RenderBundleSample.run(device) // [0, 255, 0, 255]
```
避坑：bundle encoder 的 `colorFormats` 要和主 pass 的附件格式一致；bundle 内不能 `beginRenderPass`。

## 9. 错误作用域（= 8）

<!-- sample: ErrorScopeSample -->
```kotlin
// 完整可编译版本：samples/ErrorScopeSample.kt
val err: GPUError? = ErrorScopeSample.run(device) // 非空 GPUValidationError
```
避坑：`pushErrorScope` 与 `popErrorScope` 必须成对；`popErrorScope()` 是 `suspend`。

## 10. 原生画布上屏（= 9）

<!-- sample: CanvasPresentSample -->
```kotlin
// 完整可编译版本：samples/CanvasPresentSample.kt
// Android: val ctx = AndroidSurfaces.createCanvasContext(surface, w, h)
val fmt = ctx.preferredFormat(device)
ctx.configure(GPUCanvasConfiguration(device = device, format = fmt))
// ...渲染到 ctx.getCurrentTexture() ...
ctx.present()
```
避坑：`getCurrentTexture()` 之后必须 `present()` 才能再次获取下一帧；格式用 `preferredFormat(device)`，不要硬编码 BGRA；onDraw/尺寸变化时 reconfigure。

## 11. 简单页面用糖

```bash
# Android
val pass = AndroidSurfaces.createFullscreenPass(surface, w, h)
pass?.setFragmentShader("@fragment fn fs_main(@location(0) uv: vec2f) -> @location(0) vec4f { return vec4f(uv, 0.0, 1.0); }")
if (pass?.tick(dt) == false) Log.w("wgpu", pass.lastErrorMessage())
```
注意：`createFullscreenPass` / `createModelPass` / `ModelPass.create` 是 `suspend`；`tick` 仍是同步的帧泵方法；`ComputeReadback` 的创建与计算也是 `suspend`。

## 12. 常见失败对照

| 报错片段 | 怎么改 |
|---|---|
| `... 失败: 原生运行时不可用` | 对应端 native 产物未更新或未加载：重跑 `kmp-wgpu-native/build-*.sh`；H5 检查 `window.__kmpWgpu` |
| `mapAsync 失败: ...` | buffer 需 `MAP_READ`/`MAP_WRITE` usage 且未 destroy；先 `unmap()` 再 map |
| `createRenderPipeline 失败: ...` | 入口点名字、target format、BGL 与着色器绑定不一致；先 `pushErrorScope` 看详细报错 |
| `getMappedRange 失败: 当前 buffer 未映射` | 先 `await buffer.mapAsync(GPUMapMode.READ)` |
| `createCurrentTexture/...` | 画布未 configure 或上一帧未 `present()` |
