package com.jlj.kmp.wgpu

import java.util.concurrent.Executors

private val deviceExecutor = Executors.newSingleThreadExecutor { r ->
    Thread(r, "kmp-wgpu-device").apply { isDaemon = true }
}

actual fun createDevice(requiredFeatures: Set<Feature>): Device? {
    if (!WgpuRuntime.isAvailable()) return null
    val handle = AndroidWgpuPlatform.createOffscreenDevice(featureBits(requiredFeatures))
    if (handle == 0L) return null
    return wrapOffscreenDevice(handle, AndroidWgpuPlatform)
}

actual fun createDeviceAsync(
    requiredFeatures: Set<Feature>,
    onDone: (Result<Device>) -> Unit,
) {
    deviceExecutor.execute {
        try {
            val device = createDevice(requiredFeatures)
            if (device == null) {
                val err = AndroidWgpuPlatform.lastCreateError().ifBlank {
                    WgpuRuntime.blockedMessage()
                }
                onDone(Result.failure(IllegalStateException(err)))
            } else {
                onDone(Result.success(device))
            }
        } catch (t: Throwable) {
            onDone(Result.failure(t))
        }
    }
}
