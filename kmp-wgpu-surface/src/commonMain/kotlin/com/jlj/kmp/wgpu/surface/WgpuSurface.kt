package com.jlj.kmp.wgpu.surface

import com.jlj.kmp.wgpu.GPU
import com.jlj.kmp.wgpu.GPUAdapterInfo
import com.jlj.kmp.wgpu.GPUDevice
import com.jlj.kmp.wgpu.GPURequestAdapterOptions
import com.jlj.kmp.wgpu.GpuException
import com.jlj.kmp.wgpu.blockedMessage
import com.jlj.kmp.wgpu.isAvailable

/**
 * Shared helpers for the `kmp-wgpu-surface` module.
 *
 * Module boundary (ADR 0012):
 * - `kmp-wgpu` owns all standard WebGPU objects (`com.jlj.kmp.wgpu`).
 * - This module only owns platform window entry points (`*Surfaces.createCanvasContext`) and the
 *   three sugars: [ComputeReadback], [FullscreenPass], [ModelPass]. Simple tasks use a sugar;
 *   everything else uses the standard API from `kmp-wgpu`.
 */

internal fun requireSurfaceRuntime(operation: String) {
    if (!GPU.isAvailable()) {
        throw GpuException("$operation 失败: 0.9 运行时不可用（${GPU.blockedMessage()}）")
    }
}

internal suspend fun createSugarDevice(operation: String): GPUDevice {
    requireSurfaceRuntime(operation)
    val adapter = GPU.requestAdapter(GPURequestAdapterOptions())
        ?: throw GpuException("$operation 失败: 没有可用的 GPU 适配器（检查设备图形后端是否可用）")
    return adapter.requestDevice()
}

internal fun GPUDevice.backendLabel(): String {
    val info: GPUAdapterInfo = adapterInfo
    return info.backend.ifBlank { info.backendId.ifBlank { "wgpu-unknown" } }
}

internal fun floatBytes(values: FloatArray): ByteArray {
    val out = ByteArray(values.size * 4)
    for (i in values.indices) {
        val bits = values[i].toRawBits()
        out[i * 4] = (bits and 0xFF).toByte()
        out[i * 4 + 1] = ((bits ushr 8) and 0xFF).toByte()
        out[i * 4 + 2] = ((bits ushr 16) and 0xFF).toByte()
        out[i * 4 + 3] = ((bits ushr 24) and 0xFF).toByte()
    }
    return out
}

internal fun intBytes(values: IntArray): ByteArray {
    val out = ByteArray(values.size * 4)
    for (i in values.indices) {
        val bits = values[i]
        out[i * 4] = (bits and 0xFF).toByte()
        out[i * 4 + 1] = ((bits ushr 8) and 0xFF).toByte()
        out[i * 4 + 2] = ((bits ushr 16) and 0xFF).toByte()
        out[i * 4 + 3] = ((bits ushr 24) and 0xFF).toByte()
    }
    return out
}

internal fun bytesToFloats(bytes: ByteArray, count: Int): FloatArray = FloatArray(count) { i ->
    val b = bytes[i * 4].toInt() and 0xFF or
        ((bytes[i * 4 + 1].toInt() and 0xFF) shl 8) or
        ((bytes[i * 4 + 2].toInt() and 0xFF) shl 16) or
        ((bytes[i * 4 + 3].toInt() and 0xFF) shl 24)
    Float.fromBits(b)
}
