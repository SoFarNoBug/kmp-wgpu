# P3 纹理采样细 API（近 WebGPU IDL 子集）

0.3 P3：细 API 补齐 `Sampler`、`queue.writeTexture`、采样用 BindGroup（`TextureView` + `Sampler`），在离屏 `RenderPass` 中 `textureSample` 画贴图并读回验收。公开面形状对齐 WebGPU IDL；值域子集（format 仍仅 RGBA8 两档；仅 Fragment 采样）。不接 Present（P4）；无 `copyBufferToTexture` / storage texture / Compute 采样 / `generateMipmap` / dynamic offset 真启用。`writeBuffer`/`writeTexture` 归 `Queue`；`createTexture` 改 `TextureDescriptor`（含 `mipLevelCount`）；BGL 嵌套 layout + 必填 `visibility`；copy 改 `TexelCopy*` 形。

**Status:** accepted

## Considered Options

- 整层专用 `writeTexture` → 拒绝：偏离 `queue.writeTexture` 矩形语义，事后破改贵。
- 单 binding 合并 view+sampler → 拒绝：偏离 IDL 分槽。
- 继续挂 `Device.writeBuffer`/`writeTexture` → 拒绝：与 WebGPU Queue 归属不一致；P3 已破 BGL，顺手归位。
- 本期同时做 `copyBufferToTexture` → 拒绝：属 0.4 纹理拷贝收齐；本期最小上传只用 `writeTexture`。
- P3 接 Present swap → 拒绝：破坏 ADR 0001 分表，提前吞 P4。
- Sampler 仅无参默认 → 拒绝（审讯选近完整 descriptor）；纹理仍可单层验收，mip 链可建可写。

## Consequences

- 破改：BGL/BG 编码、`createTexture` 签名、`copy*To*` 参数、`Device.writeBuffer` 删除。
- 样例：色块贴图离屏采样 + 像素断言；故意失败（缺 `TEXTURE_BINDING` / 坏 format）。
- Native / 四端须同步：sampler、write_texture、mip create/view、嵌套 BGL、扩展 copy ops。
- Encoder 命令包升为 **ops version=3**（扩展 `copyTextureToBuffer` 载荷；删 v2 解析）。
- Present 粗块本期不改接细采样；改 Rust 后重编各端产物。

## Follow-up

- **0.4 P3 收齐**（`copyBufferToTexture` + ops v4；P4 顺延 0.5）：见 [ADR 0005](0005-p3-complete-copy-buffer-to-texture.md)。本 ADR 正文不回溯改写「无 B→T」定案。
