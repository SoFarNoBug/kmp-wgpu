package com.jlj.kmp.wgpu.samples

import com.jlj.kmp.wgpu.GPUColor
import com.jlj.kmp.wgpu.GPUColorTargetState
import com.jlj.kmp.wgpu.GPUDevice
import com.jlj.kmp.wgpu.GPUExtent3D
import com.jlj.kmp.wgpu.GPUFragmentState
import com.jlj.kmp.wgpu.GPULoadOp
import com.jlj.kmp.wgpu.GPUPrimitiveState
import com.jlj.kmp.wgpu.GPURenderPassColorAttachment
import com.jlj.kmp.wgpu.GPURenderPassDescriptor
import com.jlj.kmp.wgpu.GPURenderPipelineDescriptor
import com.jlj.kmp.wgpu.GPUShaderModuleDescriptor
import com.jlj.kmp.wgpu.GPUStoreOp
import com.jlj.kmp.wgpu.GPUTextureDescriptor
import com.jlj.kmp.wgpu.GPUTextureFormat
import com.jlj.kmp.wgpu.GPUTextureUsage
import com.jlj.kmp.wgpu.GPUVertexState

/** Sample: draw one fullscreen triangle with a solid green fragment shader into a 4x4 target. */
object TriangleSample {
    const val WGSL: String = """
struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
}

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
    return vec4f(0.0, 1.0, 0.0, 1.0);
}
"""

    suspend fun run(device: GPUDevice): ByteArray {
        val texture = device.createTexture(
            GPUTextureDescriptor(
                label = "sample-triangle",
                size = GPUExtent3D(4, 4, 1),
                format = GPUTextureFormat.RGBA8UNORM,
                usage = GPUTextureUsage.RENDER_ATTACHMENT or GPUTextureUsage.COPY_SRC,
            ),
        )
        val view = texture.createView()
        val module = device.createShaderModule(GPUShaderModuleDescriptor(code = WGSL))
        val pipeline = device.createRenderPipeline(
            GPURenderPipelineDescriptor(
                label = "sample-triangle-pipeline",
                layout = null,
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
                label = "sample-triangle-pass",
                colorAttachments = listOf(
                    GPURenderPassColorAttachment(
                        view = view,
                        clearValue = GPUColor(0.0, 0.0, 0.0, 1.0),
                        loadOp = GPULoadOp.CLEAR,
                        storeOp = GPUStoreOp.STORE,
                    ),
                ),
            ),
        )
        pass.setPipeline(pipeline)
        pass.draw(3)
        pass.end()
        device.queue.submit(encoder.finish())
        val pixel = readRgba8Pixel(device, texture, 2, 2)
        texture.destroy()
        return pixel
    }
}
