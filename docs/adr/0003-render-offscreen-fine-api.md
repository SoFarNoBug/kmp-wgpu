# P2 离屏 Render 细 API 与 ops v2

0.3 P2：细 API 在无窗口 `Device` 上自拼 `RenderPipeline` / `RenderPass`（`draw` / `drawIndexed`），画到最小离屏 `Texture`/`TextureView`，经 `copyTextureToBuffer` + `mapRead` 验收。不接 Present swap（留给 P4）。`CommandEncoder` 命令包升为 **version=2 唯一**，删除 v1 解析。Color 支持 `RGBA8Unorm` 与 `RGBA8UnormSrgb`；`loadOp` 为 Clear 或 Load；无 depth/stencil。无 Sampler / 无通用 `writeTexture`（P3）。

**Status:** accepted

## Considered Options

- P2 即接 Present swap → 拒绝：破坏 ADR 0001 分表，并提前吞掉 P4。
- ops 长期双认 v1+v2 → 拒绝：与「过时及时清理」冲突；Kotlin 全量改发 v2 后删 v1。
- 黑盒 `OffscreenColorTarget` 不公开 Texture → 拒绝：偏离近 WebGPU 心智。
- P2 一次做齐 Sampler + 上传 → 拒绝：属 P3；增大四端矩阵。

## Consequences

- 样例以离屏索引三角 + 中心像素近似断言为主路径（`RGBA8Unorm` + Clear）。
- Native / 四端须同步 ABI：Texture、TextureView、RenderPipeline、扩展 submit_ops。
- Present 粗块（Fullscreen / ModelPass）本期内不改接。
- 改 Rust 后须重编各端产物；iOS / Ohos 可他机重编。
