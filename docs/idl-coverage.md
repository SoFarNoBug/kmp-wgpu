# WebGPU IDL 覆盖率账本（骨架）

- Status: Skeleton（ADR 0009 · 0.7）
- 口径：相对 **WebGPU 1.0 核心 IDL** 对象/方法；✅ 可用 · 🟡 子集 · ❌ 未暴露
- **本波不宣称 ~95%**；生成绑定另波

| IDL / 概念 | 状态 | 备注 |
|---|---|---|
| GPUAdapter（真生命周期） | ❌ | 壳/工厂内隐式 |
| GPUDevice | 🟡 | 离屏 `Device`；与 Present `SurfaceDevice` 分表 |
| GPUQueue | 🟡 | `writeBuffer` / `writeTexture` / `submit` |
| GPUBuffer | ✅ | |
| GPUTexture | 🟡 | RGBA8 两档 + **DEPTH24_PLUS（0.7）** |
| GPUTextureView | 🟡 | |
| GPUSampler | 🟡 | |
| GPUShaderModule | 🟡 | WGSL |
| GPUBindGroupLayout / BindGroup | 🟡 | |
| GPUPipelineLayout | 🟡 | |
| GPUComputePipeline | 🟡 | |
| GPURenderPipeline | 🟡 | **depthStencil（0.7）**；无 MSAA/多 target |
| GPUCommandEncoder | 🟡 | ops **v5**；含 B→T / T→B / B→B |
| GPURenderPassEncoder | 🟡 | color + **可选 depth（0.7）**；无 stencil 本波 |
| GPUComputePassEncoder | 🟡 | |
| Vertex step mode Instance | ✅ | **0.7** |
| drawIndirect / multiDraw | ❌ | |
| copyTextureToTexture | ❌ | |
| storage texture | ❌ | |
| GPUCanvasContext / 完整 configure | 🟡 | Present configure 仅宽高；细 Present 有 |
| features / limits | 🟡 | 精选短表 + `requiredFeatures` |
| optionalFeatures / requiredLimits | ❌ | |
| QuerySet / RenderBundle | ❌ | |
| 错误码枚举 | ❌ | 文案字符串 |

修订：2026-12-28 初稿随 0.7 Engine substrate。
