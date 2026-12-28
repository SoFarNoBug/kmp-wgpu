# Engine substrate · 0.7（为自研引擎地板）

在 0.6.1 细 API 线之上，为上层（`kmp-scene-3d` 等）提供可搭 3D 引擎的 GPU 地板。审讯（2026-12-28）定：**主验收锚 = Engine substrate**，非本波交付 WebGPU IDL ~95%。

**版本**：`0.7.0`（breaking）；Native ABI 新版本（拟 **3**）。

**Must（本波）**：

1. RenderPass **depth**（stencil 可后置）——离屏与细 Present 均可。
2. Vertex **Instance** step + instanced `draw` / `drawIndexed`（**不上** indirect，另波）。
3. 细 Present 上 **多 draw / 多 pipeline** 无糖冒烟 Sample。
4. 四端同水位；BLOCKED 须标明。
5. 新增 **`docs/idl-coverage.md` 骨架**（✅/🟡/❌）；生成绑定 / ~95% **另波**。

**关系**：

- `ModelPass` / `FullscreenPass` **保留**作 Demo/兼容；新引擎主路径 **不**包糖。
- 上层引擎另仓 `kmp-scene-3d`（Kotlin 核）；本仓仍是 GPU 原语，Rust/`wgpu` 留在 `kmp-wgpu-native`。
- Holm 冻结归档，不挡本波发版。

**非目标（硬）**：完整 configure 字典、indirect、T→T/storage 必交付、压缩格式用上路径、代码生成管线、场景图、glTF。
