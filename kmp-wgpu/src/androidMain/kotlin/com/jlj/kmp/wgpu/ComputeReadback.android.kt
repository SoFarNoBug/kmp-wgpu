package com.jlj.kmp.wgpu

import java.util.concurrent.Executors

/**
 * Android ComputeReadback 糖：内部走细 API Device（ADR 0002）。
 */

private val computeExecutor = Executors.newSingleThreadExecutor { r ->
    Thread(r, "kmp-wgpu-compute-readback").apply { isDaemon = true }
}

actual fun createComputeReadback(): ComputeReadback? {
    val device = createDevice(emptySet()) ?: return null
    return ComputeReadback(device)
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
