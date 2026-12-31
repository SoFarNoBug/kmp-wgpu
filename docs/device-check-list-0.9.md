# 四端门禁 · kmp-wgpu 0.9（分支 `feat/wgpu-0.9-webgpu-idl`）

最终结果：0.9 公开面收口 + H5 wasm 补齐 + `kmp-wgpu-surface` 重划 + `kmp-scene-3d` / `KuiklyScene3d` 迁移均已完成并验证；iOS 物理真机无设备未跑（如实留待）。

| 项 | Android | iOS | 鸿蒙 | H5 |
|---|---|---|---|---|
| Rust `cargo check --lib` / 各目标 check（android / ios / ohos / wasm32） | ✅ | ✅ | ✅ | ✅ |
| Rust 宿主单测 `cargo test --lib` | — | 19/19 ✅（含 OP_BATCH） | — | — |
| 四端 native 产物重编入库（ABI 4） | ✅ `androidApp` + `kmp-wgpu/src/androidMain/jniLibs` | ✅ `dist/ios` xcframework（device+sim） | ✅ `dist/ohos` + `ohpm` + `ohosApp` | ✅ `npm`（0.9 IDL 运行时编入 wasm）+ `KuiklyScene3d/h5App` 资源 |
| Kotlin 编译 `:kmp-wgpu` / `:kmp-wgpu-surface` | ✅ | ✅ | ✅（ohosInclude） | ✅ |
| 0.9 IDL 运行时 9 组样例 + 原生画布（`SmokeRunner.runAll(ctx)`） | ✅ 10/10（SAMSUNG SM-A505F / Android 10 / backend=wgpu-vulkan） | ✅ 10/10（iPhone Duo 模拟器 `B5558DE3` / iOS 27.1 / backend=wgpu-metal） | ✅ 10/10（HUAWEI Mate 60 Pro / ALN-AL00 / HarmonyOS 6.0.0.125 / backend=wgpu-gl） | ✅ 引擎路径（h5-smoke 4/4 页；webgpu backend） |
| 原生画布门禁（configure / getCurrentTexture / clear / submit / present） | ✅ `canvasPresent` PASS `64x64` | ✅ `canvasPresent` PASS `256x256`（独立 CAMetalLayer） | ✅ `canvasPresent` PASS `256x256`（XComponent OHNativeWindow） | ✅ canvas 呈现实测（h5-smoke 像素亮度） |
| 引擎迁移（`kmp-scene-3d` 0.9 兼容层 + 渲染管线） | ✅ 三星真机 `pbrEngine` PASS + App 页面渲染 | ✅ 模拟器 App 首页 PBR 立方体可见（`build/ios-sim-home.png`） | ✅ 真机 App 首页 PBR 立方体可见（`draws=1 tris=12 fps=28`，`OnFrame tick=1`） | ✅ h5-smoke ALL PASS 4/4（home / models-SittingBox / models-LittlestTokyo / lights） |
| 0.8 旧 API 删除 / `kmp-wgpu-surface` 重划 / AI 自助检查 | ✅ 全端（`tools/check.sh` + `tools/check-ai-hygiene.mjs` ALL PASS） | 同上 | 同上 | 同上 |
| 渠道包 / Maven 发布 / push | 未做（按计划不做） | 未做 | 未做 | 未做 |

## 0.9 IDL 样例明细（`com.jlj.kmp.wgpu.samples.SmokeRunner`）

`caps`（backend / limits / timestampPeriodNs）、`compute`（doubling `2,4,6,8`）、`clear`（`255,64,0,255`）、`triangle`（`0,255,0,255`）、`blendMsaaDepth`（MSAA×4 + blend + depth）、`texture`（`255,255,255,255`）、`query`（occlusion samples=1）、`renderBundle`、`errorScope`（捕获 `GPUValidationError`）、`canvasPresent`（clear + present）——Android / iOS 模拟器 / 鸿蒙真机三端各 10/10 PASS。

## 验证中发现并修复的缺陷

1. `pipeline_render.rs` `multisample.mask`：Kotlin `Int` 的 `0xFFFFFFFF`（-1）经 TLV i64 传入，原 `u32_field` 把负数夹成 0 → 所有管线 sample mask=0 → 片段全部被掩码丢弃（只有清屏色可见，H5 引擎画面呈纯黑）。改为 `as_i64` 后取低 32 位 `(v as u32) as u64`。**教训：改 Rust 后必须重跑四端重编脚本；Android 修复后未重编 wasm 导致 H5 复现黑屏，重编 wasm 后 h5-smoke 4/4 通过。**
2. `canvas.rs` `op_canvas_configure`：部分 Android Surface 只支持 `Inherit` alpha 模式，原硬编码 `Opaque` 被 wgpu 拒绝（`Surface is not configured`）。改为按 `surface.get_capabilities` 校验格式并回退 `alphaMode` / `presentMode` 到首个可用项。
3. `android_jni.rs`：Rust 侧 panic 时响应带出 `detail`（便于定位真机原生错误）。
4. `KuiklyScene3d/ohosApp/.../types/libscene3d_xc/index.d.ts`：`onPick` 参数重复声明导致 ArkTS 编译失败，已去重（属分支原有编译缺陷，随 0.9 迁移一并修复）。

## 复现命令（宿主临时注入已还原）

- 全包自检：`./tools/check.sh`（生成器漂移 + Rust 单测 19/19 + 四目标 check + Kotlin 四端编译 + AI hygiene）
- H5：`cd KuiklyScene3d && PATH=/opt/homebrew/bin:$PATH npm run h5-smoke` → ALL PASS（产物 `build/h5-smoke/`）
- 真机/模拟器：临时在 KuiklyScene3d 壳调用 `SmokeRunner.runAll(canvasContext)`（Android Surface / iOS CAMetalLayer / Ohos OHNativeWindow）记录输出到日志/界面后还原宿主改动；iOS 模拟器另以截图确认 App 首页 PBR 立方体，鸿蒙真机以 `hdc shell snapshot_display` 确认。

## 未勾绿（如实登记）

- iOS 物理真机门禁：未执行（当前无可用物理 iPhone；iPhone Duo 模拟器已通过 10/10 + App 渲染）。
- Maven 发布 / 渠道打包 / 三仓 push：按计划不做（留给用户确认）。
