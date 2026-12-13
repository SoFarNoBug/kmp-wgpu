@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package com.jlj.kmp.wgpu

import platform.darwin.dispatch_async
import platform.darwin.dispatch_get_main_queue
import platform.darwin.dispatch_queue_create

private val deviceQueue = dispatch_queue_create("com.jlj.kmp.wgpu.device", null)

actual fun createDevice(): Device? {
    if (!WgpuRuntime.isAvailable()) return null
    val handle = IosWgpuPlatform.createOffscreenDevice()
    if (handle == 0L) return null
    return wrapOffscreenDevice(handle, IosWgpuPlatform)
}

actual fun createDeviceAsync(onDone: (Result<Device>) -> Unit) {
    dispatch_async(deviceQueue) {
        try {
            val device = createDevice()
            val result = if (device == null) {
                val err = IosWgpuPlatform.lastCreateError().ifBlank { WgpuRuntime.blockedMessage() }
                Result.failure(IllegalStateException(err))
            } else {
                Result.success(device)
            }
            dispatch_async(dispatch_get_main_queue()) { onDone(result) }
        } catch (t: Throwable) {
            dispatch_async(dispatch_get_main_queue()) { onDone(Result.failure(t)) }
        }
    }
}
