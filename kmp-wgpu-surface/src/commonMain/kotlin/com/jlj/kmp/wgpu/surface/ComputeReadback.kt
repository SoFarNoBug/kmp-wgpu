package com.jlj.kmp.wgpu.surface

import com.jlj.kmp.wgpu.GPUBindGroupDescriptor
import com.jlj.kmp.wgpu.GPUBindGroupEntry
import com.jlj.kmp.wgpu.GPUBindGroupLayoutDescriptor
import com.jlj.kmp.wgpu.GPUBindGroupLayoutEntry
import com.jlj.kmp.wgpu.GPUBufferBinding
import com.jlj.kmp.wgpu.GPUBufferBindingLayout
import com.jlj.kmp.wgpu.GPUBufferBindingType
import com.jlj.kmp.wgpu.GPUBufferDescriptor
import com.jlj.kmp.wgpu.GPUBufferUsage
import com.jlj.kmp.wgpu.GPUComputePipelineDescriptor
import com.jlj.kmp.wgpu.GPUDevice
import com.jlj.kmp.wgpu.GPUMapMode
import com.jlj.kmp.wgpu.GPUPipelineLayoutDescriptor
import com.jlj.kmp.wgpu.GPUProgrammableStage
import com.jlj.kmp.wgpu.GPUShaderModuleDescriptor
import com.jlj.kmp.wgpu.GPUShaderStage
import com.jlj.kmp.wgpu.GpuException
import com.jlj.kmp.wgpu.GPUBuffer

/** Default sample WGSL: `out[i] = in[i] * 2` (`@workgroup_size(64)`). */
const val COMPUTE_SAMPLE_DOUBLE_WGSL: String = """
@group(0) @binding(0) var<storage, read> input_buf: array<f32>;
@group(0) @binding(1) var<storage, read_write> output_buf: array<f32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= arrayLength(&input_buf)) {
        return;
    }
    output_buf[i] = input_buf[i] * 2.0;
}
"""

/**
 * Headless compute readback sugar over the 0.9 IDL runtime.
 * Create with [createComputeReadback], run with [computeReadback].
 */
class ComputeReadback internal constructor(
    internal val device: GPUDevice,
) {
    val handle: Long get() = device.handle
    private var alive: Boolean = true
    val isAlive: Boolean get() = alive

    /** Idempotent: second call is a no-op. */
    fun destroy() {
        if (!alive) return
        alive = false
        device.destroy()
    }

    internal suspend fun runStorageDouble(
        shaderWgsl: String,
        input: FloatArray,
        workgroupCountX: Int,
    ): FloatArray {
        val n = input.size
        val byteLen = n.toLong() * 4
        val inputBuf = device.createBuffer(
            GPUBufferDescriptor(size = byteLen, usage = GPUBufferUsage.STORAGE or GPUBufferUsage.COPY_DST),
        )
        val outputBuf = device.createBuffer(
            GPUBufferDescriptor(size = byteLen, usage = GPUBufferUsage.STORAGE or GPUBufferUsage.COPY_SRC),
        )
        val readback = device.createBuffer(
            GPUBufferDescriptor(size = byteLen, usage = GPUBufferUsage.MAP_READ or GPUBufferUsage.COPY_DST),
        )
        try {
            device.queue.writeBuffer(inputBuf, 0, floatBytes(input))
            val module = device.createShaderModule(GPUShaderModuleDescriptor(code = shaderWgsl))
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
                        GPUBindGroupEntry(binding = 0, resource = GPUBufferBinding(inputBuf)),
                        GPUBindGroupEntry(binding = 1, resource = GPUBufferBinding(outputBuf)),
                    ),
                ),
            )
            val encoder = device.createCommandEncoder()
            val pass = encoder.beginComputePass()
            pass.setPipeline(pipeline)
            pass.setBindGroup(0, bindGroup)
            pass.dispatchWorkgroups(workgroupCountX.coerceAtLeast(1))
            pass.end()
            encoder.copyBufferToBuffer(outputBuf, 0, readback, 0, byteLen)
            device.queue.submit(encoder.finish())
            readback.mapAsync(GPUMapMode.READ)
            val bytes = readback.getMappedRange()
            readback.unmap()
            return bytesToFloats(bytes, n)
        } finally {
            runCatching { inputBuf.destroy() }
            runCatching { outputBuf.destroy() }
            runCatching { readback.destroy() }
        }
    }
}

/** Creates a headless compute-readback sugar. Returns null when no GPU adapter is available. */
suspend fun createComputeReadback(): ComputeReadback? {
    requireSurfaceRuntime("createComputeReadback")
    val adapter = com.jlj.kmp.wgpu.GPU.requestAdapter() ?: return null
    return ComputeReadback(adapter.requestDevice())
}

/**
 * Runs one compute shader over f32 storage and reads back the result.
 * Example WGSL contract: binding 0 = `array<f32>` input, binding 1 = `array<f32>` output.
 */
suspend fun ComputeReadback.computeReadback(
    shaderWgsl: String,
    input: FloatArray,
    workgroupCountX: Int,
): Result<FloatArray> {
    if (!isAlive) return Result.failure(GpuException("ComputeReadback.computeReadback 失败: 对象已销毁（重新 createComputeReadback）"))
    if (input.isEmpty()) return Result.failure(IllegalArgumentException("input 不能为空"))
    return try {
        Result.success(runStorageDouble(shaderWgsl, input, workgroupCountX.coerceAtLeast(1)))
    } catch (t: Throwable) {
        Result.failure(t)
    }
}
