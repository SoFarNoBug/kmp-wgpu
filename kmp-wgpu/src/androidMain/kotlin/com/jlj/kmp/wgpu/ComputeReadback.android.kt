package com.jlj.kmp.wgpu

import java.util.concurrent.Executors

/**
 * @CreateDate: 2026/11/16
 * @Author: jlj
 * @Description: Android ComputeReadback 糖 → JNI（与 Surface Session / 细 API Device 分表命名）。
 */

private val computeExecutor = Executors.newSingleThreadExecutor { r ->
    Thread(r, "kmp-wgpu-compute-readback").apply { isDaemon = true }
}

actual fun createComputeReadback(): ComputeReadback? {
    if (!WgpuRuntime.isAvailable()) return null
    val handle = AndroidWgpuPlatform.createOffscreenDevice()
    if (handle == 0L) return null
    return ComputeReadback(handle) { h ->
        AndroidWgpuPlatform.destroyOffscreenDevice(h as Long)
    }
}

actual fun createComputeReadbackAsync(onDone: (Result<ComputeReadback>) -> Unit) {
    computeExecutor.execute {
        try {
            val session = createComputeReadback()
            if (session == null) {
                val err = AndroidWgpuPlatform.lastCreateError().ifBlank {
                    WgpuRuntime.blockedMessage()
                }
                onDone(Result.failure(IllegalStateException(err)))
            } else {
                onDone(Result.success(session))
            }
        } catch (t: Throwable) {
            onDone(Result.failure(t))
        }
    }
}

actual fun ComputeReadback.computeReadback(
    shaderWgsl: String,
    input: FloatArray,
    workgroupCountX: Int,
): Result<FloatArray> {
    if (!isAlive) {
        return Result.failure(IllegalStateException("ComputeReadback destroyed"))
    }
    val handle = this.handle as Long
    if (handle == 0L) {
        return Result.failure(IllegalStateException("ComputeReadback handle is 0"))
    }
    if (input.isEmpty()) {
        return Result.failure(IllegalArgumentException("empty input"))
    }
    val out = AndroidWgpuPlatform.computeReadback(
        handle,
        shaderWgsl,
        input,
        workgroupCountX.coerceAtLeast(1),
    )
    return if (out == null) {
        Result.failure(
            IllegalStateException(
                AndroidWgpuPlatform.lastCreateError().ifBlank { "computeReadback failed" },
            ),
        )
    } else {
        Result.success(out)
    }
}

actual fun ComputeReadback.computeReadbackAsync(
    shaderWgsl: String,
    input: FloatArray,
    workgroupCountX: Int,
    onDone: (Result<FloatArray>) -> Unit,
) {
    val wgslCopy = shaderWgsl
    val inputCopy = input.copyOf()
    val wg = workgroupCountX.coerceAtLeast(1)
    computeExecutor.execute {
        onDone(computeReadback(wgslCopy, inputCopy, wg))
    }
}
