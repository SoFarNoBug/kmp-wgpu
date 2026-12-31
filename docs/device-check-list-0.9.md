# 四端门禁 · kmp-wgpu 0.9（分支 `feat/wgpu-0.9-webgpu-idl`）

| 项 | Android | iOS | 鸿蒙 | H5 |
|---|---|---|---|---|
| Rust `cargo check --lib` | ✅ | ✅ | ✅ | ✅ |
| 四端 native 产物重编入库（ABI 4） | ✅ jniLibs+androidApp | ✅ xcframework | ✅ dist/ohpm/ohosApp | ✅ wasm 重编（0.9 IDL 运行时暂未编译到 wasm） |
| Kotlin 编译（`:kmp-wgpu` / `:kmp-wgpu-surface`） | ✅ Android / iOS / JS | ✅ | 待 Hvigor 链 | ✅ JS（IDL 桥当前诚实报错） |
| Rust 宿主端到端测试（Metal） | — | — | — | — |
| 0.9 IDL 运行时能力门禁 | 真机未跑（无连接设备） | 真机未跑 | 真机未跑 | 浏览器未跑 |
| `kmp-scene-3d` 迁移 | 未开始 | 未开始 | 未开始 | 未开始 |

宿主端到端测试（`cargo test --lib`，15/15 通过）：compute doubling、render clear+readback、render triangle pipeline、error scope 捕获、TLV codec、feature/format 转换。
