# kmp-wgpu

**一份 WGSL，四端 GPU。**

**KMP 跨平台**的现代 GPU 入口：业务侧写同一套 Kotlin API + [WGSL](https://www.w3.org/TR/WGSL/)，底层是 [wgpu](https://wgpu.rs/)——兼容 [WebGPU](https://www.w3.org/TR/webgpu/) 的跨端实现。原生可落到 **Vulkan / Metal / D3D12 / OpenGL ES**，浏览器可落到 **WebGPU / WebGL2**。

你可以用它：

- **0.9 WebGPU 1.0 IDL 公开面（分支 `feat/wgpu-0.9-webgpu-idl`）**：`com.jlj.kmp.wgpu.idl` 包 —— 以 `docs/idl/webgpu.idl` 固定快照生成的枚举/字典 + 手写 `GPU` / `GPUAdapter` / `GPUDevice` / `GPUBuffer` / `GPUTexture` / 管线 / `GPUCommandEncoder` / `GPUCanvasContext` / 错误作用域 / Query 等，统一 `GPUDevice`，显式 `GPUCanvasContext.present()`；Android/iOS/鸿蒙原生就绪，H5 当前诚实报错
- **0.8 细 API（兼容保留）**：按 WebGPU 心智自拼 Device / Buffer / Compute / 离屏 Render / 纹理 / 细 Present / caps / `requiredFeatures`
- **粗块糖**：无窗口 `ComputeReadback`；全屏片元 `FullscreenPass`；网格 `ModelPass`（与 Fullscreen **分表**）

任意 KMP 工程或原生壳都能接；特效内容、业务算法由你自己写。库不内置特效目录；**不**在本库解析 glTF / PNG。

| | |
|---|---|
| Maven（**已发**） | `io.github.sofarnobug:kmp-wgpu:0.6.1` · `kmp-wgpu-surface:0.6.1` |
| Native（同波） | Android AAR jniLibs · Pod `KmpWgpuNative` **`:git`+`:tag => '0.6.1'`** · ohpm `@jlj/kmp-wgpu-native@0.6.1` · npm `@sofarnobug/kmp-wgpu-native@0.6.1` |
| 相对 0.1.0 | 硬破（命名分表 · ops v4 · ABI 2 · `requiredFeatures` 必传）；未迁宿主勿混用 |
| 语言 | Kotlin Multiplatform 脸 + Rust/`wgpu` 实现 |
| License | MIT |

> **路人读本页。** 接入与 API 全表 → [docs/guide.md](docs/guide.md)。版本切片 → [Roadmap](docs/roadmap-wgpu-primitives.md)。构建 / 发版 → [CONTRIBUTING](CONTRIBUTING.md) · [CHANGELOG](CHANGELOG.md)。

---

## 为什么是 wgpu / WebGPU？

传统移动端图形栈往往「每端一套」。[WebGPU](https://gpuweb.github.io/gpuweb/explainer/) 把现代 GPU 收成统一概念模型（Device / Queue / Buffer / Texture / Pipeline），用 **WGSL** 写着色器。[wgpu](https://wgpu.rs/) 是跨端实现：**kmp-wgpu** 把它接到 **Kotlin Multiplatform**。

```text
你的 KMP / App
    │  Kotlin API（com.jlj.kmp.wgpu*）
    ▼
kmp-wgpu / kmp-wgpu-surface
    │  JNI / C / wasm-bindgen
    ▼
kmp_wgpu_native（Rust + wgpu 30）
    │
    ├─ Android ──► 先 Vulkan，失败再 GLES（分后端尝试）
    ├─ iOS ──────► Metal
    ├─ 鸿蒙 ─────► 当前主路径 GLES（EGL + XComponent）
    └─ H5 ───────► WebGPU，否则 WebGL2（Fullscreen；Model 仅 WebGPU）
```

---

## 本库交到哪一步？（tip 0.8 · 公开发或仍 0.6.1）

| 场景 | 状态 | 说明 |
|---|---|---|
| 自拼 Compute / 离屏 Render / 纹理采样 / B→T | **已有** | 细 API P0–P3 · 0.4；见 guide |
| 细 Present（getCurrentTexture → encode → present） | **已有** | 0.5 · ADR 0006；与糖互斥可切换 |
| `availableFeatures` / `limits`（超限诚实失败） | **已有** | 0.6 · ADR 0007 |
| 按表开启 `requiredFeatures` | **已有** | 0.6.1 · ADR 0008；糖不透传 |
| depth + Instance（引擎地板） | **已有（tip）** | 0.7 · ADR 0009；含于 tip |
| **Engine-HDR（中间缓冲 / cube / Query）** | **0.8** | ADR 0010；ops v6 · ABI 3 加法；旧 API 保留兼容 |
| **WebGPU 1.0 IDL 全量对齐** | **开发中（0.9 分支）** | ADR 0011；ABI **4**；`com.jlj.kmp.wgpu.idl` 全量公开面 + 原生画布；账本 [idl-coverage.md](docs/idl-coverage.md) |
| 全屏片元 / 网格 Present / 无窗口回读糖 | **已有** | FullscreenPass · ModelPass · ComputeReadback |
| 上层 3D 引擎 | **另仓** | [`kmp-scene-3d`](../kmp-scene-3d) |
| `optionalFeatures` / 真 Adapter / IDL~95% | **0.9 分支已落地** | 见上；H5 IDL 运行时与旧 API 硬破清理仍待收尾 |
| 系统毛玻璃 / 内置特效目录 / 库内 glTF·PNG | **非目标** | 业务自写 WGSL；解析留给上层 |
| 完整游戏 / CAD 引擎 | **非目标** | 本库是原语层，不是引擎 |

演进 SoT：[docs/roadmap-wgpu-primitives.md](docs/roadmap-wgpu-primitives.md)。

---

## 各端 · 实际渲染后端

以运行时 **`backendId()`** 为准，文档不写死「某端 = 某 API」。

| 端 | 本仓常见情况 | 备注 |
|---|---|---|
| **Android** | Vulkan 或 OpenGL ES | **分后端尝试**：先 Vulkan，失败再 GL（勿联合枚举）；以 `backendId()` / `SurfaceDevice.backendId` 为准 |
| **iOS** | Metal | 绑 `CAMetalLayer` |
| **鸿蒙** | OpenGL ES（EGL + XComponent） | Mate 60 Pro 实测 GLES3；Vulkan 建 surface 常失败 → 回退 GLES |
| **H5** | WebGPU，否则 WebGL2 | ModelPass **仅 WebGPU**；无则 create 失败 |

---

## 模块怎么选

```text
无窗口算力 / 细 API     →  kmp-wgpu + 该端 native
还要画到屏上            →  再加 kmp-wgpu-surface
```

| 模块 | 坐标（0.6.1） | 你得到什么 |
|---|---|---|
| **kmp-wgpu** | `…:kmp-wgpu:0.6.1` | 细 API Device…caps / `requiredFeatures`；ComputeReadback 糖 |
| **kmp-wgpu-surface** | `…:kmp-wgpu-surface:0.6.1` | `*Surfaces`、FullscreenPass、ModelPass、细 Present |
| **kmp-wgpu-native** | 按端 `.so` / Pod / ohpm / npm | Rust 运行时：渠道 **ABI 2（0.6.1）**；tip **ABI 3**（Fullscreen / Model **分表**） |

```kotlin
repositories { mavenCentral() }

dependencies {
    implementation("io.github.sofarnobug:kmp-wgpu:0.6.1")
    implementation("io.github.sofarnobug:kmp-wgpu-surface:0.6.1") // Present 时
}
```

> 本地联调未发改动：设 `kmp.wgpu.local=true` + `includeBuild`（Ohos 用 `ohosInclude/`），见 [CONTRIBUTING](CONTRIBUTING.md)。

### Native 一眼表

| 端 | 怎么加 | 备注 |
|---|---|---|
| Android | `jniLibs/**/libkmp_wgpu_native.so`（主推 arm64） | 随 App / AAR |
| iOS | `pod 'KmpWgpuNative', :git => '…/kmp-wgpu.git', :tag => '0.6.1'`（**xcworkspace**） | Trunk 只读；勿用旧 `pod '…','0.1.0'` 配 0.6.1 Kotlin |
| 鸿蒙 | `ohpm install @jlj/kmp-wgpu-native@0.6.1` | ABI 2 |
| H5 | `npm i @sofarnobug/kmp-wgpu-native@0.6.1` | 须含 Model / mask 绑定的 wasm |

---

## 路径（分表 · ADR 0001）

```text
┌─ 细 API Device（无窗口）──────────────────────────┐
│  createDevice → Buffer / Compute / Render / Texture│
│  / Sampler / copy* / mapRead / caps / requiredFeat │
└────────────────────────────────────────────────────┘

┌─ ComputeReadback 糖 ───────────────────────────────┐
│  createComputeReadback → computeReadback(WGSL, …) │
└────────────────────────────────────────────────────┘

┌─ Present · FullscreenPass / 细 Present（0.5）──────┐
│  *Surfaces → GpuSurface.surfaceDevice              │
│  糖 tick  或  getCurrentTexture→encode→present     │
└────────────────────────────────────────────────────┘

┌─ Present · ModelPass（与 Fullscreen 分表）─────────┐
│  ModelPass.create · setMeshes · tick               │
└────────────────────────────────────────────────────┘
```

约定：`Device` / `ComputeReadback` / `SurfaceDevice` **三词勿混**；一次 `tick` / `computeReadback` = 一轮完整 GPU 工作；ModelPass **不懂** glTF/PNG。

---

## 最小接入 · ComputeReadback

```kotlin
import com.jlj.kmp.wgpu.ComputeReadbackSample

ComputeReadbackSample.run { result ->
    result.onSuccess { out -> /* 使用 out */ }
        .onFailure { err -> /* 处理失败 */ }
}
```

| 端 | 同步 | 异步 |
|---|---|---|
| Android | 仅短样本 | 大负载推荐 Async |
| H5 | 无 | **必须** `*Async` |
| iOS / 鸿蒙 | 有 | 可用 |

细 API / Present 示例 → [docs/guide.md](docs/guide.md) · [sample/README.md](sample/README.md)。

---

## 最小接入 · FullscreenPass（Android）

```kotlin
import com.jlj.kmp.wgpu.surface.AndroidSurfaces

val pass = AndroidSurfaces.createFullscreenPass(surface, width, height)
    ?: error(AndroidSurfaces.lastCreateError())

pass.setFragmentShader(
    """
    @fragment
    fn fs_main(in: VsOut) -> @location(0) vec4f {
        return vec4f(0.2, 0.55, 0.9, 1.0)
    }
    """.trimIndent(),
)
pass.tick(dtSecs)
println(pass.backendId())
```

| 端 | 工厂 |
|---|---|
| Android | `AndroidSurfaces.create` / `createFullscreenPass` |
| iOS | `IosSurfaces.create(metalLayer, w, h, emptySet())` |
| 鸿蒙 | `OhosSurfaces.create(nativeWindow, w, h, emptySet())` |
| H5 | `JsSurfaces.create(canvas, w, h, emptySet(), onSuccess, onError)` |

尚未设片元时，`tick` **只清屏**。改 Rust 后须重跑 `kmp-wgpu-native/build-*.sh`。

---

## 能力矩阵

**公开发 0.6.1**（下表）；**tip 0.8** 另含 depth/Instance、HDR 格式、T→T、cube/array、Query、`generateMipmap`（半尺寸 blit）——须本地 `includeBuild` / tip native，渠道包待发。

| | Android | iOS | 鸿蒙 | H5 |
|---|---|---|---|---|
| 细 API Device…0.6.1 | ✅ | ✅ | ✅ | ✅（仅 Async） |
| ComputeReadback | ✅ | ✅ | ✅ | ✅（仅 Async） |
| FullscreenPass | ✅ | ✅ | ✅ | ✅ |
| 细 Present（0.5） | ✅ | ✅ | ✅ | ✅ |
| ModelPass | ✅ | ✅ | ✅ | ✅（仅 WebGPU） |
| tip 0.7–0.8（depth / HDR / Query…） | tip | tip | tip | tip（部分导出待齐） |
| 缺 native | 失败可见 | 失败可见 | 失败可见 | 失败可见 |

---

## 常见问题

**Q. 和直接写 Vulkan / Metal / WebGL 有什么差别？**  
A. 业务写统一的 **wgpu / WGSL**；后端由 wgpu 选择，算法可跨端复用。

**Q. 0.1.0 和 0.6.1 什么关系？**  
A. **0.6.1** 是细 API 线首发渠道包（含 ModelPass · ABI 2）。**0.1.0** 仍是粗块首发历史坐标；不要把 0.6.1 Kotlin 配 0.1 native。Holm 等消费方另单抬依赖。

**Q. ModelPass 和 FullscreenPass 能共用 Session 吗？**  
A. **不能。** 分表创建。色域：优先非 sRGB surface；baseColor `Rgba8Unorm`。

**Q. 鸿蒙 / Android 是不是一定 Vulkan？**  
A. **以 `backendId()` / `SurfaceDevice.backendId` 为准。** 鸿蒙主路径常为 GLES；Android Present **先试 Vulkan，失败再 GL**（分后端，非联合枚举）。

---

## 仓库地图

| 路径 | 角色 |
|---|---|
| [`kmp-wgpu/`](kmp-wgpu/) | 细 API + ComputeReadback |
| [`kmp-wgpu-surface/`](kmp-wgpu-surface/) | Surface + Fullscreen / Model / 细 Present |
| [`kmp-wgpu-native/`](kmp-wgpu-native/) | Rust + 各端产物 |
| [`sample/`](sample/) | 冒烟入口 |
| [docs/guide.md](docs/guide.md) | 接入手册 |
| [docs/roadmap-wgpu-primitives.md](docs/roadmap-wgpu-primitives.md) | 原语 Roadmap |
| [docs/device-check-list-0.8.md](docs/device-check-list-0.8.md) | tip 0.8 四端门禁 |
| [docs/adr/](docs/adr/) | 切片 ADR |
| [CHANGELOG.md](CHANGELOG.md) | 版本与渠道 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 构建 / 发版 |
| [CONTEXT.md](CONTEXT.md) | 领域术语 |
