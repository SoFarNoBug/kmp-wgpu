# kmp-wgpu · 原语完整化版本 Roadmap

- Status: Draft
- Date: 2026-12-13
- Branch context: 可在任意分支维护；落地实现建议另开 `feat/wgpu-primitives-*`
- Relates: Holm [ADR 0013](https://github.com/SoFarNoBug/kuikly-holm/blob/master/docs/adr/0013-kmp-wgpu-primitives-under-holm.md)（跨端 wgpu 原语层）；本仓 [CHANGELOG](../CHANGELOG.md) · [guide](guide.md)

## 1. 目标

**业务侧按 WebGPU 心智模型自由组合 GPU 工作**，而不是只能调用本仓预置粗块。

落成标准：

1. Kotlin API **近 1:1** 映射 WebGPU 核心对象（命名偏 Kotlin；概念对齐 WebGPU IDL，而非死扣 wgpu-rs 每个 Rust 符号）。
2. 能力覆盖以 **WebGPU 核心对象模型**为准；平台扩展 / 冷门 optional feature 另表，用 `features` / `limits` 诚实暴露。
3. 现有粗块（Headless · FullscreenPass · ModelPass）**保留为 convenience**，不删除、不阻塞细 API。

非目标（除非另开 ADR 推翻）：

- 第二套非 wgpu 图形后端
- 官方特效 / 算子目录、场景图、游戏引擎、物理
- 库内 glTF / PNG 解析
- Day1 承诺「所有机型所有后端 100% 特性矩阵」
- 把 Holm / Kuikly Session 语义塞回本仓

## 2. 产品分层

```text
业务
 ├─ 细 API（主承诺 · Roadmap 主线）
 │    Device / Queue / Buffer / Texture / Sampler /
 │    ShaderModule / Pipeline / BindGroup /
 │    CommandEncoder / ComputePass / RenderPass / …
 └─ 粗块糖（已有 · 继续维护）
      Headless · FullscreenPass · ModelPass
           ↓
     kmp-wgpu / kmp-wgpu-surface（Kotlin）
           ↓
     kmp_wgpu_native（Rust + wgpu · 各端 ABI）
```

| 模块 | Roadmap 职责 |
|---|---|
| `kmp-wgpu` | 细 API 主战场（无窗口原语优先） |
| `kmp-wgpu-surface` | Surface / Present；粗块 Present 糖留在此 |
| `kmp-wgpu-native` | 真实现 + C / JNI / wasm-bindgen ABI |

**跨 FFI 约定：** 细 API 仍应批量化（一次 Kotlin 调用尽量对应一段可提交工作），避免逐 draw 碎 JNI 把热路径打穿；批量化 ≠ 只暴露三个大函数。

## 3. 版本映射

| 版本 | 切片 | 业务能做什么 | 备注 |
|---|---|---|---|
| **0.1.x** | 粗块首发 | Headless 回读 · FullscreenPass ·（Unreleased 起）ModelPass | **已发** Maven / Pod / ohpm / npm 以 CHANGELOG 为准 |
| **0.2** | **P0 + P1** | 自己管 Buffer；自拼 Compute 管线并回读 | 细 API 第一条可发版线 |
| **0.3** | **P2 + P3 子集** | 自拼 RenderPass / draw；基础纹理绑定 | ModelPass 降为糖之一 |
| **0.4** | **P3 收齐** | `copyBufferToTexture` + ops v4；Sample 主路径 B→T | ADR 0005；**不含** P4 |
| **0.5** | **P4 最小子集** | 细 Present：getCurrentTexture → encode → present；与糖可切换 | ADR 0006；完整 configure / depth 另波 |
| **0.6** | **P5 查询波** | `availableFeatures` / `limits` 可读；limits 超限诚实失败 | ADR 0007；不开 requiredFeatures |
| **0.6+** | **P5 扩展** | 按表开启 optional feature；冷门扩展 | 长期跟踪 WebGPU |

当前仓内 ModelPass displayMode / MSAA 等属 **Unreleased → 并入 0.2 前的粗块补完或随 0.2 发行说明**，不替代 P0/P1 细 API 主线。

## 4. 切片定义

### P0 · 地基（进 0.2）

- 真 `Device` / `Queue` 句柄（可与粗块共存策略见 §6）
- `Buffer`：创建 / 写入 / 销毁；必要的 usage 标志
- 统一错误面与生命周期（幂等 `destroy`、悬空句柄行为写死）
- 文档：线程模型（谁允许碰 GPU）

**验收：** 四端样例创建 Device → 建 Buffer → 写数据 → 销毁；失败路径不崩 native。

### P1 · Compute 自由（进 0.2）

- `ShaderModule`（WGSL）
- `ComputePipeline` + `BindGroup` / `BindGroupLayout`（该期所需子集）
- `CommandEncoder` → compute pass → `dispatch`
- map / 回读路径（可先同步或按端 Async，H5 必须 Async）

**验收：** 业务不调用 `computeReadback*`，仅用细 API 复现「乘 2」类样本；粗 Headless 回归仍绿。

### P2 · Render 自由（进 0.3）

- `RenderPipeline`（VS/FS 最小完备）
- `RenderPass` 编码 + `draw` / `drawIndexed`
- 与 Present 的衔接：能画到当前 swap / 离屏（本期至少一端完整、四端同水位优先）

**验收：** 不经 ModelPass，细 API 画出三角形 / 索引网格。

### P3 · 纹理完备（0.3 子集 → 0.4 收齐）

- `Texture` / `TextureView` / `Sampler`
- 上传、拷贝（0.3：`queue.writeTexture` + `copyTextureToBuffer`；**0.4 收齐**：`copyBufferToTexture`）
- 更完整的 bind 组合

**验收（0.3 子集）：** 离屏采样一张 RGBA 贴图并读回；错误 usage 有明确码（ADR 0004）。

**验收（0.4 收齐）：** Encoder `copyBufferToTexture` + ops v4；Sample 主路径 writeBuffer→B→T→采样→断言；`writeTexture` 次入口回归；故意失败（坏 `bytesPerRow` / 缺 `COPY_DST`）（ADR 0005）。本收齐波 **不要求** 画到屏。

### P4 · Surface 细控（进 0.5 · 最小子集）

- Surface 配置 / resize / present 与现有工厂 API 合流（本波 configure **仍仅宽高**）
- 业务可按 WebGPU 方式驱动 Present，而不只 `FullscreenPass.tick`

**验收（ADR 0006）：** `GpuSurface.getCurrentTexture` + Present 侧 encode/submit + `present`；宿主外泵；与 Fullscreen/Model **互斥可切换**；库内 Sample + Fullscreen 回归；粗块对外签名不回归；四端同水位（BLOCKED 诚实标注）。

### P5 · 能力矩阵（0.6 查询波 → 其后扩展）

- **0.6（ADR 0007）**：`availableFeatures`（adapter 快照）+ `features`（enabled，本波空）+ `limits`（Device 夹紧后）；缺 **limits** → 创建期诚实失败；Feature 精选短表
- 可选扩展 / `requestDevice(requiredFeatures)` 按表立项，不默认「全开」（0.6+）

## 5. 每期统一门禁（四端同一水位）

1. **Kotlin 样例**覆盖该期新增公开 API（放 `sample/` 或 Demo 约定路径）。
2. **故意失败**有稳定错误码/文案，不静默、不进程崩。
3. **粗块回归**：ComputeReadback · FullscreenPass · ModelPass（若该 tag 含 Model）仍可用。
4. **运行时诚实**：`WgpuRuntime.isAvailable()` / `blockedMessage()` / Present 侧 `backendId()` 行为不退化。
5. **Native 重编**：改 Rust 须跑齐 `kmp-wgpu-native/build-*.sh`（及 wasm 脚本），产物路径与 CONTRIBUTING 一致。
6. **文档**：`docs/guide.md` 增细 API 节；本 Roadmap 勾进度；CHANGELOG 写清版本。

不按「先 Android 一年再 iOS」切主线；若某端暂时 BLOCKED，须在该期说明里显式标出，不得假装已交付。

## 6. 与粗块的关系（已定案 · ADR 0001）

| 规则 | 说明 |
|---|---|
| 分表 | 细 API `Device` 与 Present `SurfaceDevice` **分表到底**（审讯 Q1=a） |
| 命名 | 细 API 独占 `Device`；Present → `SurfaceDevice`；Headless 粗块 → `ComputeReadback`；**硬破改**无 Deprecated（Q2/Q3/Q5/Q7） |
| 线程 | 细 API **单线程亲和**（创建线程唯一可调）（Q4=a） |
| 定位 | 粗块 = 糖；新能力优先落细 API |
| 版本 | 0.2 本期先 **P0**（文档+改名+Buffer）；P1 另期（Q6=a） |
| P1 定案 | 近 WebGPU 多步；显式 BGL；copy+map；糖改接细 API；Encoder Kotlin 批提交（ADR 0002） |
| P2 定案 | 离屏 RT only（不接 Present）；最小 Texture/View + copyTextureToBuffer；无 depth；ops **v2 唯一**；双 format + Clear/Load；Present 粗块不动（ADR 0003） |
| P3 定案 | 离屏采样子集；`SamplerDescriptor` 近完整；`TextureDescriptor`+mip；`queue.write*`；嵌套 BGL+visibility；`TexelCopy*`；无 Present / 无 copyBufferToTexture / 无 generateMipmap（ADR 0004） |
| 0.4 定案 | **仅 P3 收齐**：`CommandEncoder.copyBufferToTexture`；ops **v4**；Sample 主路径 B→T；硬非目标含 Present/T→T/mip/新格式；**P4 → 0.5**（ADR 0005） |
| 0.5 定案 | **P4 最小细 Present**：挂 `SurfaceDevice`/`GpuSurface`；宿主四步帧；与糖互斥；公开面主落 `kmp-wgpu-surface`；configure 仅宽高；**ADR 0006** |
| 0.6 定案 | **P5 查询波**：`availableFeatures`+`limits`+占位 `features`；Device∪SurfaceDevice；limits 超限文案；不开 feature；**ADR 0007** |

## 7. 建议分支与文档节奏

| 动作 | 说明 |
|---|---|
| 文档 | 本文件为 SoT；进度变更先改这里再改代码预期 |
| 实现分支 | `feat/wgpu-primitives-0.2`（P0+P1）→ 合 main 发 0.2；其后 `…-0.3` 等 |
| ADR | 若推翻「近 WebGPU IDL」或「粗块永久保留」，须另写 ADR，并回链本文 |
| 发版 | 细 API 首发建议 **0.2.0**；渠道表沿用 CHANGELOG 格式 |

## 8. 进度板（勾选）

- [x] 0.1.x 粗块首发（Headless + Fullscreen；渠道见 CHANGELOG）
- [ ] ModelPass / displayMode 等 Unreleased 粗块收束进发行说明
- [x] 0.2 · P0 地基（命名整改 + Device/Buffer · `feat/wgpu-primitives-0.2`）
- [x] 0.2 · P1 Compute 自由（`feat/wgpu-primitives-0.2-p1` · ADR 0002）
- [x] 0.3 · P2 Render 自由（`feat/wgpu-primitives-0.3-p2` · ADR 0003）
- [x] 0.3 · P3 纹理子集（`feat/wgpu-primitives-0.3-p3` · ADR 0004）
- [x] 0.4 · P3 收齐（`feat/wgpu-primitives-0.4` · ADR 0005）
- [x] 0.5 · P4 最小细 Present（`feat/wgpu-primitives-0.5` · ADR 0006；实现已合入）
- [x] 0.6 · P5 查询波（`feat/wgpu-primitives-0.6` · ADR 0007）
- [ ] 0.6+ · P5 扩展（按表开启 feature）

---

修订记录：

| 日期 | 变更 |
|---|---|
| 2026-12-13 | 初稿：目标、分层、0.2–0.5 切片与门禁 |
| 2026-12-13 | 审讯定案回写 §6；P0 开工（ADR 0001） |
| 2026-12-13 | P1 审讯定案（ADR 0002）；`feat/wgpu-primitives-0.2-p1` |
| 2026-12-14 | P2 审讯定案（ADR 0003）；`feat/wgpu-primitives-0.3-p2` |
| 2026-12-14 | P3 审讯定案（ADR 0004）；`feat/wgpu-primitives-0.3-p3` |
| 2026-12-14 | 0.4 审讯定案（ADR 0005）：仅 P3 收齐；P4 → 0.5；`feat/wgpu-primitives-0.4` |
| 2026-12-15 | 0.5 审讯定案（ADR 0006）：P4 最小细 Present；`feat/wgpu-primitives-0.5` |
| 2026-12-17 | 0.6 审讯定案（ADR 0007）：P5 查询 + limits 诚实失败；`feat/wgpu-primitives-0.6` |
