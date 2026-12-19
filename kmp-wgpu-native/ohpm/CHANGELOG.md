# Changelog

## 0.6.1 — 2026-12-19

- 对齐 kmp-wgpu **0.6.1** / Native **ABI 2**：细 API + Present + 粗块糖；`requiredFeatures` mask
- 重编 `libkmp_wgpu_native.so`（aarch64-ohos）+ 头文件同步

## 0.1.1 — 2026-11-17

- `oh-package.json5` 补充 `dependencies: {}`（ohpm 审核必填字段）
- **状态**：**2026-11-18 过审上架**（`ohpm info` → `latest: 0.1.1`）

## 0.1.0 — 2026-11-17

- 首发：`libkmp_wgpu_native.so`（aarch64-ohos）+ `kmp_wgpu_native.h`
- ABI：`set_fragment_shader` / FullscreenPass；无 liquid/scene/ClearTri
