# kmp-wgpu 接入指南（0.9）

0.9 只保留一套公开面：**标准接口** `com.jlj.kmp.wgpu` + **平台入口与三个糖** `com.jlj.kmp.wgpu.surface`。按任务抄代码见 [ai-cookbook.md](ai-cookbook.md)；完整签名见 [api-reference.md](api-reference.md)。

## 1. 依赖

- 模块：`kmp-wgpu`（标准对象）与按需 `kmp-wgpu-surface`（窗口/糖）。
- 原生产物：Android `libkmp_wgpu_native.so`（ABI 4）、iOS `KmpWgpuNative.xcframework`、鸿蒙 `libkmp_wgpu_native.so`、H5 `kmp_wgpu_native.js` + `.wasm`（`kmp-wgpu-native/npm`）。
- 本地联调：`kmp.wgpu.local=true`（见 [CONTRIBUTING.md](../CONTRIBUTING.md)）。

## 2. 基本流程（标准接口）

```text
GPU.requestAdapter()            suspend, 可空
  └─ adapter.requestDevice()    suspend → GPUDevice
       ├─ device.createBuffer/Texture/Sampler/ShaderModule/BindGroupLayout/Pipeline...
       ├─ device.createCommandEncoder() → 录命令 → finish() → queue.submit(cb)
       ├─ device.queue.writeBuffer / writeTexture
       ├─ device.pushErrorScope / popErrorScope (suspend)
       └─ device.createTexture(...) 等
```

- **异步**：WebGPU Promise 操作全部是 `suspend`（无回调、无 `*Sync`）。H5 同样 `suspend`（JS Promise）。
- **buffer 映射**：`buffer.mapAsync(mode)` 返回 `Unit`，随后 `getMappedRange()` 取数据（返回**副本**），`unmap()` 释放。
- **错误**：普通失败抛 `GpuException`（「操作 失败: 原生错误（怎么改）」）；字段级校验错误经 `pushErrorScope` / `popErrorScope` 捕获为 `GPUError`。
- **命令提交**：`GPUCommandEncoder` 在 Kotlin 侧录制，`finish()` 通过 `OP_BATCH` 一次提交整帧。
- **非标准扩展**：`GpuExtensions.kt`（`textureCopyBytesPerRow`、`GPUDevice.timestampPeriodNs`、`GPU.isAvailable()`、`GPU.blockedMessage()` 等）。

## 3. 窗口上屏

入口只来自 `kmp-wgpu-surface`：

| 端 | 入口 |
|---|---|
| Android | `AndroidSurfaces.createCanvasContext(surface, w, h)` |
| iOS | `IosSurfaces.createCanvasContext(metalLayer, w, h)` |
| 鸿蒙 | `OhosSurfaces.createCanvasContext(nativeWindow, w, h)` |
| H5 | `JsSurfaces.createCanvasContext(canvas, w, h)` |

```kotlin
val ctx = AndroidSurfaces.createCanvasContext(surface, w, h)
val device = GPU.requestAdapter()!!.requestDevice()
val fmt = ctx.preferredFormat(device)
ctx.configure(GPUCanvasConfiguration(device = device, format = fmt,
    usage = GPUTextureUsage.RENDER_ATTACHMENT, alphaMode = GPUCanvasAlphaMode.OPAQUE))
// 每帧：ctx.getCurrentTexture() → 渲染 → submit → ctx.present()
```

约束：`getCurrentTexture()` 之后必须 `present()` 才能取下一帧；尺寸变化时 `resizeCanvas(w, h)` 后重新 `configure`（或直接用糖的 `resize`）。

## 4. 三个糖

| 糖 | 入口 | 说明 |
|---|---|---|
| `ComputeReadback` | `suspend fun createComputeReadback(): ComputeReadback?` + `suspend fun ComputeReadback.computeReadback(wgsl, input, workgroupCountX): Result<FloatArray>` | 无窗口算力回读；WGSL 约定 binding 0 输入 `array<f32>`、binding 1 输出 `array<f32>` |
| `FullscreenPass` | `suspend fun *Surfaces.createFullscreenPass(surface, w, h): FullscreenPass?` | 全屏三角形；`setFragmentShader(wgsl)`、`setPlaying`、`tick(dt)`（同步帧泵）、`resize`、`drainErrors`、`destroy` |
| `ModelPass` | `suspend fun *Surfaces.createModelPass(surface, w, h)` / `suspend fun ModelPass.Companion.create(...)` | 网格（pos3+nrm3+uv2）+ baseColor 贴图 + 光照；同样 `tick` 帧泵 |

`FullscreenPass` 与 `ModelPass` 各自独立持有画布与设备（分表）。**引擎类项目不要用糖**，直接用标准接口（见 `kmp-scene-3d`）。

## 5. H5 接入

页面加载 `kmp_wgpu_native.js` 与 `.wasm` 后需暴露：

```js
window.__kmpWgpu = {
  ready: true,
  abiVersion: () => wasm_bindgen.kmp_wgpu_abi_version(),
  hasWgpu: () => wasm_bindgen.kmp_wgpu_has_wgpu(),
  idlCall: (op, bytes) => /* Uint8Array → Int8Array 副本 */,
  idlCallAsync: (op, bytes) => /* Promise<Int8Array> */,
  idlCanvasCreate: (canvas, w, h) => Number(wasm_bindgen.kmp_wgpu_idl_canvas_create_web(canvas, w, h)),
}
```

- 同步 op 走 `kmp_wgpu_idl_call`；需等待的 op（1 requestAdapter / 2 requestDevice / 12 buffer mapAsync / 28 getCompilationInfo / 51 popErrorScope / 63 onSubmittedWorkDone）走 `kmp_wgpu_idl_call_async`（`Promise`）。
- Kotlin/JS 的 `ByteArray` 是 `Int8Array`，桥接函数需做 `Uint8Array ⇄ Int8Array` 转换（参考 `KuiklyScene3d` 的 `h5App/index.html`）。
- wasm 后端为 `BROWSER_WEBGPU | GL`（WebGPU 优先，WebGL2 兜底）。

## 6. 平台说明

- Android：常规 Vulkan→GL；老 Exynos（`HARDWARE/BOARD` 含 exynos/universal9610）旧 Present 路径 GL 优先。
- iOS：Metal（模拟器 arm64 已跑；物理真机待设备验证）。
- 鸿蒙：IDL 实例固定 GLES（Vulkan 在华为驱动连续创建设备会崩）。
- 不支持的能力（`importExternalTexture`、`copyExternalImageToTexture`）诚实抛 `GpuException`。

## 7. 排错

1. `原生运行时不可用`：重编对应端产物（`kmp-wgpu-native/build-*.sh`）并同步入库；H5 查 `window.__kmpWgpu.error`。
2. 采样/回读错位：检查 `bytesPerRow`（256 对齐，用 `textureCopyBytesPerRow`）、usage 位旗。
3. 管线创建失败：用 `pushErrorScope` 拿详细校验错误。
4. 行为对照：[CONTEXT.md](../CONTEXT.md)、[ADR 0012](../docs/adr/0012-api-surface-consolidation-and-ai-friendly-0.9.md)、[device-check-list-0.9.md](device-check-list-0.9.md)。
