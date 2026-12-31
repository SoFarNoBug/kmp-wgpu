# 0.9 · WebGPU 1.0 IDL 全量对齐
> **部分被 [ADR 0012](0012-api-surface-consolidation-and-ai-friendly-0.9.md) 取代**：包名迁回 `com.jlj.kmp.wgpu`、异步只留 `suspend`、删除旧 0.8 面并重划 surface（0012 §A、§B）。本文其余决策（IDL 对齐 / ABI 4 / ops v7 / 诚实失败）继续有效。


在 0.8 Engine-HDR 之上，把公开面与能力一次对齐到 **WebGPU 1.0 核心 IDL**（`docs/idl/webgpu.idl`，W3C CRD 2026-11-16 固定快照），并推翻若干早期为“精选子集”做的约定。本 ADR 由 20 个 grill 决策定案。

**Status:** accepted（0.9 实现中）

## 口径

- **真源**：WebGPU 1.0 核心 IDL 全部接口与成员（仅排除 DOM/Canvas 宿主绑定细节：宿主窗口/视频对象本体、`NavigatorGPU` 等接线细节；相关字典字段按等价 KMP 类型建模）。
- **Feature 表**：覆盖全部 `GPUFeatureName`；另纳入 wgpu 原生扩展中有跨端价值者（`wgpu-timestamp-query-inside-encoders`、`timestamp-query-inside-passes`、`pipeline-statistics-query`、`multiview`、`immediates`）。对外同时提供强类型枚举常量与标准字符串视图，两种查询互通。
- **四端水位**：Android / iOS / 鸿蒙 / H5 均暴露完整 IDL 公开面并重编 native/wasm 产物；某端/后端物理能力不支持时按 WebGPU 语义如实失败（feature 报告 / 异步 reject / 校验错误），不假装可用。
- **`GPUExternalTexture`**：接口按标准全量提供。上游 wgpu 30 该能力仅 DX12/Metal 且 in-progress、web 后端未实现，本库按“哪端能走通走哪端，其余诚实失败”处理。
- **硬破**：删除被替代的旧签名/字段、不留 `@Deprecated` 别名；Encoder ops **version=7 唯一**（拒收 v6）；Native **ABI=4**；版本 **0.9.0**。
- **0.7/0.8 渠道包**：不单独发布，由 0.9.0 取代。
- **发布动作**：0.9 分支做到验收通过（四端编译 + 全部新增样例在真机/浏览器跑通留档 + 文档/账本/ADR/CHANGELOG）即止；实际发布渠道包（Maven/npm/ohpm/Pod、tag）等验收通过后另行确认。

## 领域与 API

- **单一 Device**：合并旧 `Device`（离屏）与 `SurfaceDevice`（Present）为 WebGPU 心智的单一 `Device`；`SurfaceDevice` 概念对外退场。画布由 `GPUCanvasContext` 承担。**推翻 ADR 0001「分表到底」结论**（内部 native 句柄路由可保留为实现细节）。`GPUCanvasContext` 位于 `kmp-wgpu` 标准对象包内。
- **上屏**：标准 `GPUCanvasContext.configure` / `getCurrentTexture` / `unconfigure`（配置字典全字段）+ 一个显式 `present()` 扩展（原生端无浏览器“任务结束自动上屏”时机）。
- **异步双轨**：IDL 中每个 Promise 方法提供 commonMain `suspend` 与 `*Async(onDone: (Result<T>) -> Unit)` 两套；native 可达处保留同步便捷面。
- **回调线程**：默认投递到各端主线程（Android 主 Looper / iOS 主队列 / 鸿蒙主线程 / H5 事件循环）；创建 `Device` 时可传自定义调度器覆盖。
- **模块边界**：`kmp-wgpu` 放全部标准对象（含画布上下文类型）；`kmp-wgpu-surface` 只留“把窗口接进来”的平台入口 + 两个糖（`FullscreenPass` / `ModelPass`）。
- **糖**：`ComputeReadback` / `FullscreenPass` / `ModelPass` 保留原便利签名，内部改接 0.9 新 API。

## 实现与 IDL 管理

- 官方 `webgpu.idl` 固定快照 vendor 至 `docs/idl/webgpu.idl`；`tools/idlgen` 生成 Kotlin 枚举、字典 data class、字段校验/TLV 编码、feature/limits 表与覆盖率账本；**生成脚本与生成产物入库**，构建/发版不联网。
- 真正调用 GPU 的桥接与着色器相关部分手写（四端平台实现 + Rust）。
- 默认回调调度器为各端主线程，可被 Device 级自定义调度器覆盖。

## Consequences

- `kmp-wgpu` / `kmp-wgpu-surface` 的既有对外签名全部按 IDL 形状重排；`kmp-scene-3d` 等消费方需同步迁移（另分支）。
- ops v7 / Native ABI 4 使 0.8 及更早 native 产物不可与 0.9 Kotlin 混用；四端 `build-*.sh` 产物必须随 0.9 重编入库。
- 覆盖率账本 `docs/idl-coverage.md` 由生成器渲染，每个接口/成员必须有机检登记（✅ 或 ⚠️+原因）；缺项构建失败。
- 0.9 验收后，发布动作另行确认；不自动打 tag / publish。
- **安卓老 Exynos 注记**：`SM-A505F`（exynos9610）旧 Present/ModelPass 路径下 Vulkan 会话可建但首帧崩溃，`Build.HARDWARE/BOARD` 含 exynos 时 Present/ModelPass 改 GL 优先；IDL headless 在 A50 上 Vulkan 冒烟通过。
- **鸿蒙后端注记**：IDL 运行时在鸿蒙固定走 GLES/EGL（`new_headless_instance` 仅 `Backends::GL`）。实测华为 Mate 60 Pro 的 Vulkan 驱动在「已使用一个设备后再创建第 3 个设备」时于 `vkCreateBindGroupLayout` 原生崩溃；GLES 为生产 Present 已验证路径。Android/iOS 不受影响。
