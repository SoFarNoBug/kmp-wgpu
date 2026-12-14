# Compute 细 API 批提交与粗块糖改接

0.2 P1：细 API 公开面近 WebGPU 多步（含显式 BindGroupLayout、copy+map）；`CommandEncoder` 在 Kotlin 侧累积命令，`submit` 时一次性进 native（避免碎 JNI）。`ComputeReadback` 糖对外签名不变，内部改走同一细 API，去掉独立 `run_f32` 双轨。

**Status:** accepted

## Considered Options

- 每步 Kotlin 调用立刻进 native → 拒绝：热路径碎 FFI，与 Roadmap 批量化冲突。
- 糖继续独立 `run_f32`、细 API 另起炉灶 → 拒绝：长期两套 compute 逻辑。
- 隐式 BindGroupLayout / 库内自动 staging 读回 → 拒绝：与「近 WebGPU 多步」审讯定案冲突。

## Consequences

- 业务样例须显式 layout、staging copy、map；H5 仅 Async map。
- Native 须支持资源句柄表 + 命令包回放；改 Rust 后重编各端产物。
- 粗块回归仍走 `computeReadback*`，但实现依赖细 API 水位。
