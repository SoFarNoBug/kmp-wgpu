# Engine-HDR · 0.8（中间缓冲 / mip / 立方体）

在 **0.7 Engine substrate（ADR 0009）** 之上，为上层引擎补 HDR 中间格式、纹理→纹理拷贝、数组/立方体层、深度比较采样，以及 Query timestamp。审讯定：**Wave 0 = 地板**；**Wave A** 把占位补成可被 `kmp-scene-3d` 消费的真路径。非完整 tone-mapping / IBL 产品（仍在 scene 仓）。

**版本**：`0.8`（breaking · ops **v6**）；Native 增 `create_texture_ex` / `create_texture_view_ex` / Query（加法 ABI，旧 `create_texture` 保留）。

**Must（Wave 0 地板）**：

1. `TextureFormat`：`RGBA16_FLOAT` · `DEPTH32_FLOAT` · `RG11B10_UFLOAT`（native `map_texture_format` 对齐）。
2. `TextureDescriptor.depthOrArrayLayers` + `viewDimension`（`D2` / `CUBE` / `D2_ARRAY`）；C/JNI `create_texture_ex`。
3. Encoder **`copyTextureToTexture`**（ops **v6** · `OP_COPY_TEXTURE_TO_TEXTURE=16`）；拒收 v5。
4. 糖：`CommandEncoder.generateMipmap` — **非滤波**：逐级左上角半尺寸 1:1 blit（需 `COPY_SRC|COPY_DST`）；滤波 mipgen 另波。
5. `QuerySet` / `createQuerySet` 公开面（平台未实现可失败）；不挡 HDR 主路径。

**Wave A（相对 Wave 0 补齐）**：

6. `TextureSampleType.DEPTH` + `SamplerBindingType.COMPARISON`；BGL `CUBE` / `D2_ARRAY`。
7. 管线闸门允许 `RGBA16_FLOAT` 色附件与 `DEPTH32_FLOAT` depthStencil。
8. `createTextureViewEx`（array / cube 维）；Android / iOS / Ohos 接线；H5 有导出则走，否则回退。
9. `writeTimestamp`（ops **17**）+ `resolveQuerySet`；需 `TIMESTAMP_QUERY`；缺则抛错，上层 `gpuMs=NaN`。

**关系**：

- 上层 `kmp-scene-3d` 可据此做 shadow compare / bloom / 立方体贴图 / `gpuMs`；tone map / IBL 烘焙不在本仓。
- `ModelPass` / `FullscreenPass` 不强制改；新路径走细 API。

**非目标（硬）**：滤波 generateMipmap、压缩纹理、storage texture 必交付、IDL ~95%、渠道包本 ADR 不宣称已发。

**Status:** accepted（**当前 tip** · Wave A 可用；渠道包未发；发版前重编各端 native）

## Consequences

- **破改**：Encoder ops **version=6 唯一**（Kotlin / native 同步；拒收 v5；含 `WRITE_TIMESTAMP=17`）。
- **公开面**：`copyTextureToTexture`；`GenerateMipmap.kt`；格式常量；`createTextureEx` / `createTextureViewEx`；`createQuerySet` / `resolveQuerySet` / `writeTimestamp`；`SurfaceDevice.backendId`。
- **Android Present**：分后端单独尝试，顺序 **先 Vulkan，失败再 GL**（避免 `VULKAN|GL` 联合枚举 SIGSEGV）。
- **文档**：Roadmap / CONTEXT / guide / idl-coverage tip **0.8**；CHANGELOG Unreleased；本 ADR。
