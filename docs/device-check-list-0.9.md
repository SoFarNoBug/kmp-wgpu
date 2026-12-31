# 四端门禁 · kmp-wgpu 0.9（分支 `feat/wgpu-0.9-webgpu-idl`）

| 项 | Android | iOS | 鸿蒙 | H5 |
|---|---|---|---|---|
| Rust `cargo check --lib` / 各目标 check | ✅ | ✅ | ✅ | ✅ |
| 四端 native 产物重编入库（ABI 4） | ✅ jniLibs + androidApp | ✅ xcframework | ✅ dist/ohpm/ohosApp | ✅ wasm 重编（0.9 IDL 运行时未编译到 wasm） |
| Kotlin 编译 `:kmp-wgpu` | ✅ | ✅ | ✅（ohosInclude） | ✅ |
| Kotlin 编译 `:kmp-wgpu-surface` | ✅ | ✅ | ✅（ohosInclude） | ✅ |
| 0.9 IDL 运行时能力门禁（真机） | 未跑（无连接设备） | 未跑 | 未跑 | 浏览器未跑；IDL 桥诚实报错 |
| 原生画布门禁（configure/getCurrentTexture/present） | 未跑真机 | 未跑真机 | 未跑真机 | 诚实报错 |
| 0.8 旧 API 硬破清理 / `kmp-wgpu-surface` 重划 | 未做（旧 API 保留兼容） | 同左 | 同左 | 同左 |
| `kmp-scene-3d` 迁移 | 未开始 | 未开始 | 未开始 | 未开始 |

## 已验证

- Rust 宿主端到端测试（`cargo test --lib`，17/17 通过）：compute doubling、render clear+readback、render triangle pipeline、error scope 捕获、render bundle、uncaptured error + device lost、TLV codec、feature/format 转换、非法 op/句柄报错。
- IDL 生成器/账本自检：`/opt/homebrew/bin/node tools/idlgen/index.mjs`（36 interfaces / 7 mixins / 61 dictionaries / 33 enums / 5 namespaces / 25 typedefs；`docs/idl-coverage.md` 无 ❌，⚠️=3 项：`importExternalTexture`、`copyExternalImageToTexture`、`GPUCanvasContext.canvas` 宿主对象）。
- 0.9 Kotlin 公开面样例（`com.jlj.kmp.wgpu.idl.IdlComputeSample` / `IdlFeatureSamples`）已写并随模块编译；真机运行待设备。
- 四端产物符号核对：Android `Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeIdlCall` / `nativeIdlCanvasCreate`；iOS `_kmp_wgpu_idl_canvas_create_metal`；Ohos `kmp_wgpu_idl_call` / `kmp_wgpu_idl_canvas_create_ohos`。

## 未勾绿（如实登记）

- 真机/浏览器运行门禁：当前环境无连接设备，未执行。
- H5 全量 IDL wasm 运行时：未编译，JS `IdlNativeBridge.available()==false` 诚实报错。
- 旧 0.8 API 硬破删除与 `kmp-wgpu-surface` 重划：保留兼容层，未完成。
- `kmp-scene-3d` 迁移：未开始。
- 渠道包发布：不做（验收后另行确认，无 tag / 无 push）。
