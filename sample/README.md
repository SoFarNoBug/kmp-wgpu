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

## 细 API 纹理采样（0.3 P3）

```kotlin
import com.jlj.kmp.wgpu.TextureSampleSample

// Android / iOS / Ohos：短同步冒烟（仅短样本；勿放大 RT / 冷启动塞 UI 线程）
TextureSampleSample.runSync().onSuccess { /* 中心近纯红 */ }
TextureSampleSample.runFailureMissingBinding() // 缺 TEXTURE_BINDING 须失败
TextureSampleSample.runFailureBadFormat() // format=99 须失败

// H5：必须 Async；须本波 ops v3 wasm + glue
TextureSampleSample.runAsync { result -> result.onSuccess { /* ok */ } }
```

规则：`queue.writeTexture` 行距 256 对齐；嵌套 BGL + `visibility` 必填；无 Present。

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

更多接入说明：[docs/guide.md](../docs/guide.md) · 术语：[CONTEXT.md](../CONTEXT.md) · Roadmap：[docs/roadmap-wgpu-primitives.md](../docs/roadmap-wgpu-primitives.md)。
