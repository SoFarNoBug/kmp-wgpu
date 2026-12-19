@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package com.jlj.kmp.wgpu

import platform.darwin.dispatch_async
import platform.darwin.dispatch_queue_create

private val deviceQueue = dispatch_queue_create("com.jlj.kmp.wgpu.device", null)

actual fun wgpuHandleBits(handle: WgpuHandle): Long = handle

actual fun createDevice(requiredFeatures: Set<Feature>): Device? {
    if (!WgpuRuntime.isAvailable()) return null
    val handle = IosWgpuPlatform.createOffscreenDevice(featureBits(requiredFeatures))
    if (handle == 0L) return null
    return wrapOffscreenDevice(handle, IosWgpuPlatform)
}

actual fun createDeviceAsync(
    requiredFeatures: Set<Feature>,
    onDone: (Result<Device>) -> Unit,
) {
    dispatch_async(deviceQueue) {
        try {
            val device = createDevice(requiredFeatures)
            val result = if (device == null) {
                val err = IosWgpuPlatform.lastCreateError().ifBlank { WgpuRuntime.blockedMessage() }
                Result.failure(IllegalStateException(err))
            } else {
                Result.success(device)
            }
            onDone(result)
        } catch (t: Throwable) {
            onDone(Result.failure(t))
        }
    }
}
