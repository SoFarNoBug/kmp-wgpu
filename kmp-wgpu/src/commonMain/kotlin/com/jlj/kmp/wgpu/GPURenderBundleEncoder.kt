package com.jlj.kmp.wgpu

class GPURenderBundle internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "render_bundle")

class GPURenderBundleEncoder internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "render_bundle_encoder") {
    fun setPipeline(pipeline: GPURenderPipeline) {
        idlCall(80) { beginDict(2); putHandleField("encoder", handle); putHandleField("pipeline", pipeline.handle) }
    }
    fun setBindGroup(index: Int, bindGroup: GPUBindGroup?, dynamicOffsets: List<Int> = emptyList()) {
        idlCall(81) {
            beginDict(4)
            putHandleField("encoder", handle)
            field("index"); i64Value(index.toLong())
            if (bindGroup != null) { field("bindGroup"); handleValue(bindGroup.handle) } else { field("bindGroup"); nullValue() }
            field("dynamicOffsets"); beginList(dynamicOffsets.size)
            for (o in dynamicOffsets) i64Value(o.toLong())
        }
    }
    fun setVertexBuffer(slot: Int, buffer: GPUBuffer?, offset: Long = 0, size: Long? = null) {
        idlCall(102) {
            beginDict(5)
            putHandleField("encoder", handle)
            field("slot"); i64Value(slot.toLong())
            if (buffer != null) { field("buffer"); handleValue(buffer.handle) } else { field("buffer"); nullValue() }
            field("offset"); i64Value(offset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }
    fun setIndexBuffer(buffer: GPUBuffer, indexFormat: GPUIndexFormat, offset: Long = 0, size: Long? = null) {
        idlCall(103) {
            beginDict(5)
            putHandleField("encoder", handle)
            putHandleField("buffer", buffer.handle)
            field("indexFormat"); strValue(indexFormat.idlName)
            field("offset"); i64Value(offset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }
    fun draw(vertexCount: Int, instanceCount: Int = 1, firstVertex: Int = 0, firstInstance: Int = 0) {
        idlCall(104) {
            beginDict(5)
            putHandleField("encoder", handle)
            field("vertexCount"); i64Value(vertexCount.toLong())
            field("instanceCount"); i64Value(instanceCount.toLong())
            field("firstVertex"); i64Value(firstVertex.toLong())
            field("firstInstance"); i64Value(firstInstance.toLong())
        }
    }
    fun drawIndexed(indexCount: Int, instanceCount: Int = 1, firstIndex: Int = 0, baseVertex: Int = 0, firstInstance: Int = 0) {
        idlCall(105) {
            beginDict(6)
            putHandleField("encoder", handle)
            field("indexCount"); i64Value(indexCount.toLong())
            field("instanceCount"); i64Value(instanceCount.toLong())
            field("firstIndex"); i64Value(firstIndex.toLong())
            field("baseVertex"); i64Value(baseVertex.toLong())
            field("firstInstance"); i64Value(firstInstance.toLong())
        }
    }
    fun drawIndirect(indirectBuffer: GPUBuffer, indirectOffset: Long) {
        idlCall(106) {
            beginDict(3)
            putHandleField("encoder", handle)
            putHandleField("indirectBuffer", indirectBuffer.handle)
            field("indirectOffset"); i64Value(indirectOffset)
        }
    }
    fun drawIndexedIndirect(indirectBuffer: GPUBuffer, indirectOffset: Long) {
        idlCall(107) {
            beginDict(3)
            putHandleField("encoder", handle)
            putHandleField("indirectBuffer", indirectBuffer.handle)
            field("indirectOffset"); i64Value(indirectOffset)
        }
    }
    fun setImmediates(rangeOffset: Int, data: ByteArray, dataOffset: Long = 0, dataSize: Long? = null) {
        idlCall(113) {
            beginDict(5)
            putHandleField("encoder", handle)
            field("rangeOffset"); i64Value(rangeOffset.toLong())
            field("data"); bytesValue(data)
            field("dataOffset"); i64Value(dataOffset)
            field("dataSize")
            if (dataSize != null) i64Value(dataSize) else nullValue()
        }
    }
    fun pushDebugGroup(groupLabel: String) = debug(0, groupLabel)
    fun popDebugGroup() = debug(1, "")
    fun insertDebugMarker(markerLabel: String) = debug(2, markerLabel)
    private fun debug(kind: Int, label: String) {
        idlCall(122) {
            beginDict(3)
            putHandleField("encoder", handle)
            field("kind"); i64Value(kind.toLong())
            field("label"); strValue(label)
        }
    }
    fun finish(descriptor: GPURenderBundleDescriptor = GPURenderBundleDescriptor()): GPURenderBundle {
        val ok = idlCall(91) {
            beginDict(2)
            putHandleField("encoder", handle)
            field("descriptor"); writeGPURenderBundleDescriptor(descriptor)
        }
        val h = ok.handle("bundle") ?: throw GpuException("finish: missing render bundle")
        return GPURenderBundle(device, h)
    }
}
