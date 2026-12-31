package com.jlj.kmp.wgpu.samples

import com.jlj.kmp.wgpu.GPUBindGroupDescriptor
import com.jlj.kmp.wgpu.GPUBindGroupEntry
import com.jlj.kmp.wgpu.GPUBindGroupLayoutDescriptor
import com.jlj.kmp.wgpu.GPUBindGroupLayoutEntry
import com.jlj.kmp.wgpu.GPUColor
import com.jlj.kmp.wgpu.GPUColorTargetState
import com.jlj.kmp.wgpu.GPUDevice
import com.jlj.kmp.wgpu.GPUExtent3D
import com.jlj.kmp.wgpu.GPUFragmentState
import com.jlj.kmp.wgpu.GPULoadOp
import com.jlj.kmp.wgpu.GPUPipelineLayoutDescriptor
import com.jlj.kmp.wgpu.GPUPrimitiveState
import com.jlj.kmp.wgpu.GPURenderPassColorAttachment
import com.jlj.kmp.wgpu.GPURenderPassDescriptor
import com.jlj.kmp.wgpu.GPURenderPipelineDescriptor
import com.jlj.kmp.wgpu.GPUSamplerBindingLayout
import com.jlj.kmp.wgpu.GPUSamplerBindingType
import com.jlj.kmp.wgpu.GPUSamplerDescriptor
import com.jlj.kmp.wgpu.GPUShaderModuleDescriptor
import com.jlj.kmp.wgpu.GPUShaderStage
import com.jlj.kmp.wgpu.GPUStoreOp
import com.jlj.kmp.wgpu.GPUTexelCopyBufferLayout
import com.jlj.kmp.wgpu.GPUTexelCopyTextureInfo
import com.jlj.kmp.wgpu.GPUTextureBindingLayout
import com.jlj.kmp.wgpu.GPUTextureDescriptor
import com.jlj.kmp.wgpu.GPUTextureFormat
import com.jlj.kmp.wgpu.GPUTextureSampleType
import com.jlj.kmp.wgpu.GPUTextureUsage
import com.jlj.kmp.wgpu.GPUTextureViewDimension
import com.jlj.kmp.wgpu.GPUVertexState
import com.jlj.kmp.wgpu.GPUFilterMode

/** Sample: upload a 1x1 white texture, sample it in a fragment shader, render to a 4x4 target, read back. */
object TextureSample {
    const val WGSL: String = """
struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
}

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
    var p = array<vec2f, 3>(
        vec2f(-1.0, -1.0),
        vec2f( 3.0, -1.0),
        vec2f(-1.0,  3.0),
    );
    var o: VsOut;
    o.pos = vec4f(p[vi], 0.0, 1.0);
    o.uv = p[vi] * 0.5 + vec2f(0.5, 0.5);
    return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4f {
    return textureSample(tex, samp, i.uv);
}
"""

    suspend fun run(device: GPUDevice): ByteArray {
        val source = device.createTexture(
            GPUTextureDescriptor(
                label = "sample-texture-source",
                size = GPUExtent3D(1, 1, 1),
                format = GPUTextureFormat.RGBA8UNORM,
                usage = GPUTextureUsage.TEXTURE_BINDING or GPUTextureUsage.COPY_DST,
            ),
        )
        device.queue.writeTexture(
            GPUTexelCopyTextureInfo(texture = source),
            byteArrayOf(255.toByte(), 255.toByte(), 255.toByte(), 255.toByte()),
            GPUTexelCopyBufferLayout(offset = 0, bytesPerRow = 4, rowsPerImage = 1),
            GPUExtent3D(1, 1, 1),
        )
        val target = device.createTexture(
            GPUTextureDescriptor(
                label = "sample-texture-target",
                size = GPUExtent3D(4, 4, 1),
                format = GPUTextureFormat.RGBA8UNORM,
                usage = GPUTextureUsage.RENDER_ATTACHMENT or GPUTextureUsage.COPY_SRC,
            ),
        )
        val sampler = device.createSampler(
            GPUSamplerDescriptor(magFilter = GPUFilterMode.LINEAR, minFilter = GPUFilterMode.LINEAR),
        )
        val bgl = device.createBindGroupLayout(
            GPUBindGroupLayoutDescriptor(
                entries = listOf(
                    GPUBindGroupLayoutEntry(
                        binding = 0,
                        visibility = GPUShaderStage.FRAGMENT,
                        texture = GPUTextureBindingLayout(
                            sampleType = GPUTextureSampleType.FLOAT,
                            viewDimension = GPUTextureViewDimension.D2D,
                        ),
                    ),
                    GPUBindGroupLayoutEntry(
                        binding = 1,
                        visibility = GPUShaderStage.FRAGMENT,
                        sampler = GPUSamplerBindingLayout(type = GPUSamplerBindingType.FILTERING),
                    ),
                ),
            ),
        )
        val layout = device.createPipelineLayout(GPUPipelineLayoutDescriptor(bindGroupLayouts = listOf(bgl)))
        val bindGroup = device.createBindGroup(
            GPUBindGroupDescriptor(
                layout = bgl,
                entries = listOf(
                    GPUBindGroupEntry(binding = 0, resource = source.createView()),
                    GPUBindGroupEntry(binding = 1, resource = sampler),
                ),
            ),
        )
        val module = device.createShaderModule(GPUShaderModuleDescriptor(code = WGSL))
        val pipeline = device.createRenderPipeline(
            GPURenderPipelineDescriptor(
                label = "sample-texture-pipeline",
                layout = layout,
                vertex = GPUVertexState(module = module, entryPoint = "vs_main"),
                primitive = GPUPrimitiveState(),
                fragment = GPUFragmentState(
                    module = module,
                    entryPoint = "fs_main",
                    targets = listOf(GPUColorTargetState(format = GPUTextureFormat.RGBA8UNORM)),
                ),
            ),
        )
        val encoder = device.createCommandEncoder()
        val pass = encoder.beginRenderPass(
            GPURenderPassDescriptor(
                label = "sample-texture-pass",
                colorAttachments = listOf(
                    GPURenderPassColorAttachment(
                        view = target.createView(),
                        clearValue = GPUColor(0.0, 0.0, 0.0, 1.0),
                        loadOp = GPULoadOp.CLEAR,
                        storeOp = GPUStoreOp.STORE,
                    ),
                ),
            ),
        )
        pass.setPipeline(pipeline)
        pass.setBindGroup(0, bindGroup)
        pass.draw(3)
        pass.end()
        device.queue.submit(encoder.finish())
        val pixel = readRgba8Pixel(device, target, 2, 2)
        source.destroy()
        target.destroy()
        return pixel
    }
}
