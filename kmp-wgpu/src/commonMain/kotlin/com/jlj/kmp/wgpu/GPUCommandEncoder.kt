package com.jlj.kmp.wgpu

/**
 * Records commands locally and submits the whole frame in a single native batch on [finish]
 * (`OP_BATCH`), instead of one FFI call per command. Pass encoders share the same recorder.
 */
class GPUCommandEncoder internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "encoder") {
    internal val commands: IdlCommands = IdlCommands()

    fun beginRenderPass(descriptor: GPURenderPassDescriptor): GPURenderPassEncoder {
        commands.record(73) {
            beginDict(2)
            putHandleField("encoder", handle)
            field("descriptor")
            writeGPURenderPassDescriptor(descriptor)
        }
        return GPURenderPassEncoder(device, handle, commands)
    }

    fun beginComputePass(descriptor: GPUComputePassDescriptor = GPUComputePassDescriptor()): GPUComputePassEncoder {
        commands.record(72) {
            beginDict(2)
            putHandleField("encoder", handle)
            field("descriptor")
            writeGPUComputePassDescriptor(descriptor)
        }
        return GPUComputePassEncoder(device, handle, commands)
    }

    fun copyBufferToBuffer(source: GPUBuffer, destination: GPUBuffer, size: Long? = null) {
        copyBufferToBuffer(source, 0, destination, 0, size)
    }

    fun copyBufferToBuffer(
        source: GPUBuffer,
        sourceOffset: Long,
        destination: GPUBuffer,
        destinationOffset: Long,
        size: Long? = null,
    ) {
        commands.record(74) {
            beginDict(6)
            putHandleField("encoder", handle)
            putHandleField("source", source.handle)
            field("sourceOffset"); i64Value(sourceOffset)
            putHandleField("destination", destination.handle)
            field("destinationOffset"); i64Value(destinationOffset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }

    fun copyBufferToTexture(source: GPUTexelCopyBufferInfo, destination: GPUTexelCopyTextureInfo, copySize: GPUExtent3D) {
        commands.record(75) {
            beginDict(4)
            putHandleField("encoder", handle)
            field("source"); writeGPUTexelCopyBufferInfo(source)
            field("destination"); writeGPUTexelCopyTextureInfo(destination)
            field("copySize"); writeGPUExtent3D(this, copySize)
        }
    }

    fun copyTextureToBuffer(source: GPUTexelCopyTextureInfo, destination: GPUTexelCopyBufferInfo, copySize: GPUExtent3D) {
        commands.record(76) {
            beginDict(4)
            putHandleField("encoder", handle)
            field("source"); writeGPUTexelCopyTextureInfo(source)
            field("destination"); writeGPUTexelCopyBufferInfo(destination)
            field("copySize"); writeGPUExtent3D(this, copySize)
        }
    }

    fun copyTextureToTexture(source: GPUTexelCopyTextureInfo, destination: GPUTexelCopyTextureInfo, copySize: GPUExtent3D) {
        commands.record(77) {
            beginDict(4)
            putHandleField("encoder", handle)
            field("source"); writeGPUTexelCopyTextureInfo(source)
            field("destination"); writeGPUTexelCopyTextureInfo(destination)
            field("copySize"); writeGPUExtent3D(this, copySize)
        }
    }

    fun clearBuffer(buffer: GPUBuffer, offset: Long = 0, size: Long? = null) {
        commands.record(78) {
            beginDict(4)
            putHandleField("encoder", handle)
            putHandleField("buffer", buffer.handle)
            field("offset"); i64Value(offset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }

    fun resolveQuerySet(
        querySet: GPUQuerySet,
        firstQuery: Int,
        queryCount: Int,
        destination: GPUBuffer,
        destinationOffset: Long,
    ) {
        commands.record(79) {
            beginDict(6)
            putHandleField("encoder", handle)
            putHandleField("querySet", querySet.handle)
            field("firstQuery"); i64Value(firstQuery.toLong())
            field("queryCount"); i64Value(queryCount.toLong())
            putHandleField("destination", destination.handle)
            field("destinationOffset"); i64Value(destinationOffset)
        }
    }

    fun pushDebugGroup(groupLabel: String) = debug(85, groupLabel)
    fun popDebugGroup() = debug(86, "")
    fun insertDebugMarker(markerLabel: String) = debug(87, markerLabel)
    private fun debug(opcode: Int, label: String) {
        commands.record(opcode) {
            beginDict(2)
            putHandleField("encoder", handle)
            field("label"); strValue(label)
        }
    }

    /** Flushes all recorded commands in one `OP_BATCH` call, then finishes the command buffer. */
    fun finish(descriptor: GPUCommandBufferDescriptor = GPUCommandBufferDescriptor()): GPUCommandBuffer {
        commands.flush()
        val ok = idlCall(71) {
            beginDict(2)
            putHandleField("encoder", handle)
            field("descriptor"); writeGPUCommandBufferDescriptor(descriptor)
        }
        val h = ok.handle("commandBuffer") ?: throw GpuException("GPUCommandEncoder.finish 失败: 响应缺少 commandBuffer 句柄（检查录制命令顺序与参数）")
        return GPUCommandBuffer(device, h)
    }
}
