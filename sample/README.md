# kmp-wgpu sample

独立仓冒烟入口（不依赖上层业务壳）。

## 细 API Device / Buffer（0.2 P0）

```kotlin
import com.jlj.kmp.wgpu.DeviceBufferSample

// Android / iOS / Ohos：同步短路径
DeviceBufferSample.runSync().onSuccess { println(it) }

// H5：必须 Async；宿主须把 OffscreenDeviceSession.create 挂到 __kmpWgpu.createDevice
DeviceBufferSample.runAsync { result ->
    result.onSuccess { /* ok */ }
}
```

线程亲和：在非创建线程调用 `createBuffer` / `writeBuffer` / `destroy` 会抛
`IllegalStateException(... thread affinity violated ...)`。

## 细 API Compute（0.2 P1）

```kotlin
import com.jlj.kmp.wgpu.ComputePipelineSample

// 不用 ComputeReadback 糖
ComputePipelineSample.runSync().onSuccess { out -> /* ×2 */ }
ComputePipelineSample.runAsync { result -> result.onSuccess { /* H5 */ } }
```

`runSync` 仅短样本；H5 / 大负载用 `runAsync`。

## 细 API Render 离屏（0.3 P2）

```kotlin
import com.jlj.kmp.wgpu.RenderPipelineSample

// Android / iOS / Ohos：短同步冒烟
RenderPipelineSample.runSync().onSuccess { /* 中心像素非黑 */ }
RenderPipelineSample.runFailurePath() // 非法 format 须失败

// H5：必须 Async
RenderPipelineSample.runAsync { result -> result.onSuccess { /* ok */ } }
```

规则：`copyTextureToBuffer` 的 `bytesPerRow` 默认 256 对齐（见 `textureCopyBytesPerRow`）；vertex step 仅 `Vertex`。

## 细 API 纹理采样（0.4 P3 收齐）

```kotlin
import com.jlj.kmp.wgpu.TextureSampleSample

// Android / iOS / Ohos：短同步冒烟（主路径 writeBuffer→copyBufferToTexture；勿放大 RT）
TextureSampleSample.runSync().onSuccess { /* 中心近纯红 */ }
TextureSampleSample.runWriteTexturePath() // 回归 queue.writeTexture
TextureSampleSample.runFailureMissingBinding() // 缺 TEXTURE_BINDING 须失败
TextureSampleSample.runFailureBadFormat() // format=99 须失败
TextureSampleSample.runFailureBadBytesPerRow() // bytesPerRow 非 256 对齐须失败
TextureSampleSample.runFailureMissingCopyDst() // 纹理缺 COPY_DST 须失败

// H5：必须 Async；须本波 ops v4 wasm + glue
TextureSampleSample.runAsync { result -> result.onSuccess { /* ok */ } }
```

规则：B→T / `writeTexture` 行距均 256 对齐；嵌套 BGL + `visibility` 必填；无 Present；ops **v4**。

## Device caps（0.6 P5）

```kotlin
import com.jlj.kmp.wgpu.DeviceCapsSample

DeviceCapsSample.runSync().onSuccess { println(it) } // availableFeatures / limits
DeviceCapsSample.runFailureOverBufferSize() // 文案含 limits exceeded + maxBufferSize
DeviceCapsSample.runFailureOverTextureSize() // 文案含 limits exceeded + maxTextureDimension2D

// H5：
DeviceCapsSample.runAsync { result -> result.onSuccess { /* ok */ } }
```

## ComputeReadback 糖

```kotlin
import com.jlj.kmp.wgpu.ComputeReadbackSample

ComputeReadbackSample.run { result ->
    result.onSuccess { /* 输入 ×2 */ }
}
```

## Present（FullscreenPass）

1. `AndroidSurfaces.create(surface, w, h)` / `JsSurfaces.create(...)` → `GpuSurface`（持有 `surfaceDevice`）
2. `FullscreenPass(gpu).setFragmentShader(solidFs)`
3. 每帧 `tick(dt)`

示例片元：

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

手动四步：`getCurrentTexture` → `createView` → Present `createCommandEncoder` / `queue.submit` → `present`；切糖前 `resetDriveMode()`。见 guide「细 Present」。

更多接入说明：[docs/guide.md](../docs/guide.md) · 术语：[CONTEXT.md](../CONTEXT.md) · Roadmap：[docs/roadmap-wgpu-primitives.md](../docs/roadmap-wgpu-primitives.md)。
