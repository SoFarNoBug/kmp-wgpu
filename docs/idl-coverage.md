# WebGPU IDL 覆盖率账本（骨架）

- Status: Skeleton（随 tip **0.8** / ADR 0010 更新；源自 ADR 0009）
- 口径：相对 **WebGPU 1.0 核心 IDL** 对象/方法；✅ 可用 · 🟡 子集 · ❌ 未暴露
- **本波不宣称 ~95%**；生成绑定另波

| IDL / 概念 | 状态 | 备注 |
|---|---|---|
| GPUAdapter（真生命周期） | ❌ | 壳/工厂内隐式 |
| GPUDevice | 🟡 | 离屏 `Device`；与 Present `SurfaceDevice` 分表 |
| GPUQueue | 🟡 | `writeBuffer` / `writeTexture` / `submit` |
| GPUBuffer | ✅ | |
| GPUTexture | 🟡 | RGBA8 两档 + **DEPTH24_PLUS（0.7）** + **RGBA16F / DEPTH32 / RG11B10（0.8）**；cube / 2D-array（`createTextureEx`） |
| GPUTextureView | 🟡 | mip + **0.8** array/cube `createTextureViewEx` |
| GPUSampler | 🟡 | 含 compare；BGL `COMPARISON`（0.8） |
| GPUShaderModule | 🟡 | WGSL |
| GPUBindGroupLayout / BindGroup | 🟡 | `CUBE` / `D2_ARRAY` / DEPTH sample type（0.8） |
| GPUPipelineLayout | 🟡 | |
| GPUComputePipeline | 🟡 | |
| GPURenderPipeline | 🟡 | depthStencil（0.7）；HDR 色 + DEPTH32（0.8）；无 MSAA/多 target |
| GPUCommandEncoder | 🟡 | ops **v6**；B→T / T→B / B→B / **T→T** / **writeTimestamp**；`generateMipmap` 糖 |
| GPURenderPassEncoder | 🟡 | color + 可选 depth；无 stencil 本波 |
| GPUComputePassEncoder | 🟡 | |
| Vertex step mode Instance | ✅ | **0.7** |
| drawIndirect / multiDraw | ❌ | |
| copyTextureToTexture | ✅ | **0.8** |
| generateMipmap | 🟡 | **0.8** 半尺寸 1:1 blit（非滤波） |
| storage texture | ❌ | |
| GPUCanvasContext / 完整 configure | 🟡 | Present configure 仅宽高；细 Present 有 |
| features / limits | 🟡 | 精选短表 + `requiredFeatures` |
| optionalFeatures / requiredLimits | ❌ | |
| QuerySet | 🟡 | **0.8** create / resolve / writeTimestamp；缺 feature 诚实失败 |
| RenderBundle | ❌ | |
| 错误码枚举 | ❌ | 文案字符串 |

修订：2026-12-28 初稿随 0.7；**2026-12-31** 对齐 tip 0.8（T→T / HDR / Query / mip blit）。
