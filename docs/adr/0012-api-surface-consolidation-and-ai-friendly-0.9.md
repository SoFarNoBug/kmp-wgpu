# ADR 0012 · 0.9 公开面收口 + AI 友好改造

- 日期：2026-12-31
- 状态：已接受（Q1–Q23 逐题确认，全部取推荐项 a；Q18 追加三仓是一条链：`kmp-wgpu` 底层 → `kmp-scene-3d` 引擎层 → `KuiklyScene3d` UI 层）
- 关系：**部分取代** [ADR 0011](0011-webgpu-idl-alignment-0.9.md) 的包名、异步双轨、surface 兼容保留三处口径；0011 的 IDL 对齐、ABI 4、ops v7、诚实失败原则继续有效

## 背景

0.9 已把 WebGPU 1.0 核心 IDL 能力做完并通过四端冒烟，但旧 0.8 公开面与新 `com.jlj.kmp.wgpu.idl` 并存，`kmp-wgpu-surface` 仍挂旧 Present 概念，H5 的 0.9 IDL 运行时未进 wasm；同时代码对 AI 编码不友好（两套入口、回调/Sync 混用、样例零散、文档易漂移、多个千行手写文件）。

## 决策

### A. 接口去留

1. 对外只留 0.9 标准接口一套，包名由 `com.jlj.kmp.wgpu.idl` **迁回 `com.jlj.kmp.wgpu`**；删除旧 0.8 公开 API，不留 `@Deprecated` 兼容层。`kmp-wgpu-surface` 保持 `com.jlj.kmp.wgpu.surface`，只保留平台窗口入口（`*Surfaces`）+ 三个糖（`ComputeReadback` / `FullscreenPass` / `ModelPass`，签名不变、内部改接 0.9、不再暴露 `GpuSurface`）。
2. 异步只留 `suspend` 一套：删除公开 `*Async(onDone)`、`*Sync`、`*Blocking`；H5 也用 `suspend`（JS Promise），不再有同步阻塞路径。同步辅助只允许 `private`。
3. 画布入口只留 `kmp-wgpu-surface` 的 `*Surfaces.createCanvasContext(...)`；删除 `kmp-wgpu` 平台侧的 `GPU.createCanvasContext`。设备仍走 `GPU.requestAdapter()` → `adapter.requestDevice()` 两步。
4. 标准签名以 WebGPU IDL 为准：`requestAdapter()` 返回 `GPUAdapter?`；`GPUBuffer.mapAsync()` 返回 `Unit`，数据经 `getMappedRange()`（返回副本，文档注明）。
5. 公开异常 `GpuException`，消息统一「操作 失败: 原生错误（怎么改）」；普通失败抛异常，字段级校验错误走 `pushErrorScope` / `popErrorScope`。
6. `GPUCommandEncoder` 在 Kotlin 侧录命令，`finish()` 通过原生 `OP_BATCH=300` 一次提交整帧；pass encoder 与 encoder 共用录制器。批处理不做负句柄改写（pass 句柄即 encoder 句柄）。
7. 非标准扩展集中在 `GpuExtensions.kt`：`textureCopyBytesPerRow`、`GPUDevice.timestampPeriodNs`（设备创建响应新增 `timestampPeriodNs`）、`GPU.isAvailable()`、`GPU.blockedMessage()`，以及给 surface 用的低层桥 `GPUCanvasContext.preferredFormat` / `resizeCanvas`、`nativeCanvasContext`、iOS/Android/Ohos 原生画布句柄桥。

### B. 糖与平台入口（实现说明）

8. 三个糖全部在 Kotlin 侧用 0.9 标准接口重写，原 Rust `primitives` / `fullscreen_pass` / `model_pass` / `compute_readback` / `session` / 旧 C/JNI 导出全部删除，原生层只剩 `idl_codec` / `idl_convert` / `idl_features` / `idl_runtime`（+ Android JNI 薄桥）。
9. **与 Q13「糖签名不变」的交叉调整**：`*Surfaces.createFullscreenPass`、`*Surfaces.createModelPass`、`ModelPass.create` 仅**增加 `suspend`**（参数与返回不变），因为设备创建已统一为 `suspend`、H5 无阻塞路径；`tick` / `resize` 等仍为同步帧泵方法。`ComputeReadback` 按 Q13 改 `suspend fun createComputeReadback()` + `suspend fun ComputeReadback.computeReadback(...)`。
10. 为糖新增三个非标准原生 op：`202` 画布首选格式查询、`205` 画布 resize；均不属于 WebGPU IDL。

### C. H5 补齐

11. `idl_runtime` 编入 wasm32：wasm 上实例为 `BROWSER_WEBGPU | GL`；阻塞点改为 `block_on_native` + wasm32 早期返回；新增 `wasm_ops.rs` 异步门面实现 6 个需等待的 op（1 requestAdapter、2 requestDevice、12 buffer mapAsync、28 getCompilationInfo、51 popErrorScope、63 onSubmittedWorkDone），导出 `kmp_wgpu_idl_call`、`kmp_wgpu_idl_call_async`、`kmp_wgpu_idl_canvas_create_web`。
12. JS 桥要求页面提供 `window.__kmpWgpu = { ready, abiVersion(), hasWgpu(), idlCall(op, bytes), idlCallAsync(op, bytes), idlCanvasCreate(canvas, w, h) }`；`available()` 真判定 ABI/能力，不再固定报错。

### D. AI 友好改造

13. 生成器 `tools/idlgen/index.mjs` 改包名并把生成物拆为 `GpuEnums.kt` / `GpuDescriptors.kt` / `GpuDescriptorWriters.kt`，自动产出 `docs/api-reference.md`（签名、必填/可选/默认、枚举、状态）与 `docs/idl-coverage.md`。
14. 根 `AGENTS.md`（硬规则 / 路由 / 自检）+ `docs/ai-cookbook.md`（按任务模板，每个 kotlin 代码块用 `<!-- sample: XxxSample -->` 绑定可编译样例）。
15. 样例九组（compute / 清屏 / 三角形 / 混合+MSAA+深度 / 纹理采样 / Query / RenderBundle / 错误作用域 / 画布上屏）落在 `com.jlj.kmp.wgpu.samples`，另有 `SmokeRunner` 输出 `WG_SMOKE` 行；全部随模块编译并进入自检。
16. 一条总自检 `tools/check.sh`：生成器重跑且生成物无漂移 → `cargo test` → 四目标 `cargo check` → 四端 Kotlin 编译 → 轻量机检 `tools/check-ai-hygiene.mjs`（旧包 import、旧原生符号、公开 `*Sync`/`*Async(onDone)`/`*Blocking`、cookbook 与样例对照、参考文档生成标记）。
17. 文件大小规则：手写文件 ≤800 行软上限、>1000 行必须拆；生成物按主题分文件。

### E. 拆分与交付

18. `idl_runtime` 按对象族拆为 `idl_runtime/{mod,instance,canvas,device_ops,resources,queue,encoder,compute_pass,bundle,pipeline_render,passes,batch,wasm_ops,tests,tests_batch}.rs`；`IdlObjects.kt` 按对象族拆为 14 个文件。
19. 版本 `0.9.0`（根 `gradle.properties`）；本轮仅本地提交，不执行 `publish-maven.sh`、不 push。
20. 三仓一起迁移：`kmp-scene-3d`、`KuiklyScene3d` 同分支 `feat/wgpu-0.9-webgpu-idl`；UI 层只跟随迁移、不扩功能（保持其 ADR 0002「不直接依赖 wgpu」）。
21. 验收：三层全部重跑（Rust 单测 + 四目标 check、Kotlin 四端编译、Android 三星真机、鸿蒙真机、iPhone Duo 模拟器、H5 浏览器冒烟含 0.9 IDL wasm），三星/鸿蒙真机把原生画布跑通勾绿；iOS 物理真机无设备，诚实留待。

## 影响

- 下游必须按 0.9 新包名与 `suspend` 迁移；0.8 API 无私兼容。
- 公开 API 仍有一处非标准的「低层桥」函数（`nativeCanvasContext` 等）供 surface 模块使用，已在文档标注「应用不要直接调」。
- 新增的原生 op（202/205/300）是非标准扩展；202/205 归入 `GpuExtensions.kt` 说明，300 为内部批处理。
