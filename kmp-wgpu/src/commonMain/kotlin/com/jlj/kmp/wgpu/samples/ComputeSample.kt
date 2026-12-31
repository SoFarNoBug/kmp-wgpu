package com.jlj.kmp.wgpu.samples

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
import com.jlj.kmp.wgpu.GPUPipelineLayoutDescriptor
import com.jlj.kmp.wgpu.GPUProgrammableStage
import com.jlj.kmp.wgpu.GPUShaderModuleDescriptor
import com.jlj.kmp.wgpu.GPUShaderStage

/** Sample: compute shader doubling an f32 storage array and reading it back. */
object ComputeSample {
    const val WGSL: String = """
@group(0) @binding(0) var<storage, read> inp: array<f32>;
@group(0) @binding(1) var<storage, read_write> out: array<f32>;

@compute @workgroup_size(4)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= arrayLength(&inp)) { return; }
    out[i] = inp[i] * 2.0;
}
"""

    suspend fun run(device: GPUDevice, input: FloatArray = floatArrayOf(1f, 2f, 3f, 4f)): FloatArray {
        val bytes = (input.size * 4).toLong()
        val inputBuf = device.createBuffer(
            GPUBufferDescriptor(size = bytes, usage = GPUBufferUsage.STORAGE or GPUBufferUsage.COPY_DST),
        )
        val outputBuf = device.createBuffer(
            GPUBufferDescriptor(size = bytes, usage = GPUBufferUsage.STORAGE or GPUBufferUsage.COPY_SRC),
        )
        val readback = device.createBuffer(
            GPUBufferDescriptor(size = bytes, usage = GPUBufferUsage.MAP_READ or GPUBufferUsage.COPY_DST),
        )
        device.queue.writeBuffer(inputBuf, 0, packFloats(input))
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
                    GPUBindGroupEntry(binding = 0, resource = GPUBufferBinding(inputBuf)),
                    GPUBindGroupEntry(binding = 1, resource = GPUBufferBinding(outputBuf)),
                ),
            ),
        )
        val encoder = device.createCommandEncoder()
        val pass = encoder.beginComputePass()
        pass.setPipeline(pipeline)
        pass.setBindGroup(0, bindGroup)
        pass.dispatchWorkgroups((input.size + 3) / 4)
        pass.end()
        encoder.copyBufferToBuffer(outputBuf, 0, readback, 0, bytes)
        device.queue.submit(encoder.finish())
        val out = unpackFloats(mapBytes(device, readback), input.size)
        inputBuf.destroy()
        outputBuf.destroy()
        readback.destroy()
        return out
    }
}
