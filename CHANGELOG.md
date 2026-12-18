# Changelog

## Unreleased

### 0.6 P5 能力矩阵查询（ADR 0007）

- [ADD] `Feature` 精选枚举；`SupportedLimits`；`Device` / `SurfaceDevice`：`availableFeatures` / `hasFeature` / `features`（本波空）/ `limits`
- [ADD] native：创建时缓存 adapter features + device limits；查询 ABI；`createBuffer` / `createTexture` 超限预检（文案含 `limits exceeded`）
- [ADD] `DeviceCapsSample`：查询冒烟 + 故意超 `maxTextureDimension2D` / `maxBufferSize`
- [NOTE] 不开 `requiredFeatures` / 真 Adapter / 全量 limits / 错误码枚举
- [NOTE] iOS / 鸿蒙须他机重编 native；本提交含 Android `.so` + wasm（编完后入库）

### 0.5 P4 最小细 Present（ADR 0006）

- [ADD] `GpuSurface.getCurrentTexture` / `present` / `preferredFormat` / `resetDriveMode`；`SurfaceTexture`；`SurfaceDevice.createCommandEncoder` + `PresentQueue`
- [ADD] core：`FineGpuOwner`；`WgpuPlatform` Present 帧钩子；`presentTextureView` / `presentCommandEncoder` 工厂
- [ADD] native：Session `get_current_texture` / `create_current_view` / `present` / `preferred_format` / `submit_ops` / `reset_drive_mode`；`drive_mode` 与 Fullscreen 互斥可切换
- [ADD] `FinePresentSample.run(gpuSurface)`（清屏 + 互斥失败 + reset 后往返）
- [NOTE] `ModelPass` 分表 Session，不共享 Fullscreen `drive_mode`
- [NOTE] configure 仍仅宽高；硬非目标：完整 configure / depth·MSAA / 改糖签名 / 并表 / P5
- [NOTE] iOS / 鸿蒙须他机重编 native；本提交含 Android `.so` + wasm（编完后入库）

### 0.4 P3 收齐（ADR 0005）

- [BREAK] Encoder 命令包 **ops version=4 唯一**（拒收 v3）
- [ADD] `CommandEncoder.copyBufferToTexture`（`TexelCopyBufferInfo` → `TexelCopyTextureInfo` + `Extent3D`）
- [MODIFY] `TextureSampleSample`：主路径 writeBuffer→B→T→采样→读回；`runWriteTexturePath` 回归 host 上传
- [ADD] 故意失败：`runFailureBadBytesPerRow` / `runFailureMissingCopyDst`（保留缺 binding / 坏 format）
- [NOTE] 无 Present / 无 T→T / 无 generateMipmap / 无 storage / 无 compute 采样 / 无新格式；P4 → 0.5
- [NOTE] iOS / 鸿蒙须他机重编 native；本提交含 Android `.so` + wasm（编完后入库）

### 0.3 P3 纹理采样子集（ADR 0004）

- [BREAK] `writeBuffer` / `writeTexture` 归 **`Queue`**（删除 `Device.writeBuffer`）
- [BREAK] `createTexture(TextureDescriptor)`；`createView` 可选 mip descriptor
- [BREAK] 嵌套 `BindGroupLayoutEntry`（visibility 必填 + buffer/texture/sampler layout）；`BindGroupEntry` 工厂
- [BREAK] `copyTextureToBuffer` / `copyBufferToBuffer` 近 IDL（`TexelCopy*` / `Extent3D`）；Encoder **ops version=3**
- [ADD] `Sampler` / `SamplerDescriptor`；`queue.writeTexture`；`TextureUsage.TEXTURE_BINDING`
- [ADD] `TextureSampleSample`：色块采样离屏 + 故意失败（缺 binding / 坏 format）
- [NOTE] 无 Present / 无 `copyBufferToTexture` / 无 generateMipmap / dynamic offset 拒绝 true
- [NOTE] iOS / 鸿蒙须他机重编 native；本提交含 Android `.so` + wasm（编完后入库）
- [NOTE] `runSync` / `mapRead` 仅短样本；宿主默认 `runAsync`

### 0.3 P2 Render 离屏（ADR 0003）

- [ADD] 细 API：`Texture` / `TextureView` / `RenderPipeline`；`CommandEncoder` render pass（`draw` / `drawIndexed`）+ `copyTextureToBuffer`
- [BREAK] Encoder 命令包 **ops version=2 唯一**（删除 v1 解析）
- [ADD] Color format：`RGBA8Unorm` / `RGBA8UnormSrgb`；`loadOp` Clear/Load；无 depth
- [ADD] `RenderPipelineSample`：离屏索引三角 + 中心像素近似断言
- [FIX] `copyTextureToBuffer` 默认 `bytesPerRow` 改为 `textureCopyBytesPerRow`（256 对齐）；native 校验；Sample/README/guide 对齐
- [NOTE] vertex step P2 仅 Vertex；`runSync`/`mapRead` 仅短样本
- [NOTE] iOS / 鸿蒙须他机重编 native；本提交含 Android `.so` + wasm（编完后入库）
- [NOTE] 真机表：`kuikly-holm/docs/reviews/device-check-list/kmp-wgpu-primitives-0.3-p2.md`（审核员产出；本单登记路径）

### 0.2 P1 Compute 自由（ADR 0002）

- [ADD] 细 API：`ShaderModule` / `BindGroupLayout` / `PipelineLayout` / `ComputePipeline` / `BindGroup` / `CommandEncoder`（清单批提交）/ `copyBufferToBuffer` / `mapRead` + `mapReadAsync`
- [ADD] `ComputePipelineSample`：不用糖复现 `out[i]=in[i]*2`
- [MODIFY] `ComputeReadback` 糖内部改走细 API（对外签名不变）
- [NOTE] iOS / 鸿蒙 native 须在对应机器重跑 `build-ios.sh` / `build-ohos.sh`（本提交含源码 + Android `.so` + wasm）

### Breaking · 0.2 P0 命名与细 API 地基（ADR 0001）

- [BREAK] Present 壳 `Device` → **`SurfaceDevice`**；`GpuSurface.device` / `FullscreenPass.device` → **`surfaceDevice`**
- [BREAK] `HeadlessDevice` / `createHeadlessDevice*` → **`ComputeReadback`** / **`createComputeReadback*`**
- [BREAK] Native：`kmp_wgpu_headless_*` → **`kmp_wgpu_device_*`** + **`kmp_wgpu_compute_readback_run`**；JNI `nativeCreateHeadless` → **`nativeCreateOffscreenDevice`**；wasm **`OffscreenDeviceSession`**
- [ADD] 细 API **`createDevice[Async]`** + **`Buffer`**（create / write / destroy）+ 单线程亲和
- [ADD] `CONTEXT.md` · `docs/adr/0001-…` · `docs/roadmap-wgpu-primitives.md` · `DeviceBufferSample`
- [NOTE] 须重编各端 native（`build-android` / `build-ios` / `build-ohos` / `build-wasm`）后下游才能链接新符号；Holm 等下游另单改名

### ModelPass（既有 Unreleased）

- [MODIFY] README / CONTRIBUTING / `docs/guide.md`：补 ModelPass 第三条 Present、色域约定、避坑与工厂表
- [FIX] ModelPass 色域对齐 GLES 双轨：surface **优先非 sRGB**；baseColor/白贴图 `Rgba8Unorm`
- [ADD] ModelPass UV + baseColor RGBA + metallic/roughness + 多灯；Android / iOS / Ohos / H5 ModelPass

## 0.1.0 — 2026-11-17 / 11-18

首发：ComputeReadback 回读 + FullscreenPass Present（四端）；故意 ABI break（无 liquid / scene / ClearTri）。

### 分发渠道

| 渠道 | 坐标 / 包 | 状态 |
|---|---|---|
| Maven Central | `io.github.sofarnobug:kmp-wgpu:0.1.0` · `kmp-wgpu-surface:0.1.0` | **已发** |
| git tag | `0.1.0`（含入库 `kmp-wgpu-native/dist/ios/KmpWgpuNative.xcframework`） | **已推** |
| CocoaPods | `KmpWgpuNative` `0.1.0`（仓根 `KmpWgpuNative.podspec`） | **trunk 已收**（CDN / `pod search` 可能滞后数小时） |
| ohpm | `@jlj/kmp-wgpu-native@0.1.1` | **已过审公开**（2026-11-18） |
| npm | `@sofarnobug/kmp-wgpu-native@0.1.0` | **已发**（scope=`sofarnobug`；与 ohpm `@jlj` 不同） |
| GitHub Release | [0.1.0](https://github.com/SoFarNoBug/kmp-wgpu/releases/tag/0.1.0) | **已建**（2026-11-18） |

### 其它

- iOS Pod：最低部署目标 **15.0**；xcframework 仅 **arm64**（含 sim），podspec 排除模拟器 `x86_64`
- 鸿蒙 ohpm `0.1.1`：相对 `0.1.0` 补 `dependencies: {}`（审核必填）；**已过审**，`ohpm install` 可走公开源

- [ADD] H5/Wasm `ModelPass`：`ModelPass.js.kt` + `build-wasm.sh`（与 Fullscreen 分表；供 Holm ADR 0020）。
