package com.jlj.kmp.wgpu

/**
 * @CreateDate: 2026/12/13
 * @Author: jlj
 * @Description: 细 API Device / Buffer（ADR 0001 · P0）。与 ComputeReadback 糖、SurfaceDevice 分表。
 */

/**
 * 创建细 API 无窗口 [Device]。
 * Android/iOS/Ohos：同步短路径；H5：无同步 → 用 [createDeviceAsync]。
 */
expect fun createDevice(): Device?

/**
 * 异步创建细 API [Device]。[onDone] 可能不在调用线程。
 */
expect fun createDeviceAsync(onDone: (Result<Device>) -> Unit)

/**
 * 在 [Device] 上创建 Buffer。
 * @param sizeBytes 字节数（≥1）
 * @param usage [BufferUsage] 位或
 */
fun Device.createBuffer(sizeBytes: Long, usage: Int): Buffer {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (sizeBytes < 1L) throw IllegalArgumentException("sizeBytes must be >= 1")
    val bufHandle = platform.createBuffer(handle, sizeBytes, usage)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createBuffer failed" })
    return Buffer(bufHandle, this, sizeBytes)
}

/**
 * 写入 Buffer（offset 起写入 [data] 全部字节）。
 */
fun Device.writeBuffer(buffer: Buffer, offset: Long, data: ByteArray) {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (!buffer.isAlive) throw IllegalStateException("Buffer destroyed")
    if (buffer.device !== this) throw IllegalArgumentException("Buffer belongs to another Device")
    if (offset < 0L || offset + data.size > buffer.size) {
        throw IllegalArgumentException("write out of range")
    }
    if (!platform.writeBuffer(handle, buffer.handle, offset, data)) {
        throw IllegalStateException(platform.lastGpuError().ifBlank { "writeBuffer failed" })
    }
}

internal fun wrapOffscreenDevice(handle: WgpuHandle, platform: WgpuPlatform): Device {
    return Device(
        handle = handle,
        platform = platform,
        ownerThreadId = currentThreadId(),
        destroyFn = { h -> platform.destroyOffscreenDevice(h) },
    )
}
