# @jlj/kmp-wgpu-native

HarmonyOS 原生 wgpu 运行库：`libkmp_wgpu_native.so` + 头文件，供跨端 GPU Present（Fullscreen / Model）与无窗口细 API / ComputeReadback（**ABI 2** · 对齐 Maven **0.6.1**）。

## 安装

```bash
ohpm install @jlj/kmp-wgpu-native@0.6.1
```

产物在包内 `src/main/`。Kotlin 侧坐标为 Maven `io.github.sofarnobug:kmp-wgpu*:0.6.1`；本包只提供鸿蒙 native `.so`。

构建说明见 [../README.md](../README.md) · [CONTRIBUTING](../../CONTRIBUTING.md)。
