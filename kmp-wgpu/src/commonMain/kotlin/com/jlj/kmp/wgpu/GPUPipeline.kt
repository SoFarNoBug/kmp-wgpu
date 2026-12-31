package com.jlj.kmp.wgpu

class GPUComputePipeline internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "compute_pipeline") {
    fun getBindGroupLayout(index: Int): GPUBindGroupLayout {
        val ok = idlCall(44) {
            beginDict(2)
            putHandleField("pipeline", handle)
            field("index"); i64Value(index.toLong())
        }
        val lh = ok.handle("layout") ?: throw GpuException("getBindGroupLayout: missing layout")
        return GPUBindGroupLayout(device, lh)
    }
}

class GPURenderPipeline internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "render_pipeline") {
    fun getBindGroupLayout(index: Int): GPUBindGroupLayout {
        val ok = idlCall(44) {
            beginDict(2)
            putHandleField("pipeline", handle)
            field("index"); i64Value(index.toLong())
        }
        val lh = ok.handle("layout") ?: throw GpuException("getBindGroupLayout: missing layout")
        return GPUBindGroupLayout(device, lh)
    }
}

class GPUQuerySet internal constructor(
    internal val device: GPUDevice,
    h: Long,
    val type: GPUQueryType,
    val count: Int,
) : IdlObject(h, "query_set") {
    fun destroy() {
        idlCall(41) { beginDict(1); putHandleField("querySet", handle) }
    }
}
