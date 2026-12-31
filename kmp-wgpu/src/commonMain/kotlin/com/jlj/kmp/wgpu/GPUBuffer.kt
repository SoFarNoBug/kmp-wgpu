package com.jlj.kmp.wgpu

class GPUBuffer internal constructor(
    internal val device: GPUDevice,
    h: Long,
    val size: Long,
    val usage: Int,
) : IdlObject(h, "buffer"), GPUBindingResource {
    var mapState: GPUBufferMapState = GPUBufferMapState.UNMAPPED
        private set
    private var mappedBytes: ByteArray? = null
    private var mappedRangeStart = 0L

    /**
     * IDL: `Promise<undefined>`. Maps the buffer for reading/writing; returns after the map completes.
     * Read the data with [getMappedRange] (returns a **copy**; call [unmap] when done).
     */
    suspend fun mapAsync(mode: Int, offset: Long = 0, size: Long? = null) {
        val ok = idlCallAsync(12) {
            beginDict(5)
            putHandleField("device", device.deviceHandle)
            putHandleField("buffer", handle)
            field("mode"); i64Value(mode.toLong())
            field("offset"); i64Value(offset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
        mappedBytes = ok.bytes("bytes") ?: ByteArray(0)
        mappedRangeStart = offset
        mapState = GPUBufferMapState.MAPPED
    }

    /** Returns a copy of the mapped range (differs from WebGPU's live ArrayBuffer view; see `docs/ai-cookbook.md`). */
    fun getMappedRange(offset: Long = 0, size: Long? = null): ByteArray {
        val all = mappedBytes
            ?: throw GpuException("GPUBuffer.getMappedRange 失败: 当前 buffer 未映射（先 await mapAsync(mode) 再读取，读完后 unmap()）")
        val rel = (offset - mappedRangeStart).toInt()
        if (rel < 0 || rel > all.size) {
            throw GpuException("GPUBuffer.getMappedRange 失败: offset 超出已映射范围（mappedRangeStart=$mappedRangeStart, offset=$offset）")
        }
        val end = if (size == null) all.size else (rel + size.toInt()).coerceAtMost(all.size)
        return all.copyOfRange(rel, end)
    }

    fun unmap() {
        if (mapState == GPUBufferMapState.MAPPED) {
            idlCall(13) { beginDict(1); putHandleField("buffer", handle) }
        }
        mappedBytes = null
        mapState = GPUBufferMapState.UNMAPPED
    }

    fun destroy() {
        idlCall(11) { beginDict(1); putHandleField("buffer", handle) }
        mapState = GPUBufferMapState.UNMAPPED
    }
}
