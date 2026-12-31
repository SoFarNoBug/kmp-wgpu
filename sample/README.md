# kmp-wgpu sample

独立仓冒烟入口（不依赖上层业务壳）。完整接入 → [docs/guide.md](../docs/guide.md)。

当前公开发水位：**细 API P0–P5（0.6.1）** + ComputeReadback / Fullscreen / Model / 细 Present。  
**tip 0.8**（本地）：另含 depth/Instance、HDR / T→T / cube·array / Query（ops **v6**）；见 [guide](../docs/guide.md) · [device-check-list-0.8](../docs/device-check-list-0.8.md)。

## 细 API Device / Buffer（P0）

```kotlin
import com.jlj.kmp.wgpu.DeviceBufferSample

DeviceBufferSample.runSync().onSuccess { println(it) }

// H5：必须 Async；宿主挂 OffscreenDeviceSession.create → __kmpWgpu.createDevice
DeviceBufferSample.runAsync { result ->
    result.onSuccess { /* ok */ }
}
```

线程亲和：非创建线程调用会抛 `IllegalStateException(... thread affinity violated ...)`。

## 细 API Compute（P1）

```kotlin
import com.jlj.kmp.wgpu.ComputePipelineSample

ComputePipelineSample.runSync().onSuccess { out -> /* ×2 */ }
ComputePipelineSample.runAsync { result -> result.onSuccess { /* H5 */ } }
```

`runSync` 仅短样本；H5 / 大负载用 `runAsync`。

## 细 API Render 离屏（P2）

```kotlin
import com.jlj.kmp.wgpu.RenderPipelineSample

RenderPipelineSample.runSync().onSuccess { /* 中心像素非黑 */ }
RenderPipelineSample.runFailurePath()
RenderPipelineSample.runAsync { result -> result.onSuccess { /* ok */ } }
```

`copyTextureToBuffer` 的 `bytesPerRow` 默认 256 对齐；vertex step 仅 `Vertex`。

## 细 API 纹理 / B→T（P3 · 0.4）

```kotlin
import com.jlj.kmp.wgpu.TextureSampleSample

TextureSampleSample.runSync().onSuccess { /* 中心近纯红 */ }
TextureSampleSample.runWriteTexturePath()
TextureSampleSample.runFailureMissingBinding()
TextureSampleSample.runFailureBadFormat()
TextureSampleSample.runFailureBadBytesPerRow()
TextureSampleSample.runFailureMissingCopyDst()
TextureSampleSample.runAsync { result -> result.onSuccess { /* ok */ } }
```

主路径 writeBuffer→`copyBufferToTexture`；切片曾定 ops **v4**；**tip 为 v6**。

## Depth / Instance（0.7 · tip）

```kotlin
import com.jlj.kmp.wgpu.DepthRenderSample
import com.jlj.kmp.wgpu.InstanceDrawSample

DepthRenderSample.runSync().onSuccess { /* 深度遮挡 */ }
InstanceDrawSample.runSync().onSuccess { /* instanced draw */ }
```

## Device caps（0.6 P5）

```kotlin
import com.jlj.kmp.wgpu.DeviceCapsSample

DeviceCapsSample.runSync().onSuccess { println(it) }
DeviceCapsSample.runFailureOverBufferSize()
DeviceCapsSample.runFailureOverTextureSize()
DeviceCapsSample.runAsync { result -> result.onSuccess { /* ok */ } }
```

## Device features enable（0.6.1）

```kotlin
import com.jlj.kmp.wgpu.DeviceFeaturesSample

DeviceFeaturesSample.runSync().onSuccess { println(it) } // 或 SKIP
DeviceFeaturesSample.runFailureSync().onSuccess { println(it) } // 失败或 SKIP
DeviceFeaturesSample.runAsync { result -> result.onSuccess { /* ok */ } }
```

H5 宿主须 `__kmpWgpu.createDevice(mask)` → `OffscreenDeviceSession.create(mask)`。

## ComputeReadback 糖

```kotlin
import com.jlj.kmp.wgpu.ComputeReadbackSample

ComputeReadbackSample.run { result ->
    result.onSuccess { /* 输入 ×2 */ }
}
```

## Present · FullscreenPass

1. `AndroidSurfaces.create(surface, w, h, emptySet())` / `JsSurfaces.create(..., emptySet(), ...)` → `GpuSurface`
2. `FullscreenPass(gpu).setFragmentShader(solidFs)`
3. 每帧 `tick(dt)`

```wgsl
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4f {
    return vec4f(0.2, 0.55, 0.9, 1.0)
}
```

## 细 Present（0.5 P4）

宿主注入已 create 的 `GpuSurface`（与糖 **互斥**；切换先停旧泵）：

```kotlin
import com.jlj.kmp.wgpu.surface.FinePresentSample

FinePresentSample.run(gpuSurface).onSuccess { /* 清屏 + 互斥 + resetDriveMode 往返 */ }
```

手动四步：`getCurrentTexture` → `createView` → Present encode/submit → `present`；切糖前 `resetDriveMode()`。

Android Present tip：**先 Vulkan，失败再 GL**；以 `backendId()` / `SurfaceDevice.backendId` 为准。

---

术语：[CONTEXT.md](../CONTEXT.md) · Roadmap：[docs/roadmap-wgpu-primitives.md](../docs/roadmap-wgpu-primitives.md) · tip 门禁：[docs/device-check-list-0.8.md](../docs/device-check-list-0.8.md)
