# 0.6.1 · P5 扩展：按表开启 `requiredFeatures`

在 **ADR 0007 查询波**之上，让业务在创建细 API `Device` / Present `GpuSurface` 时按精选 `Feature` 表 **真正启用** optional 能力：`requiredFeatures` 写入 wgpu `required_features`；成功后 `features`（enabled）至少包含全部 required；缺则 **create 失败**。版本标签 **0.6.1**。糖不透传；本波只做开启契约，不新开「用上」GPU 路径。

**Status:** accepted（审讯定案；实现另开）

**Branch:** `feat/wgpu-primitives-0.6-p5-ext`

## Considered Options

- 引入完整 `DeviceDescriptor` / 另名 `requestDevice` → 拒绝：本波只需 feature 表；无参已废，带 `Set` 足够（审讯 Q1=a，Q7=b）。
- 缺 feature 时静默丢掉仍创建成功 → 拒绝：违背诚实失败（Q2=a）。
- 本波同时做 `optionalFeatures` → 拒绝：范围翻倍（Q2 / Q11）。
- 糖（ComputeReadback / Fullscreen / Model）透传 `requiredFeatures` → 拒绝：新能力优先细 API（Q3=a，Q9=a）。
- 开启成功后本波必交付压缩 `TextureFormat` 等「用上」路径 → 拒绝：与「按表开启」解耦（Q4=a）。
- 只允许短表子集可 request，或本波扩枚举 → 拒绝：对齐 0007 六项短表；不扩表（Q5=a）。
- 失败 Sample 写死某一 Feature / 引入伪 Feature → 拒绝：可移植挑缺失项；全有则 SKIP（Q6=a）。
- 保留无参 `createDevice()` 或 Deprecated → 拒绝：硬破改为必传 `Set`（可 `emptySet()`）（Q7=b）。
- 版本标 0.7 或继续「0.6+」叙事 → 拒绝：定 **0.6.1**（Q8=c）。
- 成功后要求 `features` 与 required 全等 → 拒绝：`containsAll` 即可，避免四端多开 flaky（Q10=a）。

## Consequences

- **公开面**：`createDevice(requiredFeatures: Set<Feature>)` / `createDeviceAsync(…, requiredFeatures)`；Present 低层 `*Surfaces.create(…, requiredFeatures)` 对称。无参 create **删除**。
- **糖**：`createFullscreenPass` / `createModelPass` / `createComputeReadback` **签名不变**；内部传 `emptySet()`。
- **Feature 表**：现有六项均可 request（`TextureCompressionBc` / `Etc2` / `Astc`、`Float32Filterable`、`Depth32FloatStencil8`、`Rg11B10UfloatRenderable`）。
- **成功**：`device.features.containsAll(required)`（Present 同形）。
- **失败**：required 有一项不被支持 → create `null` / `Result.failure`；文案含 feature 名。
- **Sample**：成功 = 从 `availableFeatures` 挑一项开启并断言 containsAll；失败 = 挑不在 available 的项 request；若六项全有 → SKIP（不算红）。探测可用 `createDevice(emptySet())`。
- **非目标（硬）**：`optionalFeatures`、真 Adapter 生命周期、新 `TextureFormat` / 用上路径、改糖签名、`requiredLimits`、完整 configure、渠道宣称已发 0.6.1。
- **文档**：roadmap 0.6.1；CONTEXT `features` 不再写「恒空」；guide / CHANGELOG 实现时同步；0007 前向指针本 ADR。
- Native：Device + Present Session 创建路径接受 feature 位旗；糖路径仍 empty。四端 `build-*.sh` 可编通后再联调。

**Back:** 查询波 [ADR 0007](0007-p5-features-limits-query.md)。
