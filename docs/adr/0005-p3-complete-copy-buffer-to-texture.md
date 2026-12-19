# 0.4 · P3 收齐：`copyBufferToTexture` + ops v4

在 **0.3 P3 子集（ADR 0004）** 之上补齐 buffer→texture 上传路径：公开 `CommandEncoder.copyBufferToTexture`（近 WebGPU IDL + 既有 `TexelCopy*`），Encoder 命令包升为 **ops version=4 唯一**（删除对 v3 的解析依赖）。本波 **只做 P3 收齐**；**不接 Present / P4**。Sample 主路径改为 writeBuffer→B→T→离屏采样→读回；`queue.writeTexture` 降为次入口回归。像素格式与 0004 相同（仅 RGBA8 两档）。

**Status:** accepted

**Branch:** `feat/wgpu-primitives-0.4`

## Considered Options

- 本波顺带做 P4 Surface → 拒绝：Q1 只收齐 P3；roadmap 将 P4 顺延 **0.5**。
- 本波一次做齐 T→T / T→B / generateMipmap / storage / compute 采样 / 新格式 → 拒绝：各自独立波次；读回已有 sample + `copyTextureToBuffer`。
- 仅加 ops 项、Kotlin 不暴露 `copyBufferToTexture` → 拒绝：偏离 IDL，Sample 只能拼字节。
- 挂 `Queue.copyBufferToTexture` 捷径 → 拒绝：IDL 在 `GPUCommandEncoder`；与已有 `writeTexture`（Queue）职责不混。
- Sample 主路径仍 `writeTexture`、另开旁路测 B→T → 拒绝：默认验收须证明新主路径；host 上传已在 P3 验过。
- 修订 ADR 0004 扩写「含 B→T」→ 拒绝：0004 已按「无 B→T」验收；事后改写造成审查/真机对照漂移；本 ADR 独立，0004 仅加前向指针。
- 版本号用 0.3.x 补丁、0.4 仍留给「P3+P4」→ 拒绝：与「0.4 = 本波」定案冲突；拆表更清晰。

## Consequences

- **破改**：ops **v4 唯一**（Kotlin 全量发 v4；native 删/停认 v3 包）。
- **公开面**：`CommandEncoder.copyBufferToTexture(source: TexelCopyBufferInfo, destination: TexelCopyTextureInfo, copySize: Extent3D)`；无 Queue 同名捷径。
- **Sample**：`TextureSampleSample.runSync` / `runAsync` 主路径接 B→T；保留 `runWriteTexturePath`（或等价名）回归 host 上传；故意失败：坏 `bytesPerRow`、纹理缺 `COPY_DST`（及既有失败项）。
- **文档**：`roadmap` 版本表 `0.4` = 仅 P3 收齐，`P4` → `0.5`；`guide` / `CONTEXT` / `CHANGELOG` 短同步；0004 文末指针本 ADR。
- **非目标（硬）**：Present / Surface 细控、`copyTextureToTexture`、`copyTextureToBuffer` 行为变更、`generateMipmap`、storage texture、Compute 纹理采样、新像素格式、改 Provider/包边界。
- Native / 四端须同步新 op + 重编产物；实现合入前本 ADR 不宣称渠道已发 0.4。
