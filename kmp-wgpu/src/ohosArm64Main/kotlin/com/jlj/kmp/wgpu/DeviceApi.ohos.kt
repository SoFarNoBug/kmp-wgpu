package com.jlj.kmp.wgpu

actual fun wgpuHandleBits(handle: WgpuHandle): Long = handle

actual fun createDevice(): Device? {
    if (!WgpuRuntime.isAvailable()) return null
    val handle = OhosWgpuPlatform.createOffscreenDevice()
    if (handle == 0L) return null
    return wrapOffscreenDevice(handle, OhosWgpuPlatform)
}

actual fun createDeviceAsync(onDone: (Result<Device>) -> Unit) {
    // Ohos：同步短路径包装为回调（与 ComputeReadback.ohos 同风格）
    try {
        val device = createDevice()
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
