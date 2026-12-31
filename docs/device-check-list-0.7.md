# 四端门禁 · kmp-wgpu 0.7 tip（历史快照）

> **当前 tip 已抬到 0.8** → 见 [device-check-list-0.8.md](device-check-list-0.8.md)。本页保留 0.7 substrate 验收记录。

| 端 | native 重编 | Kotlin 编译 | Depth/Instance Sample | 状态 |
|---|---|---|---|---|
| Android | **OK** `build-android.sh` → jniLibs arm64 | `compileDebugKotlinAndroid` OK | tip 有 | tip 绿；真机待勾 |
| iOS | **OK** `build-ios.sh` → `dist/ios/KmpWgpuNative.xcframework` | `compileKotlinIosArm64` OK | tip 有 | tip 绿；真机待勾 |
| Ohos | **OK** `build-ohos.sh` → `ohosApp/entry/libs/arm64-v8a/` | （无单独 Gradle ohos task 本仓） | tip 有 | tip 绿；真机待勾 |
| H5 | **OK** `build-wasm.sh` → `kmp-wgpu-native/npm/` | `compileKotlinJs` OK | tip 有 | tip 绿；浏览器待勾 |

渠道包（Maven/npm/ohpm/Pod）**0.7 未单独发**；并入 0.8 发车。
