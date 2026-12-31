# docs/idl · WebGPU 1.0 核心 IDL 固定快照

- **文件**：[`webgpu.idl`](webgpu.idl)（1363 行，单一 IDL 清单，不含 W3C 页面的重复 IDL Index 附录）
- **来源**：<https://www.w3.org/TR/webgpu/> — W3C **Candidate Recommendation Draft, 16 November 2026**
- **固定版**：<https://www.w3.org/TR/2026/CRD-webgpu-20261116/>
- **快照日期**：2026-12-31
- **抽取方式**：从发布的规范 HTML 的 IDL 块提取（去重、去除交叉引用链接），按声明拼接；未手工增删任何 IDL 声明。
- **口径（ADR 0011）**：本文件是 0.9 的唯一 IDL 真源。验收按其中**全部公开接口与成员**；仅 **DOM/Canvas 宿主绑定细节**（如 `NavigatorGPU` / `window.gpu` 宿主接线、`HTMLVideoElement`/`ImageBitmap` 等宿主对象本体）不进本库公开面，但相关字典字段按等价 KMP 类型建模。

## 重新生成 Kotlin

```bash
/opt/homebrew/bin/node tools/idlgen/index.mjs
```

- 生成器零依赖（Node 22+ ESM），输入只读 `docs/idl/webgpu.idl`，不联网。
- 产物（入库）：
  - `tools/idlgen/generated/IdlGenerated.kt`：枚举（`Feature` 及全部 GPU 枚举）、字典 data class、TLV 编码器；0.9 Phase C 接入时移入 `kmp-wgpu/src/commonMain/kotlin/com/jlj/kmp/wgpu/`。
  - `tools/idlgen/generated/IdlSupport.kt`：手写 TLV 容器与特殊并集类型（随生成产物一起接入）。
  - `docs/idl-coverage.md`：由 `tools/idlgen/coverage-manifest.json` 渲染的覆盖率账本。
- 自检：`coverage-manifest.json` 必须覆盖每个接口/成员的实现登记；缺任一项生成器以非零退出。
