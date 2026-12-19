# Changelog

## Unreleased（tip · 细 API 0.2–0.6.1）

> **公开发渠道仍为下方 0.1.0 / ohpm 0.1.1。** 下列条目在 tip 分支可用（本地 `includeBuild` / 重编 native）；再发版前同步版本号与渠道表。

### 0.6.1 · P5 扩展：按表开启（ADR 0008）

- [BREAK] 删除无参 `createDevice` / `createDeviceAsync`；改为必传 `requiredFeatures: Set<Feature>`（可 `emptySet()`）；Present 低层 `*Surfaces.create(..., requiredFeatures)` 对称
- [BREAK] Native ABI：`kmp_wgpu_device_create(mask)` / `session_create_*(…, mask)` / JNI·wasm 同形；`kmp_wgpu_abi_version` → **2**
- [ADD] 创建时把 `requiredFeatures` 写入 wgpu `required_features`；成功后 `features.containsAll(required)`；缺则 create 失败（文案含 `required feature not supported` + 名）
- [ADD] `DeviceFeaturesSample`（可移植开启成功 + 缺失项失败；六项全有则 SKIP）
- [NOTE] 糖不透传（内部 `emptySet()`）；不扩 Feature 枚举；无「用上」新 TextureFormat；无 optionalFeatures / Adapter
- [NOTE] H5 宿主须挂 `__kmpWgpu.createDevice(mask)` / `createSession(canvas, mask)`

### 0.6 · P5 能力矩阵查询（ADR 0007）

- [ADD] `Feature` 精选枚举；`SupportedLimits`；`Device` / `SurfaceDevice`：`availableFeatures` / `hasFeature` / `features`（本波空）/ `limits`
- [ADD] native：创建时缓存 adapter features + device limits；查询 ABI；`createBuffer` / `createTexture` 超限预检（文案含 `limits exceeded`）
- [ADD] `DeviceCapsSample`
- [NOTE] 不开 `requiredFeatures` / 真 Adapter / 全量 limits / 错误码枚举

### 0.5 · P4 最小细 Present（ADR 0006）

- [ADD] `GpuSurface.getCurrentTexture` / `present` / `preferredFormat` / `resetDriveMode`；`SurfaceTexture`；`SurfaceDevice.createCommandEncoder` + `PresentQueue`
- [ADD] core：`FineGpuOwner`；Present 帧钩子；`presentTextureView` / `presentCommandEncoder` 工厂
- [ADD] native：Session `get_current_texture` / `create_current_view` / `present` / `preferred_format` / `submit_ops` / `reset_drive_mode`；与 Fullscreen 互斥可切换
- [ADD] `FinePresentSample`
- [NOTE] `ModelPass` 分表 Session，不共享 Fullscreen `drive_mode`；configure 仍仅宽高

### 0.4 · P3 收齐（ADR 0005）

- [BREAK] Encoder 命令包 **ops version=4 唯一**（拒收 v3）
- [ADD] `CommandEncoder.copyBufferToTexture`
- [MODIFY] `TextureSampleSample`：主路径 writeBuffer→B→T→采样→读回；`runWriteTexturePath` 回归 host 上传
- [ADD] 故意失败：`runFailureBadBytesPerRow` / `runFailureMissingCopyDst`

### 0.3 · P3 纹理采样子集（ADR 0004）

- [BREAK] `writeBuffer` / `writeTexture` 归 **`Queue`**；`createTexture(TextureDescriptor)`；嵌套 `BindGroupLayoutEntry`；`TexelCopy*`；Encoder **ops version=3**（已被 0.4 的 v4 取代）
- [ADD] `Sampler` / `queue.writeTexture` / `TextureUsage.TEXTURE_BINDING`；`TextureSampleSample`

### 0.3 · P2 Render 离屏（ADR 0003）

- [ADD] `Texture` / `TextureView` / `RenderPipeline`；render pass（`draw` / `drawIndexed`）+ `copyTextureToBuffer`
- [BREAK] Encoder **ops version=2 唯一**（当时；现为 v4）
- [ADD] `RenderPipelineSample`；`bytesPerRow` 256 对齐（`textureCopyBytesPerRow`）

### 0.2 · P1 Compute 自由（ADR 0002）

- [ADD] `ShaderModule` / BGL / `PipelineLayout` / `ComputePipeline` / `BindGroup` / `CommandEncoder` / `copyBufferToBuffer` / `mapRead`(+Async)
- [ADD] `ComputePipelineSample`
- [MODIFY] `ComputeReadback` 内部改走细 API（对外签名不变）

### 0.2 · P0 命名与细 API 地基（ADR 0001）

- [BREAK] Present 壳 `Device` → **`SurfaceDevice`**；`GpuSurface.device` / `FullscreenPass.device` → **`surfaceDevice`**
- [BREAK] `HeadlessDevice` / `createHeadlessDevice*` → **`ComputeReadback`** / **`createComputeReadback*`**
- [BREAK] Native：`kmp_wgpu_headless_*` → **`kmp_wgpu_device_*`** + **`kmp_wgpu_compute_readback_run`**；JNI / wasm 同步改名
- [ADD] `createDevice[Async]` + `Buffer`（create / write / destroy）+ 单线程亲和；`DeviceBufferSample`

### ModelPass（tip）

- [ADD] 四端 ModelPass：UV + baseColor RGBA + metallic/roughness + 多灯；与 Fullscreen **分表**
- [FIX] 色域对齐 GLES：surface **优先非 sRGB**；baseColor `Rgba8Unorm`
- [MODIFY] README / guide / CONTRIBUTING：第三条 Present、色域、避坑与工厂表

---

## 0.1.0 — 2026-11-17 / 11-18

首发：ComputeReadback 回读 + FullscreenPass Present（四端）；故意 ABI break（无 liquid / scene / ClearTri）。

### 分发渠道（公开发 · 仍有效）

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
