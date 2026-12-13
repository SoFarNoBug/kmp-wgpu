package com.jlj.kmp.wgpu

/**
 * @CreateDate: 2026/11/16
 * @Author: jlj
 * @Description: Compute 回读粗块糖（ADR 0001）；与细 API Device / Present SurfaceDevice 分表命名。
 */

/**
 * 默认示例 WGSL：`out[i] = in[i] * 2`（`@workgroup_size(64)`）。
 * 与 Rust `SAMPLE_DOUBLE_WGSL`（`kmp-wgpu-native/src/compute_readback.rs`）**双份**；改一处须同步另一处。
 */
const val COMPUTE_SAMPLE_DOUBLE_WGSL: String = """
@group(0) @binding(0) var<storage, read> input_buf: array<f32>;
@group(0) @binding(1) var<storage, read_write> output_buf: array<f32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= arrayLength(&input_buf)) {
        return;
    }
    output_buf[i] = input_buf[i] * 2.0;
}
"""

/**
 * 无窗口 Compute 回读糖句柄（与 Present Session / 细 API Device 分表）。
 */
class ComputeReadback(
    val handle: WgpuHandle,
    internal val destroyFn: (WgpuHandle) -> Unit,
) {
    private var alive: Boolean = true

    val isAlive: Boolean get() = alive

    /** 幂等：二次及以后 no-op。 */
    fun destroy() {
        if (!alive) return
        alive = false
        destroyFn(handle)
    }
}

/**
 * 创建 Compute 回读糖（无 Surface）。
 * Android：同步（短样本）；H5：无同步路径，请用 [createComputeReadbackAsync]。
 */
expect fun createComputeReadback(): ComputeReadback?

/**
 * 异步创建。
 * Android：后台线程后回调（[onDone] 可能不在调用线程）；H5：Promise。
 */
expect fun createComputeReadbackAsync(onDone: (Result<ComputeReadback>) -> Unit)

/**
 * 一次粗块：WGSL compute + f32 回读（同步）。
 * Android：仅短样本；大负载用 [computeReadbackAsync]。
 */
expect fun ComputeReadback.computeReadback(
    shaderWgsl: String,
    input: FloatArray,
    workgroupCountX: Int,
): Result<FloatArray>

/**
 * 异步粗块。[onDone] 可能不在调用线程。
 */
expect fun ComputeReadback.computeReadbackAsync(
    shaderWgsl: String,
    input: FloatArray,
    workgroupCountX: Int,
    onDone: (Result<FloatArray>) -> Unit,
)

/** 可复现示例：输入 → 期望 ×2；走 Async，Demo 须自行回 UI 线程。 */
object ComputeReadbackSample {
    fun defaultInput(): FloatArray = floatArrayOf(1f, 1f, 1f, 1f, 2f, 3f, 4f, 5f)

    fun workgroupsFor(inputSize: Int): Int = ((inputSize + 63) / 64).coerceAtLeast(1)

    fun run(
        input: FloatArray = defaultInput(),
        onDone: (Result<FloatArray>) -> Unit,
    ) {
        createComputeReadbackAsync { created ->
            val session = created.getOrElse {
                onDone(Result.failure(it))
                return@createComputeReadbackAsync
            }
            session.computeReadbackAsync(
                shaderWgsl = COMPUTE_SAMPLE_DOUBLE_WGSL,
                input = input,
                workgroupCountX = workgroupsFor(input.size),
            ) { result ->
                session.destroy()
                onDone(result)
            }
        }
    }
}
