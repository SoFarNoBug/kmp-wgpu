# @jlj/kmp-wgpu-native

HarmonyOS 原生 wgpu 运行库：`libkmp_wgpu_native.so` + 头文件，供跨端 GPU Present（Fullscreen / Model）与无窗口细 API / ComputeReadback。

## 安装

```bash
ohpm install @jlj/kmp-wgpu-native@0.1.1
```

产物在包内 `src/main/`。Kotlin 侧坐标为 Maven `io.github.sofarnobug:kmp-wgpu*`；本包只提供鸿蒙 native `.so`。

tip 上的 0.2–0.6 细 API 符号须用本仓 `./build-ohos.sh` 重编后的 `.so`（公开发 0.1.1 不含后续 ABI）。构建说明见 [../README.md](../README.md) · [CONTRIBUTING](../../CONTRIBUTING.md)。
