# kmp-wgpu-native · `kmp_wgpu_native`

Rust + [wgpu](https://wgpu.rs/) **30** 实现层。Kotlin 脸：`:kmp-wgpu` / `:kmp-wgpu-surface`。

| | |
|---|---|
| 产物 | `libkmp_wgpu_native.so` · `KmpWgpuNative.xcframework` · `kmp_wgpu_native*.wasm` + js |
| ABI | Android JNI · iOS/Ohos C · H5 wasm-bindgen |
| 范围 | 细 API Device 路径（含 tip 0.8 HDR / Query）· ComputeReadback · FullscreenPass · ModelPass（分表）· caps 查询 |
| tip ABI | **3**（ops **v6**）；渠道公开发仍可能为 **0.6.1 / ABI 2** |
| 禁止 | 静默换非 wgpu 栈；库内液态玻璃 / 场景图 / ClearTri |

改 Rust 后 **必须**重跑对应 `build-*.sh`（Gradle / Xcode / Hvigor **不**编 Rust）。总表见 [CONTRIBUTING](../CONTRIBUTING.md)。

## 构建

```bash
cd kmp-wgpu-native
./build-android.sh   # → ../androidApp/src/main/jniLibs/arm64-v8a/
./build-ios.sh       # → dist/ios/KmpWgpuNative.xcframework
./build-ohos.sh      # → ohpm/src/main + ../ohosApp/entry/libs/arm64-v8a/
./build-wasm.sh      # → npm/（SoT；可选 HOLM_H5_RES=… 再拷一份）
```

Windows H5：`.\build-wasm.ps1`。

### 工具链

| 端 | 需要 |
|---|---|
| Android | `ANDROID_NDK_HOME`（或 macOS SDK 默认路径）、`cargo-ndk`、`aarch64-linux-android` |
| iOS | Xcode、`aarch64-apple-ios` + sim |
| 鸿蒙 | OpenHarmony native SDK（`OHOS_SDK_NATIVE` 等）、`aarch64-unknown-linux-ohos` |
| H5 | `wasm32-unknown-unknown`；`wasm-bindgen-cli` 与 crate 锁定的 `wasm-bindgen` **精确一致** |

### 体积（tip 约测）

| 产物 | 约 |
|---|---|
| Android / Ohos arm64 `.so` | ~4.3–4.4 MB（tip） |
| H5 `.wasm` | ~2.5–2.6 MB（tip） |
| iOS xcframework | 设备+sim 目录合计约百 MB 级 |

JNI 类：**`com.jlj.kmp.wgpu.AndroidWgpuPlatform`**。缺 native → create / tick 失败可见，禁止 GLES 冒充成功。

## 各端要点

| 端 | 入口要点 | Present |
|---|---|---|
| H5 | Session + `window.__kmpWgpu`；`backend` 常见 `wgpu-m0` / `wgpu-m0-gl` | Canvas；Model **仅 WebGPU** |
| Android | JNI → `AndroidWgpuPlatform`；**先 Vulkan，失败再 GL**（分后端） | `Surface` |
| iOS | `kmp_wgpu_session_*` C ABI | `CAMetalLayer`；宿主外泵 |
| 鸿蒙 | `kmp_wgpu_session_create_ohos` | `OHNativeWindow`；XComponent OnFrame 外泵 |

Fullscreen：`setFragmentShader` 热换片元；未设片元时 `tick` 只清屏。ModelPass 与 Fullscreen **分表**。

## 验收水位

### 渠道 0.6.1 / ABI 2

- [x] 四端 native 可编通（android / ios / ohos / wasm 脚本）
- [x] H5 Session + 片元热换 + 空片元清屏 + create mask
- [x] Android arm64 `.so` + JNI
- [x] iOS device+sim xcframework（git tag `0.6.1`；Trunk 只读）
- [x] 鸿蒙 aarch64 `.so`（ohpm **0.6.1**）

### tip 0.8 / ABI 3 · ops v6

- [x] Android jniLibs 重编入库（Present 先 Vulkan 再 GL）
- [ ] iOS / Ohos / wasm 发版前再跑 `build-*.sh` 并入库
- [ ] 渠道包 0.8（Maven / npm / ohpm / Pod）
- [ ] resize / destroy 专项压测

分发渠道 → 根 [CHANGELOG](../CHANGELOG.md)。门禁表 → [docs/device-check-list-0.8.md](../docs/device-check-list-0.8.md)。
