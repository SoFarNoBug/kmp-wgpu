package com.jlj.kmp.wgpu

/**
 * Non-WebGPU extensions and utilities. Everything in this file is **outside** the WebGPU 1.0 IDL;
 * standard code should prefer the generated types and [GpuException].
 */

/**
 * Bytes per row aligned up to WebGPU's required 256-byte copy alignment.
 * Example: 100px wide RGBA8 texture -> 512 bytes per row.
 */
fun textureCopyBytesPerRow(width: Int, bytesPerPixel: Int = 4): Int {
    val raw = width * bytesPerPixel
    return ((raw + 255) / 256) * 256
}

/** Nanoseconds per timestamp-query tick (not part of WebGPU IDL). */
val GPUDevice.timestampPeriodNs: Double get() = timestampPeriodNsValue

/** True when the 0.9 native/wasm IDL runtime is loaded on this platform. */
fun GPU.isAvailable(): Boolean = IdlNativeBridge.available()

/** Human-readable reason when [isAvailable] is false; empty string when available. */
fun GPU.blockedMessage(): String = if (isAvailable()) "" else idlUnavailableReason()

/**
 * Preferred swapchain texture format for this canvas + device (native surfaces may differ from
 * [GPU.getPreferredCanvasFormat]). Used by `kmp-wgpu-surface` `*Surfaces.createCanvasContext`.
 */
fun GPUCanvasContext.preferredFormat(device: GPUDevice): GPUTextureFormat {
    val ok = idlCall(202) {
        beginDict(2)
        field("canvas"); handleValue(nativeHandle)
        field("device"); handleValue(device.deviceHandle)
    }
    val name = ok.str("format") ?: "bgra8unorm"
    return GPUTextureFormat.fromIdlName(name) ?: GPUTextureFormat.BGRA8UNORM
}

/**
 * Low-level platform bridge used by `kmp-wgpu-surface` (`*Surfaces.createCanvasContext`).
 * Application code must not call this directly.
 */
fun nativeCanvasContext(nativeHandle: Long, width: Int, height: Int): GPUCanvasContext =
    GPUCanvasContext(nativeHandle, width, height)

/**
 * Low-level bridge used by `kmp-wgpu-surface` sugars to resize a canvas and reconfigure it.
 * Not part of WebGPU IDL; application code should not call this directly.
 */
fun GPUCanvasContext.resizeCanvas(width: Int, height: Int) {
    val w = width.coerceAtLeast(1)
    val h = height.coerceAtLeast(1)
    idlCall(205) {
        beginDict(3)
        field("canvas"); handleValue(nativeHandle)
        field("width"); i64Value(w.toLong())
        field("height"); i64Value(h.toLong())
    }
    this.width = w
    this.height = h
}
