package com.jlj.kmp.wgpu

class GPUComputePassEncoder internal constructor(
    internal val device: GPUDevice,
    private val encoderHandle: Long,
    private val commands: IdlCommands,
) : IdlObject(encoderHandle, "compute_pass") {
    fun setPipeline(pipeline: GPUComputePipeline) {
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
    fun dispatchWorkgroups(workgroupCountX: Int, workgroupCountY: Int = 1, workgroupCountZ: Int = 1) {
        commands.record(82) {
            beginDict(4)
            putHandleField("encoder", encoderHandle)
            field("x"); i64Value(workgroupCountX.toLong())
            field("y"); i64Value(workgroupCountY.toLong())
            field("z"); i64Value(workgroupCountZ.toLong())
        }
    }
    fun dispatchWorkgroupsIndirect(indirectBuffer: GPUBuffer, indirectOffset: Long) {
        commands.record(83) {
            beginDict(3)
            putHandleField("encoder", encoderHandle)
            putHandleField("buffer", indirectBuffer.handle)
            field("offset"); i64Value(indirectOffset)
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
