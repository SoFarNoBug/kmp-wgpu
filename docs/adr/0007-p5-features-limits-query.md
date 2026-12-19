# 0.6 · P5 能力矩阵：features / limits 查询 + limits 诚实失败

在 **细 API 已齐 P0–P4** 之上，让业务能按机型**看见能力并降级**。本波为 **查询 + limits 超限诚实失败**：

- `availableFeatures`：创建时 **adapter 快照**（机器支持的精选 optional feature）
- `features`：本 Device **已启用**（本波因 `required_features: empty()` 恒空/近空；占位对齐未来 requestDevice）
- `limits`：**Device 夹紧后**的精选上限（与超限失败对齐）
- 挂载：`Device` 与 `SurfaceDevice` **同一套形状**（ADR 0001 分表不混句柄）

**Status:** accepted（审讯定案）

**Branch:** `feat/wgpu-primitives-0.6`

## Considered Options

- 本波同时做 `requestDevice(requiredFeatures)` / 开启 optional feature → 拒绝：审讯 Q1=a；扩展按表另波。
- 只暴露 Device `features`（enabled）→ 拒绝：本波恒空，无法驱动降级（Q2）。
- 本波引入真 `Adapter` 生命周期 → 拒绝：目标可用 Session 内缓存适配器快照达到（Q2=a）；Adapter 壳仍占位。
- 只挂离屏 `Device`、Present 不查 → 拒绝：两条主路径都要降级（Q3=a）。
- 人为造 feature 门闩 API 演示缺 feature 失败 → 拒绝：产品噪音；诚实失败主攻 limits（Q4=a）。
- limits 查 adapter 原始上限 → 拒绝：与夹紧后 Device / 超限失败不对齐（Q5=a）。
- features 用原始字符串集合或全量 wgpu Features → 拒绝：无稳定契约 / 过重（Q6=a）。
- 对齐 WebGPU `GPUSupportedLimits` 全字段 → 拒绝：本波无调用方（Q7=a）。
- 公开面直接叫 `features` 却表示「机器支持」→ 拒绝：与 IDL / 已启用语义冲突（Q8=c 拒绝）。
- 新增错误码枚举 → 拒绝：本波沿用稳定文案 + 现有抛错路径（Q10=a）。

## Consequences

- **公开面**：`Feature` 精选枚举；`SupportedLimits` 精选字段；`Device` / `SurfaceDevice`：`availableFeatures` / `hasFeature` / `features` / `limits`。
- **Feature 短表（起步）**：`TextureCompressionBc` / `Etc2` / `Astc`、`Float32Filterable`、`Depth32FloatStencil8`、`Rg11B10UfloatRenderable`（近 WebGPU 名；映射不到则 `hasFeature=false`）。
- **limits 精选**：至少 `maxTextureDimension2D`、`maxBufferSize`；另含 `maxBindGroups`、`maxComputeWorkgroupsPerDimension`（可再小幅增补同波字段，须进 guide）。
- **超限**：`createBuffer` / `createTexture` 预检；文案稳定含 `limits exceeded` + limit 名 + `requested=` / `limit=`；经现有 `IllegalStateException` / `lastGpuError`。
- **Sample**：`DeviceCapsSample`（查询冒烟 + 故意超纹理边长 / Buffer 大小）。
- **文档**：roadmap 0.6 = P5 查询波；CONTEXT / guide / CHANGELOG；0006 文末指针本 ADR。
- **非目标（硬）**：`requestDevice` / 开启 feature、真 Adapter 生命周期、全量 limits、错误码枚举、新 GPU ops、Present configure 字典、并表 Device∪SurfaceDevice、渠道宣称已发 0.6（实现合入前）。
- Native / 四端须同步查询 ABI + 超限预检；四端 `build-*.sh` 均须可编通后再入库 / 联调。

**Forward:** 按表开启 `requiredFeatures` 见 [ADR 0008](0008-p5-required-features-enable.md)（0.6.1）。
