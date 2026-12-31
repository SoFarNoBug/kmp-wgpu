package com.jlj.kmp.wgpu.samples

import com.jlj.kmp.wgpu.GPU
import com.jlj.kmp.wgpu.GPUAdapterInfo
import com.jlj.kmp.wgpu.GPUBuffer
import com.jlj.kmp.wgpu.GPUBufferDescriptor
import com.jlj.kmp.wgpu.GPUBufferUsage
import com.jlj.kmp.wgpu.GPUDevice
import com.jlj.kmp.wgpu.GPUExtent3D
import com.jlj.kmp.wgpu.GPUMapMode
import com.jlj.kmp.wgpu.GPUTexelCopyBufferInfo
import com.jlj.kmp.wgpu.GPUTexelCopyTextureInfo
import com.jlj.kmp.wgpu.GPUTexture
import com.jlj.kmp.wgpu.GPUTextureDescriptor
import com.jlj.kmp.wgpu.GPUTextureFormat
import com.jlj.kmp.wgpu.GPUTextureUsage
import com.jlj.kmp.wgpu.GpuException

internal suspend fun createSampleDevice(): GPUDevice {
    val adapter = GPU.requestAdapter()
        ?: throw GpuException("samples: 没有可用的 GPU 适配器（检查设备图形后端）")
    return adapter.requestDevice()
}

internal fun packFloats(values: FloatArray): ByteArray {
    val out = ByteArray(values.size * 4)
    for (i in values.indices) {
        val b = values[i].toRawBits()
        out[i * 4] = (b and 0xFF).toByte()
        out[i * 4 + 1] = ((b ushr 8) and 0xFF).toByte()
        out[i * 4 + 2] = ((b ushr 16) and 0xFF).toByte()
        out[i * 4 + 3] = ((b ushr 24) and 0xFF).toByte()
    }
    return out
}

internal fun unpackFloats(bytes: ByteArray, count: Int): FloatArray = FloatArray(count) { i ->
    val b = bytes[i * 4].toInt() and 0xFF or
        ((bytes[i * 4 + 1].toInt() and 0xFF) shl 8) or
        ((bytes[i * 4 + 2].toInt() and 0xFF) shl 16) or
        ((bytes[i * 4 + 3].toInt() and 0xFF) shl 24)
    Float.fromBits(b)
}

internal suspend fun mapBytes(device: GPUDevice, buffer: GPUBuffer): ByteArray {
    buffer.mapAsync(GPUMapMode.READ)
    val bytes = buffer.getMappedRange()
    buffer.unmap()
    return bytes
}

/** Reads the top-left pixel of a [GPUTextureFormat.RGBA8UNORM] render target via a 256-byte aligned copy. */
internal suspend fun readRgba8Pixel(device: GPUDevice, texture: GPUTexture, x: Int, y: Int): ByteArray {
    val w = texture.width
    val h = texture.height
    val bytesPerRow = 256
    val readback = device.createBuffer(
        GPUBufferDescriptor(size = (bytesPerRow * h).toLong(), usage = GPUBufferUsage.MAP_READ or GPUBufferUsage.COPY_DST),
    )
    val encoder = device.createCommandEncoder()
    encoder.copyTextureToBuffer(
        GPUTexelCopyTextureInfo(texture = texture),
        GPUTexelCopyBufferInfo(buffer = readback, bytesPerRow = bytesPerRow, rowsPerImage = h),
        GPUExtent3D(w, h, 1),
    )
    device.queue.submit(encoder.finish())
    val bytes = mapBytes(device, readback)
    readback.destroy()
    val off = y * bytesPerRow + x * 4
    return bytes.copyOfRange(off, off + 4)
}

internal fun GPUDevice.describe(): String {
    val info: GPUAdapterInfo = adapterInfo
    return "backend=${info.backend.ifBlank { info.backendId }},maxTex2D=${limits.maxTextureDimension2D}"
}
