# 四端门禁 · kmp-wgpu 0.8 tip

| 端 | native 重编 | Kotlin 编译 | 0.8 能力（HDR / T→T / Query / cube） | 状态 |
|---|---|---|---|---|
| Android | tip 有 `build-android.sh` → jniLibs arm64（含 Present **先 Vulkan 再 GL**） | tip 需本地编 | tip 有 | tip；真机待勾 |
| iOS | 发版前须 `build-ios.sh` → xcframework | tip 需本地编 | tip 有 | tip；真机待勾 |
| Ohos | tip 头文件 / `.so` 随工作树；发版前再跑 `build-ohos.sh` | （无单独 Gradle ohos task 本仓） | tip 有 | tip；真机待勾 |
| H5 | tip wasm 在 `kmp-wgpu-native/npm/`；Query/ViewEx 导出以胶水为准 | tip 需本地编 | 部分；缺导出则 BLOCKED | tip；浏览器待勾 |

渠道包（Maven/npm/ohpm/Pod）**0.8 仍未发**。0.7 历史门禁见 [device-check-list-0.7.md](device-check-list-0.7.md)。
