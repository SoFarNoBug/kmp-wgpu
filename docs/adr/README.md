# ADR 索引 · kmp-wgpu

切片决策记录。进度 SoT：[roadmap-wgpu-primitives.md](../roadmap-wgpu-primitives.md)。

| ADR | 主题 | 版本切片 |
|---|---|---|
| [0001](0001-primitives-naming-and-device-split.md) | 命名分表 · Device / SurfaceDevice / ComputeReadback | 0.2 P0 |
| [0002](0002-compute-fine-api-and-sugar-rebase.md) | Compute 细 API · 糖改接细 API | 0.2 P1 |
| [0003](0003-render-offscreen-fine-api.md) | 离屏 Render | 0.3 P2 |
| [0004](0004-texture-sample-fine-api.md) | 纹理采样子集 | 0.3 P3 |
| [0005](0005-p3-complete-copy-buffer-to-texture.md) | `copyBufferToTexture` · ops v4 | 0.4 |
| [0006](0006-p4-minimal-fine-present.md) | 最小细 Present | 0.5 |
| [0007](0007-p5-features-limits-query.md) | features / limits 查询 | 0.6 |
| [0008](0008-p5-required-features-enable.md) | 按表开启 `requiredFeatures` | **0.6.1** |
| [0009](0009-engine-substrate-0.7.md) | Engine substrate（depth · Instance） | **0.7** |
| [0010](0010-engine-hdr-0.8.md) | Engine-HDR（RGBA16F · T→T · cube/array · Query · mip blit） | 0.8 |
| [0011](0011-webgpu-idl-alignment-0.9.md) | WebGPU 1.0 IDL 全量对齐（单一 Device · ops v7/ABI 4 · IDL 生成） | 0.9（部分被 0012 取代） |
| [0012](0012-api-surface-consolidation-and-ai-friendly-0.9.md) | 公开面收口（包名回迁 · 仅 suspend · surface 重划）· AI 友好改造 | **0.9** |

ADR 正文是历史定案，**不要**为叙事刷新而改写已接受结论；产品现状以 README / guide / CHANGELOG / Roadmap 为准。
