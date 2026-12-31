# 四端门禁 · kmp-wgpu 0.9（分支 `feat/wgpu-0.9-webgpu-idl`）

| 项 | Android | iOS | 鸿蒙 | H5 |
|---|---|---|---|---|
| Rust `cargo check --lib` / 各目标 check | ✅ | ✅ | ✅ | ✅ |
| 四端 native 产物重编入库（ABI 4） | ✅ jniLibs + androidApp | ✅ xcframework | ✅ dist/ohpm/ohosApp | ✅ wasm 重编（0.9 IDL 运行时未编译到 wasm） |
| Kotlin 编译 `:kmp-wgpu` | ✅ | ✅ | ✅（ohosInclude） | ✅ |
| Kotlin 编译 `:kmp-wgpu-surface` | ✅ | ✅ | ✅（ohosInclude） | ✅ |
| 0.9 IDL 运行时能力门禁 | ✅ 真机冒烟 8/8（SAMSUNG SM-A505F / Android 10 / backend=wgpu-vulkan） | ✅ iPhone Duo 模拟器冒烟 8/8（iOS 27.1 / backend=wgpu-metal）；物理真机未跑 | ✅ 真机冒烟 8/8（HUAWEI Mate 60 Pro / ALN-AL00 / HarmonyOS 6.0.0.125 / backend=wgpu-gl） | ✅ H5 冒烟 ALL PASS（KuiklyScene3d h5-smoke 4/4 页；0.9 IDL 运行时仍未编入 wasm，JS 桥诚实报错） |
| 原生画布门禁（configure/getCurrentTexture/present） | 未跑真机 | 未跑真机 | 未跑真机（桥/导出已编） | 诚实报错 |
| 0.8 旧 API 硬破清理 / `kmp-wgpu-surface` 重划 | 未做（旧 API 保留兼容） | 同左 | 同左 | 同左 |
| `kmp-scene-3d` 迁移 | 未开始 | 未开始 | 未开始 | 未开始 |

## 已验证

- Rust 宿主端到端测试（`cargo test --lib`，17/17 通过）：compute doubling、render clear+readback、render triangle pipeline、error scope 捕获、render bundle、uncaptured error + device lost、TLV codec、feature/format 转换、非法 op/句柄报错。
- IDL 生成器/账本自检：`/opt/homebrew/bin/node tools/idlgen/index.mjs`（36 interfaces / 7 mixins / 61 dictionaries / 33 enums / 5 namespaces / 25 typedefs；`docs/idl-coverage.md` 无 ❌，⚠️=3 项：`importExternalTexture`、`copyExternalImageToTexture`、`GPUCanvasContext.canvas` 宿主对象）。
- 0.9 Kotlin 公开面样例（`com.jlj.kmp.wgpu.idl.IdlComputeSample` / `IdlFeatureSamples`）已写并随模块编译；鸿蒙真机已跑通（见下）。
- 四端产物符号核对：Android `Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeIdlCall` / `nativeIdlCanvasCreate`；iOS `_kmp_wgpu_idl_canvas_create_metal`；Ohos `kmp_wgpu_idl_call` / `kmp_wgpu_idl_canvas_create_ohos`。
- **安卓真机冒烟（SAMSUNG SM-A505F / Galaxy A50 / Android 10 QP1A / Exynos 9610；经临时 KuiklyScene3d Android 壳调用 `IdlComputeSample` / `IdlFeatureSamples`，还原宿主临时改动后留档）**：8/8 通过 —— compute doubling `2,4,6,8`、caps（backend=wgpu-vulkan，limits.maxTextureDimension2D=8192，subgroup 4..128）、render clear `64,128,191,255`、triangle `0,255,0,255`、render bundle `0,255,0,255`、error scope `Validation Error`、external texture 诚实失败、copyExternalImage 诚实失败；全程无崩溃。旧 Present 演示路径（KuiklyScene3d demo）同机复测：后端自动选 `backend=GL`，页面稳定不崩溃。
- **H5 浏览器冒烟（KuiklyScene3d `npm run h5-smoke`，使用 0.9 重编 `kmp_wgpu_native_bg.wasm`，临时同步到 h5App 资源后运行并还原宿主）**：ALL PASS —— `home` / `models-SittingBox` / `models-LittlestTokyo` / `lights` 四页通过，`wgpuReady=true`、`dracoReady=true`，playwright 双 oracle（diag/perf + 中心区 luma）全绿，产物在 `KuiklyScene3d/build/h5-smoke/`。注意：0.9 IDL TLV 运行时尚未编入 wasm，JS `IdlNativeBridge.available()==false`（H5 上调用新 IDL API 按设计诚实报错）。
- **iOS 模拟器冒烟（iPhone Duo / B5558DE3 / iOS 27.1 arm64；经临时 KuiklyScene3d iOS 壳调用 `IdlComputeSample` / `IdlFeatureSamples`，还原宿主临时改动后留档）**：8/8 通过 —— compute doubling `2,4,6,8`、caps（backend=wgpu-metal，limits.maxTextureDimension2D=8192，subgroup 4..64）、render clear `64,128,191,255`、triangle `0,255,0,255`、render bundle `0,255,0,255`、error scope `Validation Error`、external texture 诚实失败、copyExternalImage 诚实失败。
- **鸿蒙真机冒烟（HUAWEI Mate 60 Pro / ALN-AL00 / HarmonyOS 6.0.0.125；经临时 KuiklyScene3d 鸿蒙壳调用 `IdlComputeSample` / `IdlFeatureSamples`，还原宿主临时改动后留档）**：8/8 通过 —— compute doubling `2,4,6,8`、caps（backend=wgpu-gl，limits.maxTextureDimension2D=8192，subgroup 4..128）、render clear `64,128,191,255`、triangle `0,255,0,255`、render bundle `0,255,0,255`、error scope `Validation Error`、external texture 诚实失败、copyExternalImage 诚实失败；全程无崩溃。
- 真机发现并已修复的 0.9 缺陷：Android `nativeIdlCall/nativeIdlCanvasCreate` 因 Kotlin `internal` 名称修饰导致 JNI 找不到符号（改为公开 external）；老 Exynos/Mali 设备（SM-A505F/exynos9610）旧 Present 路径优先 Vulkan 会首帧崩溃，改为该平台 GL 优先（`android_prefer_gl`）；手写 TLV 可选字段未写 null 导致字典计数不匹配（mapRead/writeBuffer/copyBufferToBuffer/clearBuffer/setVertexBuffer/setIndexBuffer/setImmediates/requiredLimits）；`GPUPass` debug 组 op 编号错；后端标签误报 `wgpu-other`；鸿蒙原生 `wgpu` 实例改用 GLES（Vulkan 路径在华为驱动上连续创建设备时 `vkCreateBindGroupLayout` 崩溃）。

## 未勾绿（如实登记）

- iOS 物理真机门禁：未执行（当前无可用物理 iPhone；iPhone Duo 模拟器已跑通）。H5 旧 Present/Demo 路径已跑通；H5 的 0.9 IDL 运行时仍未编译到 wasm。Android 三星真机、鸿蒙真机已跑通。
- H5 全量 IDL wasm 运行时：未编译，JS `IdlNativeBridge.available()==false` 诚实报错。
- 旧 0.8 API 硬破删除与 `kmp-wgpu-surface` 重划：保留兼容层，未完成。
- `kmp-scene-3d` 迁移：未开始。
- 渠道包发布：不做（验收后另行确认，无 tag / 无 push）。
