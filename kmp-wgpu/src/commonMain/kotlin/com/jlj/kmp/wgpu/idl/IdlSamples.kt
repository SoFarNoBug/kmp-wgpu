package com.jlj.kmp.wgpu.idl

/** 0.9 IDL sample: compute doubling through the generic TLV runtime. */
object IdlComputeSample {
    private const val WGSL = """
@group(0) @binding(0) var<storage, read> inp: array<f32>;
@group(0) @binding(1) var<storage, read_write> out: array<f32>;
@compute @workgroup_size(4)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= arrayLength(&inp)) { return; }
    out[i] = inp[i] * 2.0;
}
"""

    fun runSync(): Result<FloatArray> = runCatching {
        val adapter = GPU.requestAdapterBlockingForSample()
        val device = adapter.requestDeviceBlockingForSample()
        val input = device.createBuffer(
            GPUBufferDescriptor(size = 16, usage = GPUBufferUsage.STORAGE or GPUBufferUsage.COPY_DST),
        )
        val output = device.createBuffer(
            GPUBufferDescriptor(size = 16, usage = GPUBufferUsage.STORAGE or GPUBufferUsage.COPY_SRC),
        )
        val readback = device.createBuffer(
            GPUBufferDescriptor(size = 16, usage = GPUBufferUsage.MAP_READ or GPUBufferUsage.COPY_DST),
        )
        val inputBytes = ByteArray(16)
        val vals = floatArrayOf(1f, 2f, 3f, 4f)
        for (i in 0 until 4) {
            val bits = vals[i].toRawBits()
            inputBytes[i * 4] = (bits and 0xFF).toByte()
            inputBytes[i * 4 + 1] = ((bits shr 8) and 0xFF).toByte()
            inputBytes[i * 4 + 2] = ((bits shr 16) and 0xFF).toByte()
            inputBytes[i * 4 + 3] = ((bits shr 24) and 0xFF).toByte()
        }
        device.queue.writeBuffer(input, 0, inputBytes)
        val module = device.createShaderModule(GPUShaderModuleDescriptor(code = WGSL))
        val bgl = device.createBindGroupLayout(
            GPUBindGroupLayoutDescriptor(
                entries = listOf(
                    GPUBindGroupLayoutEntry(
                        binding = 0,
                        visibility = GPUShaderStage.COMPUTE,
                        buffer = GPUBufferBindingLayout(type = GPUBufferBindingType.READ_ONLY_STORAGE),
                    ),
                    GPUBindGroupLayoutEntry(
                        binding = 1,
                        visibility = GPUShaderStage.COMPUTE,
                        buffer = GPUBufferBindingLayout(type = GPUBufferBindingType.STORAGE),
                    ),
                ),
            ),
        )
        val layout = device.createPipelineLayout(GPUPipelineLayoutDescriptor(bindGroupLayouts = listOf(bgl)))
        val pipeline = device.createComputePipeline(
            GPUComputePipelineDescriptor(
                layout = layout,
                compute = GPUProgrammableStage(module = module, entryPoint = "main"),
            ),
        )
        val bindGroup = device.createBindGroup(
            GPUBindGroupDescriptor(
                layout = bgl,
                entries = listOf(
                    GPUBindGroupEntry(binding = 0, resource = GPUBufferBinding(input)),
                    GPUBindGroupEntry(binding = 1, resource = GPUBufferBinding(output)),
                ),
            ),
        )
        val encoder = device.createCommandEncoder()
        val pass = encoder.beginComputePass()
        pass.setPipeline(pipeline)
        pass.setBindGroup(0, bindGroup)
        pass.dispatchWorkgroups(1)
        pass.end()
        encoder.copyBufferToBuffer(output, 0, readback, 0, 16)
        device.queue.submit(encoder.finish())
        val bytes = outputBytes(device, readback)
        FloatArray(4) { i ->
            val b = bytes[i * 4].toInt() and 0xFF or
                ((bytes[i * 4 + 1].toInt() and 0xFF) shl 8) or
                ((bytes[i * 4 + 2].toInt() and 0xFF) shl 16) or
                ((bytes[i * 4 + 3].toInt() and 0xFF) shl 24)
            Float.fromBits(b)
        }
    }

    private fun outputBytes(device: GPUDevice, readback: GPUBuffer): ByteArray {
        // Test/sample helper: use synchronous bridge call path via Kotlin suspend-free wrapper.
        val ok = idlCall(12) {
            beginDict(4)
            field("device"); handleValue(device.handle)
            field("buffer"); handleValue(readback.handle)
            field("mode"); i64Value(GPUMapMode.READ.toLong())
            field("offset"); i64Value(0)
        }
        return ok.bytes("bytes") ?: ByteArray(0)
    }

    fun runAsync(onDone: (Result<FloatArray>) -> Unit) {
        onDone(runSync())
    }

}

private fun GPU.requestAdapterBlockingForSample(): GPUAdapter {
    val ok = idlCall(1) { writeGPURequestAdapterOptions(GPURequestAdapterOptions()) }
    val h = ok.handle("adapter")!!
    val feats = FeatureSet((ok.list("features") ?: emptyList()).mapNotNull { (it as? IdlVal.StrV)?.v }.toSet())
    val info = ok.field("info")
    return GPUAdapter(
        h, feats, parseLimits(ok.field("limits")),
        GPUAdapterInfo(
            info?.str("vendor") ?: "", info?.str("architecture") ?: "", info?.str("device") ?: "",
            info?.str("description") ?: "", info?.str("backend") ?: "",
            info?.bool("isFallbackAdapter") ?: false, info?.str("backendId") ?: "",
        ),
    )
}

private fun GPUAdapter.requestDeviceBlockingForSample(): GPUDevice {
    val ok = idlCall(2) {
        beginDict(2)
        field("adapter"); handleValue(adapterHandle)
        field("requiredFeatures"); beginList(0)
    }
    val h = ok.handle("device")!!
    val caps = ok.field("caps")
    val feats = FeatureSet((caps?.list("features") ?: emptyList()).mapNotNull { (it as? IdlVal.StrV)?.v }.toSet())
    val info = caps?.field("info")
    return GPUDevice(
        h, feats, parseLimits(caps?.field("limits")),
        GPUAdapterInfo(
            info?.str("vendor") ?: "", info?.str("architecture") ?: "", info?.str("device") ?: "",
            info?.str("description") ?: "", info?.str("backend") ?: "",
            info?.bool("isFallbackAdapter") ?: false, info?.str("backendId") ?: "",
        ),
    )
}
