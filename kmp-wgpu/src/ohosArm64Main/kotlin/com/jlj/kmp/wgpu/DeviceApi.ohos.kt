package com.jlj.kmp.wgpu

actual fun wgpuHandleBits(handle: WgpuHandle): Long = handle

actual fun createDevice(requiredFeatures: Set<Feature>): Device? {
    if (!WgpuRuntime.isAvailable()) return null
    val handle = OhosWgpuPlatform.createOffscreenDevice(featureBits(requiredFeatures))
    if (handle == 0L) return null
    return wrapOffscreenDevice(handle, OhosWgpuPlatform)
}

actual fun createDeviceAsync(
    requiredFeatures: Set<Feature>,
    onDone: (Result<Device>) -> Unit,
) {
    try {
        val device = createDevice(requiredFeatures)
        if (device == null) {
            val err = OhosWgpuPlatform.lastCreateError().ifBlank { WgpuRuntime.blockedMessage() }
            onDone(Result.failure(IllegalStateException(err)))
        } else {
            onDone(Result.success(device))
        }
    } catch (t: Throwable) {
        onDone(Result.failure(t))
    }
}
