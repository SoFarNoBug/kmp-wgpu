# 0.5 · P4 最小细 Present（Surface 细控子集）

在 **ADR 0001 分表** 之上，让业务按近 WebGPU 心智驱动 Present，而不只 `FullscreenPass.tick`。本波为 **P4 最小可切换子集**：在 Present 表（`SurfaceDevice` / `GpuSurface`）上暴露 `getCurrentTexture`（近 IDL 帧纹理）→ Present 侧 encode/submit → `present`；`SurfaceConfiguration` **仍仅宽高**；format/alpha 等由库按 caps 选择，业务可读当前 format。宿主外泵；与 Fullscreen/Model **互斥**。公开面主落 **`kmp-wgpu-surface`**。四端同水位；某端 BLOCKED 须文档诚实标出。粗块糖对外签名不动。

**Status:** accepted（审讯定案；实现另开）

**Branch:** `feat/wgpu-primitives-0.5`

## Considered Options

- 一次做齐完整 `GPUCanvasConfiguration` / depth / MSAA swap → 拒绝：超出最小可切换；caps 四端差异过大。
- 从 `SurfaceDevice` 借出/派生离屏 `Device`（并表心智）→ 拒绝：弱化 ADR 0001 分表，事后难拆。
- 新建第三壳 `PresentDevice` → 拒绝：多一词无收益。
- 库内 vsync 泵或只改 `FullscreenPass.tick` 内部注入 → 拒绝：偏离「宿主外泵」与「不只 tick」验收。
- 同帧混用细 Present + Fullscreen/Model → 拒绝：swap 整回合语义；验收只需可切换。
- `getCurrentTexture` 只回 `TextureView` 或裸 Long → 拒绝：偏离 IDL，事后补 Texture 面更贵。
- 必须可点 Demo 切换页 / 无 Sample → 拒绝：与既有 `*Sample` 门禁不一致；UI 壳拖垮四端。
- 细 Present 全塞 core `SurfaceDevice` 或新建第三 Maven 模块 → 拒绝：违背 roadmap「surface = Present」分层。
- 修订 ADR 0001 正文扩写 P4 → 拒绝：0001 已按分表验收；本 ADR 独立，0001 仅前向指针。

## Consequences

- **公开面（surface）**：`GpuSurface.getCurrentTexture` / `present` / 可读当前 format；Present 侧 encoder/submit 经 surface 扩展或包装露出；core 仅必要平台钩子与共享类型。
- **帧循环**：宿主外泵；每帧 getCurrentTexture → encode → submit → present。
- **互斥**：同一 **Fullscreen** Session 同时只许细 Present **或** Fullscreen 糖；双开明确失败；切换先 `reset_drive_mode`→Idle。`ModelPass` 为分表 Session（ADR 0001），不共享本 drive_mode。
- **Sample**：库内细 Present 冒烟（清屏/小三角上屏）+ Fullscreen 回归入口；`sample/README` 说明切换。
- **非目标（硬）**：完整 configure 字典、depth/stencil 上屏、MSAA swap、改 Fullscreen/Model 对外签名、合并 Device∪SurfaceDevice、P5 features/limits、T→T / generateMipmap、Holm/Kuikly Session 语义。
- **文档**：roadmap 勾 0.5 定案；guide / CONTEXT / CHANGELOG 短同步；0001 文末指针本 ADR。
- Native / 四端须同步 getCurrentTexture + present 细路径；实现合入前不宣称渠道已发 0.5。

**Forward:** P5 features/limits 查询见 [ADR 0007](0007-p5-features-limits-query.md)（0.6）。
