# kmp-wgpu

> **写一遍 WGSL，四端都能跑。**
> Kotlin Multiplatform 的 **WebGPU 1.0 风格 GPU 原语库**：公开面对齐 W3C WebGPU IDL，底层 Rust + [`wgpu` 30](https://wgpu.rs/)，一套 Kotlin 代码覆盖 **Android / iOS / HarmonyOS / Web**。

```kotlin
val adapter = GPU.requestAdapter() ?: error("no GPU adapter")
val device = adapter.requestDevice()
// 建 buffer/texture/管线 → 录命令 → submit → mapAsync 回读 / 上屏 canvas
```

## 为什么用它

- 🎯 **真·WebGPU 心智**：`GPU` / `GPUAdapter` / `GPUDevice` / `GPUBuffer` / `GPUTexture` / 绑定与管线 / `GPUCommandEncoder` / `GPURenderPassEncoder` / `GPUComputePassEncoder` / `GPURenderBundleEncoder` / `GPUCanvasContext` / Query / 错误作用域——直接用 WebGPU 官方概念写代码，不用学新 DSL。
- ⚡ **四端同一份 API**：Kotlin 公开面 + 各端原生 GPU 后端（Android Vulkan/GL、iOS Metal、鸿蒙 GLES、Web WebGPU/WebGL2）。
- 🧮 **计算与渲染全链路**：Compute shader、Render pipeline（顶点/实例、blend、MSAA、depth/stencil、模板、storage texture）、纹理与采样器、Render Bundle、遮挡/时间戳 Query、Error Scope、原生画布上屏。
- 🍬 **开箱即用的三个糖**：`ComputeReadback`（无窗口算力回读）、`FullscreenPass`（全屏片元特效）、`ModelPass`（网格 + 贴图 + 光照）。
- 🤖 **AI 编码友好**：九组可编译标准样例 + 一条命令的机检门禁 + 生成式 API 参考，宿主项目让 AI 抄样例即可写对。
- 🧱 **诚实失败**：不支持的能力明确抛 `GpuException`，不偷偷换渲染栈。

## 支持平台

| 平台 | GPU 后端 | 验证状态 |
|---|---|---|
| **Android** | Vulkan（旧 Exynos 自动 GL 优先） | ✅ 三星 SM-A505F 真机冒烟 10/10 + 渲染验证 |
| **iOS** | Metal（模拟器 arm64 / 真机 arm64） | ✅ iPhone Duo 模拟器冒烟 10/10 + 渲染验证；物理真机待测 |
| **HarmonyOS** | GLES | ✅ Mate 60 Pro 真机冒烟 10/10 + 渲染验证 |
| **Web / H5** | WebGPU 优先，WebGL2 兜底（Rust 编到 wasm32） | ✅ `h5-smoke` 4/4 页通过（Chromium） |

> 0.9 公开面：Kotlin 一套包名 `com.jlj.kmp.wgpu`（标准对象 + 生成类型）+ `com.jlj.kmp.wgpu.surface`（平台窗口入口 + 三个糖）。旧 0.8 API 已删除，不留兼容层。

## 能力一览

| 分类 | 能力 |
|---|---|
| 设备 | `requestAdapter` / `requestDevice`（`suspend`）、`features`、`limits`、`adapterInfo`、设备丢失 `lost()`/`onlost`、未捕获错误 `onuncapturederror` |
| 内存资源 | `GPUBuffer`（`mapAsync`/`getMappedRange`/`unmap`）、`GPUTexture`/`GPUTextureView`、`GPUSampler`、`queue.writeBuffer`/`writeTexture` |
| 着色与绑定 | `GPUShaderModule` + 编译信息、`BindGroupLayout` / `BindGroup` / `PipelineLayout`、`getBindGroupLayout` |
| 管线 | Compute / Render 管线（同步与 `Async`）、顶点缓冲布局、实例化、混合、深度/模板、MSAA×4、多渲染目标 |
| 命令录制 | 计算 Pass（`dispatchWorkgroups[Indirect]`、`setImmediates`）、渲染 Pass（视口/裁剪/绘制/间接绘制/遮挡查询/时间戳/`executeBundles`）、Render Bundle、Buffer↔Texture 拷贝、`clearBuffer`、`resolveQuerySet`；整帧一次批量提交 |
| 画布 | 四端原生画布 `configure` / `getCurrentTexture` / `present` / `unconfigure`，`preferredFormat`、`resizeCanvas` |
| 异步模型 | 只此一种：`suspend`（H5 也是 Promise），没有 `*Sync` / 回调式 `*Async` |
| 糖 | `ComputeReadback`、`FullscreenPass`、`ModelPass` |
| 互操作 | 不支持的外部纹理路径（`importExternalTexture`、`copyExternalImageToTexture`）明确报错 |

完整接口见 [docs/guide.md](docs/guide.md)；签名表见 [docs/api-reference.md](docs/api-reference.md)。

## 文档地图

| 你是 | 看哪里 |
|---|---|
| 路人 / 想了解这是什么 | 本 README |
| 想接入、依赖本库（或它的编码 AI） | **[docs/guide.md](docs/guide.md)**：都有哪些 API、每类 API 怎么用、画布/糖/H5 宿主接入 |
| 想按任务直接抄代码 | [docs/ai-cookbook.md](docs/ai-cookbook.md)（代码均可编译，对应 `samples/`） |
| 查某个类/字段/枚举的完整签名 | [docs/api-reference.md](docs/api-reference.md)（生成物） |
| 维护本仓、改 Rust/Kotlin、重编产物、发版 | [CONTRIBUTING.md](CONTRIBUTING.md) · [AGENTS.md](AGENTS.md) |
| 查术语 / 设计缘由 | [CONTEXT.md](CONTEXT.md) · [docs/adr/0012](docs/adr/0012-api-surface-consolidation-and-ai-friendly-0.9.md) |
| 看验证记录 | [docs/device-check-list-0.9.md](docs/device-check-list-0.9.md) |

## 版本与边界

| | |
|---|---|
| 版本 | `0.9.0`（分支 `feat/wgpu-0.9-webgpu-idl`，未发渠道） |
| 包 | `io.github.sofarnobug:kmp-wgpu` · `kmp-wgpu-surface` |
| 原生 ABI | `4` |
| 许可 | MIT |
| 下游 | 3D 引擎 [kmp-scene-3d](https://github.com/SoFarNoBug/kmp-scene-3d) → UI 层 [KuiklyScene3d](https://github.com/SoFarNoBug/KuiklyScene3d) |

本仓只做 **GPU 原语**：不解析 glTF/PNG，不内置场景图或特效目录；这些在上层引擎与 UI 层。
