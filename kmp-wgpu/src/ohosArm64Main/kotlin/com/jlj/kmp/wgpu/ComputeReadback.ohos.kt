@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package com.jlj.kmp.wgpu

import kmp.wgpu.native.cinterop.kmp_wgpu_device_backend_id
import kotlinx.cinterop.ByteVar
import kotlinx.cinterop.allocArray
import kotlinx.cinterop.get
import kotlinx.cinterop.memScoped
import kotlinx.cinterop.toKString

/**
 * Ohos ComputeReadback 糖：内部走细 API Device（ADR 0002）。
 */

actual fun createComputeReadback(): ComputeReadback? {
    val device = createDevice(emptySet()) ?: return null
    return ComputeReadback(device)
}

actual fun createComputeReadbackAsync(onDone: (Result<ComputeReadback>) -> Unit) {
    try {
        val session = createComputeReadback()
        if (session == null) {
            val err = OhosWgpuPlatform.lastCreateError().ifBlank { WgpuRuntime.blockedMessage() }
            onDone(Result.failure(IllegalStateException(err)))
        } else {
            onDone(Result.success(session))
        }
    } catch (t: Throwable) {
        onDone(Result.failure(t))
    }
}

/** 调试用：offscreen backend id。 */
fun ComputeReadback.ohosBackendId(): String {
    if (handle == 0L) return "wgpu-blocked"
    return memScoped {
        val cap = 128u
        val buf = allocArray<ByteVar>(cap.toInt())
        runCatching {
            kmp_wgpu_device_backend_id(handle.toULong(), buf, cap)
        }.getOrDefault(0u)
        if (buf[0].toInt() == 0) "wgpu-blocked" else buf.toKString()
    }
}
