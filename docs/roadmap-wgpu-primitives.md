# kmp-wgpu · 原语完整化版本 Roadmap

- Status: Active
- Date: 2026-12-31
- Tip / 发行: **0.6.1** 已发（ADR 0008）；**tip 0.8** Engine-HDR Wave A（ADR 0010；含 0.7 substrate）；0.7/0.8 **渠道包未发**
- Relates: 上层引擎 `~/Studio/kmp/kmp-scene-3d`；Holm [ADR 0013](https://github.com/SoFarNoBug/kuikly-holm/blob/master/docs/adr/0013-kmp-wgpu-primitives-under-holm.md)（Holm 产品线冻结归档）；本仓 [CHANGELOG](../CHANGELOG.md) · [guide](guide.md) · [adr/](adr/) · [device-check-list-0.8](device-check-list-0.8.md)

## 1. 目标

**业务侧按 WebGPU 心智模型自由组合 GPU 工作**，粗块仅为糖。

落成标准：

1. Kotlin API **近 1:1** 映射 WebGPU 核心对象（命名偏 Kotlin；概念对齐 IDL）。
2. 能力以 **WebGPU 核心对象模型**为准；optional feature 用 `features` / `limits` 诚实暴露。
3. 粗块（`ComputeReadback` · `FullscreenPass` · `ModelPass`）**保留为 convenience**，不删除、不阻塞细 API。

非目标（除非另开 ADR 推翻）：

- 第二套非 wgpu 图形后端
- 官方特效 / 算子目录、场景图、游戏引擎、物理
- 库内 glTF / PNG 解析
- Day1「所有机型所有后端 100% 特性矩阵」
- 把 Holm / Kuikly Session 语义塞回本仓

## 2. 产品分层

```text
业务
 ├─ 细 API（主承诺）
 │    Device / Queue / Buffer / Texture / Sampler /
 │    ShaderModule / Pipeline / BindGroup /
 │    CommandEncoder / ComputePass / RenderPass /
 │    细 Present / availableFeatures / limits …
 └─ 粗块糖
      ComputeReadback · FullscreenPass · ModelPass
           ↓
     kmp-wgpu / kmp-wgpu-surface
           ↓
     kmp_wgpu_native（Rust + wgpu · 各端 ABI）
```

| 模块 | 职责 |
|---|---|
| `kmp-wgpu` | 细 API 主战场（无窗口） |
| `kmp-wgpu-surface` | Surface / Present；粗块 Present 糖 |
| `kmp-wgpu-native` | 真实现 + C / JNI / wasm-bindgen |

跨 FFI：细 API 批量化（一次 Kotlin 调用尽量对应一段可提交工作），避免逐 draw 碎 JNI。

## 3. 版本映射

| 版本 | 切片 | 业务能做什么 | 渠道 |
|---|---|---|---|
| **0.1.x** | 粗块首发 | ComputeReadback · FullscreenPass | **已发**（历史） |
| **0.2** | **P0 + P1** | Buffer；自拼 Compute 并回读 | 随 **0.6.1** 渠道包 |
| **0.3** | **P2 + P3 子集** | 离屏 Render；基础纹理绑定 | 随 **0.6.1** |
| **0.4** | **P3 收齐** | `copyBufferToTexture` + ops v4 | 随 **0.6.1** |
| **0.5** | **P4 最小** | 细 Present；与糖互斥可切换 | 随 **0.6.1** |
| **0.6** | **P5 查询** | `availableFeatures` / `limits`；超限诚实失败 | 随 **0.6.1** |
| **0.6.1** | **P5 扩展** | 按表开启 `requiredFeatures`；缺则 create 失败 | **渠道包**（ADR 0008） |
| **0.7** | **Engine substrate** | depth；Instance + instanced draw；无糖多 draw；IDL 账本骨架 | tip 已实现（ADR 0009）；渠道待发 |
| **0.8** | **Engine-HDR** | RGBA16F / DEPTH32 / RG11B10；T→T；cube/array；mip blit；Query；`surfaceBackendId` | 已完成（ADR 0010 · Wave A）；旧 API 暂留兼容 |
| **0.9** | **WebGPU 1.0 IDL 对齐** | 固定 IDL 快照 + 生成器；`com.jlj.kmp.wgpu.idl` 全量对象/管线/Pass/Query/错误模型；原生 `GPUCanvasContext`；回调调度器；ABI 4 | **当前分支**（ADR 0011）；旧 API 硬破清理 / scene-3d 迁移 / H5 IDL 运行时待收尾 |

ModelPass（网格 + 贴图/MR）随 **0.6.1** 写入发行说明与四端渠道；**0.7 起**新引擎主路径推荐 `kmp-scene-3d`，糖保留兼容。

## 4. 切片定义（摘要）

| 切片 | 要点 | ADR |
|---|---|---|
| P0 | `Device`/`Buffer`；命名分表；单线程亲和 | [0001](adr/0001-primitives-naming-and-device-split.md) |
| P1 | Compute 管线 + Encoder 批提交；糖改接细 API | [0002](adr/0002-compute-fine-api-and-sugar-rebase.md) |
| P2 | 离屏 Render；ops v2；无 depth | [0003](adr/0003-render-offscreen-fine-api.md) |
| P3 | Sampler / writeTexture / 嵌套 BGL；ops v3 | [0004](adr/0004-texture-sample-fine-api.md) |
| 0.4 | `copyBufferToTexture`；ops **v4 唯一** | [0005](adr/0005-p3-complete-copy-buffer-to-texture.md) |
| 0.5 | 细 Present；configure 仅宽高；与糖互斥 | [0006](adr/0006-p4-minimal-fine-present.md) |
| 0.6 | caps 查询；limits 超限失败；不开 feature | [0007](adr/0007-p5-features-limits-query.md) |
| 0.6.1 | 按表开启 `requiredFeatures`；糖不透传；删无参 create | [0008](adr/0008-p5-required-features-enable.md) |
| 0.7 | Engine substrate：depth；Instance；IDL 账本骨架 | [0009](adr/0009-engine-substrate-0.7.md) |
| 0.8 | Engine-HDR：HDR 格式；T→T；cube/array；mip blit | [0010](adr/0010-engine-hdr-0.8.md) |
| 0.9 | WebGPU 1.0 IDL 全量对齐：IDL 生成 + 统一 GPUDevice + Canvas + 全量 Feature/Limits | [0011](adr/0011-webgpu-idl-alignment-0.9.md) |

## 5. 每期统一门禁（四端同一水位）

1. Kotlin 样例覆盖该期新增公开 API（`sample/`）。
2. 故意失败有稳定错误文案，不静默、不进程崩。
3. 粗块回归：ComputeReadback · FullscreenPass · ModelPass。
4. 运行时诚实：`WgpuRuntime` / `backendId()` 不退化。
5. 改 Rust 须跑齐 `kmp-wgpu-native/build-*.sh`。
6. 文档：guide · 本 Roadmap · CHANGELOG。

某端暂时 BLOCKED 须显式标注，不得假装已交付。

## 6. 与粗块的关系（定案摘要）

| 规则 | 说明 |
|---|---|
| 分表 | 细 API `Device` 与 Present `SurfaceDevice` **分表到底** |
| 命名 | `Device` 独占细 API；Present → `SurfaceDevice`；粗块 → `ComputeReadback`；硬破改无 Deprecated |
| 线程 | 细 API **单线程亲和** |
| 定位 | 粗块 = 糖；新能力优先落细 API |
| ops | tip Encoder **ops version=6 唯一**（0.8）；渠道 0.6.1 仍为 v4 |
| 0.6.1 | 细 API / Present 低层必传 `requiredFeatures`；糖内部 `emptySet()`；成功 `features.containsAll(required)` |
| Android Present | tip：**先 Vulkan，失败再 GL**（分后端单独尝试；勿 `VULKAN\|GL` 联合枚举） |

## 7. 进度板

- [x] 0.1.x 粗块首发（渠道见 CHANGELOG）
- [x] ModelPass（随 0.6.1 发行说明）
- [x] 0.2 · P0 + P1
- [x] 0.3 · P2 + P3 子集
- [x] 0.4 · P3 收齐
- [x] 0.5 · P4 最小细 Present
- [x] 0.6 · P5 查询波
- [x] 0.6.1 · P5 扩展（按表开启 `requiredFeatures` · ADR 0008）
- [x] 细 API 线渠道包 **0.6.1**（Maven / Pod git+tag / ohpm / npm）
- [x] 0.7 · Engine substrate（depth · Instance · ADR 0009）— tip 已实现
- [x] 0.7 · `docs/idl-coverage.md` 骨架
- [ ] 0.7 · 渠道包（可并入 0.8 发车；须重编 native + Maven/npm/ohpm/Pod）
- [x] 0.8 · Engine-HDR Wave 0 + Wave A 接线（ADR 0010）— **当前 tip**
- [x] 0.8 · Android Present 分后端：先 Vulkan 再 GL；`SurfaceDevice.backendId`
- [ ] 0.8 · 渠道包（Maven / tag / npm / ohpm / Pod）
- [x] 0.9 · IDL 快照 + 生成器 + 覆盖账本（ADR 0011）
- [x] 0.9 · Rust TLV 运行时（全量对象/管线/Pass/Query/错误模型/Bundle/Canvas）+ 宿主测试
- [x] 0.9 · Kotlin `com.jlj.kmp.wgpu.idl` 公开面 + 四端桥（H5 诚实报错）+ 回调调度器 + 样例
- [x] 0.9 · 原生 Canvas 接线（Android/iOS/Ohos）
- [ ] 0.9 · 旧 0.8 API 硬破清理与 `kmp-wgpu-surface` 重划
- [ ] 0.9 · `kmp-scene-3d` 迁移
- [ ] 0.9 · H5 IDL wasm 运行时
- [ ] 0.9 · 四端真机/浏览器门禁留档、渠道包（验收后另行确认）

---

修订记录：

| 日期 | 变更 |
|---|---|
| 2026-12-13 | 初稿 → 审讯定案；P0–P1 开工 |
| 2026-12-14 | P2 / P3 / 0.4 定案 |
| 2026-12-15 | 0.5 定案 |
| 2026-12-17 | 0.6 定案 |
| 2026-12-19 | 清旧叙事：Headless→ComputeReadback；进度对齐 tip 0.6；渠道与 tip 分离写清 |
| 2026-12-19 | 0.6.1 审讯定案（ADR 0008）：必传 `requiredFeatures`；糖不透传 |
| 2026-12-28 | 0.7 Engine substrate 审讯定案（ADR 0009）；上层引擎另仓 kmp-scene-3d |
| 2026-12-30 | 0.8 Engine-HDR Wave 0（ADR 0010）：HDR 格式 · T→T · cube/array · mip blit |
| 2026-12-31 | tip 抬到 **0.8** Wave A；文档全量对齐；Android Present 顺序定为先 Vulkan 再 GL |
