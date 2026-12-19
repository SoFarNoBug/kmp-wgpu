# 细 API Device 分表、命名去歧义与单线程亲和

0.2 P0 起：细 API 独占名 `Device`（无窗口原语），与 Present Session 分表；Present 壳改名 `SurfaceDevice`；旧 Headless 粗块改名 `ComputeReadback`；硬破改、不留 Deprecated 别名。细 API 单线程亲和（创建线程唯一可调）。粗块糖保留但不再占用 Device 一词。P1 自拼 Compute 另期。

**Status:** accepted

## Considered Options

- 细 API 与 Present 共用同一 Device → 拒绝：Session「一次 tick = 整回合」与自拼 pass 缠句柄。
- 第三套与 Headless 无关的句柄表 → 拒绝：0.2 无窗口路径应长在既有 headless 运行时上。
- Present 改名但保留旧 `Device` 别名 → 拒绝：与「全面无歧义」冲突。

## Consequences

- 0.1.x 调用方必须改名才能编过；Holm 等下游另单同步。
- Native 对外符号按同一词汇表改，不保留旧导出。

## Follow-up

- **0.5 P4 最小细 Present**（挂 `SurfaceDevice`/`GpuSurface`；宿主四步帧；与糖互斥；公开面主落 `kmp-wgpu-surface`）：见 [ADR 0006](0006-p4-minimal-fine-present.md)。本 ADR「分表到底」结论不回溯改写。
