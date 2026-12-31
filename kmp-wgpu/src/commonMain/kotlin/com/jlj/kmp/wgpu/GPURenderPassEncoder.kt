package com.jlj.kmp.wgpu

class GPURenderPassEncoder internal constructor(
    internal val device: GPUDevice,
    private val encoderHandle: Long,
    private val commands: IdlCommands,
) : IdlObject(encoderHandle, "render_pass") {
    fun setPipeline(pipeline: GPURenderPipeline) {
        commands.record(80) { beginDict(2); putHandleField("encoder", encoderHandle); putHandleField("pipeline", pipeline.handle) }
    }
    fun setBindGroup(index: Int, bindGroup: GPUBindGroup?, dynamicOffsets: List<Int> = emptyList()) {
        commands.record(81) {
            beginDict(4)
            putHandleField("encoder", encoderHandle)
            field("index"); i64Value(index.toLong())
            if (bindGroup != null) { field("bindGroup"); handleValue(bindGroup.handle) } else { field("bindGroup"); nullValue() }
            field("dynamicOffsets")
            beginList(dynamicOffsets.size)
            for (o in dynamicOffsets) i64Value(o.toLong())
        }
    }
    fun setViewport(x: Float, y: Float, width: Float, height: Float, minDepth: Float, maxDepth: Float) {
        commands.record(100) {
            beginDict(7)
            putHandleField("encoder", encoderHandle)
            field("x"); f64Value(x.toDouble())
            field("y"); f64Value(y.toDouble())
            field("width"); f64Value(width.toDouble())
            field("height"); f64Value(height.toDouble())
            field("minDepth"); f64Value(minDepth.toDouble())
            field("maxDepth"); f64Value(maxDepth.toDouble())
        }
    }
    fun setScissorRect(x: Int, y: Int, width: Int, height: Int) {
        commands.record(101) {
            beginDict(5)
            putHandleField("encoder", encoderHandle)
            field("x"); i64Value(x.toLong())
            field("y"); i64Value(y.toLong())
            field("width"); i64Value(width.toLong())
            field("height"); i64Value(height.toLong())
        }
    }
    fun setBlendConstant(color: GPUColor) {
        commands.record(108) {
            beginDict(2)
            putHandleField("encoder", encoderHandle)
            field("color"); writeGPUColor(this, color)
        }
    }
    fun setStencilReference(reference: Int) {
        commands.record(109) {
            beginDict(2)
            putHandleField("encoder", encoderHandle)
            field("reference"); i64Value(reference.toLong())
        }
    }
    fun beginOcclusionQuery(queryIndex: Int) {
        commands.record(110) {
            beginDict(2)
            putHandleField("encoder", encoderHandle)
            field("queryIndex"); i64Value(queryIndex.toLong())
        }
    }
    fun endOcclusionQuery() {
        commands.record(111) { beginDict(1); putHandleField("encoder", encoderHandle) }
    }
    fun executeBundles(bundles: List<GPURenderBundle>) {
        commands.record(112) {
            beginDict(2)
            putHandleField("encoder", encoderHandle)
            field("bundles")
            beginList(bundles.size)
            for (b in bundles) handleValue(b.handle)
        }
    }
    fun setVertexBuffer(slot: Int, buffer: GPUBuffer?, offset: Long = 0, size: Long? = null) {
        commands.record(102) {
            beginDict(5)
            putHandleField("encoder", encoderHandle)
            field("slot"); i64Value(slot.toLong())
            if (buffer != null) { field("buffer"); handleValue(buffer.handle) } else { field("buffer"); nullValue() }
            field("offset"); i64Value(offset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }
    fun setIndexBuffer(buffer: GPUBuffer, indexFormat: GPUIndexFormat, offset: Long = 0, size: Long? = null) {
        commands.record(103) {
            beginDict(5)
            putHandleField("encoder", encoderHandle)
            putHandleField("buffer", buffer.handle)
            field("indexFormat"); strValue(indexFormat.idlName)
            field("offset"); i64Value(offset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }
    fun draw(vertexCount: Int, instanceCount: Int = 1, firstVertex: Int = 0, firstInstance: Int = 0) {
        commands.record(104) {
            beginDict(5)
            putHandleField("encoder", encoderHandle)
            field("vertexCount"); i64Value(vertexCount.toLong())
            field("instanceCount"); i64Value(instanceCount.toLong())
            field("firstVertex"); i64Value(firstVertex.toLong())
            field("firstInstance"); i64Value(firstInstance.toLong())
        }
    }
    fun drawIndexed(
        indexCount: Int,
        instanceCount: Int = 1,
        firstIndex: Int = 0,
        baseVertex: Int = 0,
        firstInstance: Int = 0,
    ) {
        commands.record(105) {
            beginDict(6)
            putHandleField("encoder", encoderHandle)
            field("indexCount"); i64Value(indexCount.toLong())
            field("instanceCount"); i64Value(instanceCount.toLong())
            field("firstIndex"); i64Value(firstIndex.toLong())
            field("baseVertex"); i64Value(baseVertex.toLong())
            field("firstInstance"); i64Value(firstInstance.toLong())
        }
    }
    fun drawIndirect(indirectBuffer: GPUBuffer, indirectOffset: Long) {
        commands.record(106) {
            beginDict(3)
            putHandleField("encoder", encoderHandle)
            putHandleField("indirectBuffer", indirectBuffer.handle)
            field("indirectOffset"); i64Value(indirectOffset)
        }
    }
    fun drawIndexedIndirect(indirectBuffer: GPUBuffer, indirectOffset: Long) {
        commands.record(107) {
            beginDict(3)
            putHandleField("encoder", encoderHandle)
            putHandleField("indirectBuffer", indirectBuffer.handle)
            field("indirectOffset"); i64Value(indirectOffset)
        }
    }
    fun setImmediates(rangeOffset: Int, data: ByteArray, dataOffset: Long = 0, dataSize: Long? = null) {
        commands.record(113) {
            beginDict(5)
            putHandleField("encoder", encoderHandle)
            field("rangeOffset"); i64Value(rangeOffset.toLong())
            field("data"); bytesValue(data)
            field("dataOffset"); i64Value(dataOffset)
            field("dataSize")
            if (dataSize != null) i64Value(dataSize) else nullValue()
        }
    }
    fun pushDebugGroup(groupLabel: String) = debug(85, groupLabel)
    fun popDebugGroup() = debug(86, "")
    fun insertDebugMarker(markerLabel: String) = debug(87, markerLabel)
    private fun debug(opcode: Int, label: String) {
        commands.record(opcode) {
            beginDict(2)
            putHandleField("encoder", encoderHandle)
            field("label"); strValue(label)
        }
    }
    fun end() {
        commands.record(84) { beginDict(1); putHandleField("encoder", encoderHandle) }
    }
}
