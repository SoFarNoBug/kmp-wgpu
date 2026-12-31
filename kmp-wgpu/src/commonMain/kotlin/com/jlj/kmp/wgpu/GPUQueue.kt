package com.jlj.kmp.wgpu

class GPUCommandBuffer internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "command_buffer")

open class GPUQueue internal constructor(internal val device: GPUDevice) : IdlObject(0L, "queue") {
    fun submit(commandBuffers: List<GPUCommandBuffer>) {
        idlCall(62) {
            beginDict(2)
            putHandleField("device", device.deviceHandle)
            field("commandBuffers")
            beginList(commandBuffers.size)
            for (cb in commandBuffers) handleValue(cb.handle)
        }
    }

    fun submit(vararg commandBuffers: GPUCommandBuffer) = submit(commandBuffers.toList())

    /** IDL: `Promise<undefined>`. Resolves when all previously submitted work is done. */
    suspend fun onSubmittedWorkDone() {
        idlCallAsync(63) { beginDict(1); putHandleField("device", device.deviceHandle) }
    }

    fun writeBuffer(
        buffer: GPUBuffer,
        bufferOffset: Long,
        data: ByteArray,
        dataOffset: Long = 0,
        size: Long? = null,
    ) {
        idlCall(60) {
            beginDict(6)
            putHandleField("device", device.deviceHandle)
            putHandleField("buffer", buffer.handle)
            field("bufferOffset"); i64Value(bufferOffset)
            field("data"); bytesValue(data)
            field("dataOffset"); i64Value(dataOffset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }

    fun writeTexture(
        destination: GPUTexelCopyTextureInfo,
        data: ByteArray,
        dataLayout: GPUTexelCopyBufferLayout,
        size: GPUExtent3D,
    ) {
        idlCall(61) {
            beginDict(5)
            putHandleField("device", device.deviceHandle)
            field("destination"); writeGPUTexelCopyTextureInfo(destination)
            field("data"); bytesValue(data)
            field("dataLayout"); writeGPUTexelCopyBufferLayout(dataLayout)
            field("size"); writeGPUExtent3D(this, size)
        }
    }

    /** Honest failure on backends that do not implement external image copy (see ADR 0011). */
    fun copyExternalImageToTexture(
        source: GPUCopyExternalImageSourceInfo,
        destination: GPUCopyExternalImageDestInfo,
        copySize: GPUExtent3D,
    ): Unit = throw GpuException("copyExternalImageToTexture 失败: 当前后端不支持外部图片拷贝（这是诚实失败；先上传为普通纹理再使用）")
}
