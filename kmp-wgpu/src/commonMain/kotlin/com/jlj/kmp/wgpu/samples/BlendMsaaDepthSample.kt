package com.jlj.kmp.wgpu.samples

import com.jlj.kmp.wgpu.GPUBlendComponent
import com.jlj.kmp.wgpu.GPUBlendFactor
import com.jlj.kmp.wgpu.GPUBlendOperation
import com.jlj.kmp.wgpu.GPUBlendState
import com.jlj.kmp.wgpu.GPUColor
import com.jlj.kmp.wgpu.GPUColorTargetState
import com.jlj.kmp.wgpu.GPUCompareFunction
import com.jlj.kmp.wgpu.GPUDevice
import com.jlj.kmp.wgpu.GPUDepthStencilState
import com.jlj.kmp.wgpu.GPUExtent3D
import com.jlj.kmp.wgpu.GPUFragmentState
import com.jlj.kmp.wgpu.GPULoadOp
import com.jlj.kmp.wgpu.GPUMultisampleState
import com.jlj.kmp.wgpu.GPUPrimitiveState
import com.jlj.kmp.wgpu.GPURenderPassColorAttachment
import com.jlj.kmp.wgpu.GPURenderPassDepthStencilAttachment
import com.jlj.kmp.wgpu.GPURenderPassDescriptor
import com.jlj.kmp.wgpu.GPURenderPipelineDescriptor
import com.jlj.kmp.wgpu.GPUShaderModuleDescriptor
import com.jlj.kmp.wgpu.GPUStoreOp
import com.jlj.kmp.wgpu.GPUTextureDescriptor
import com.jlj.kmp.wgpu.GPUTextureFormat
import com.jlj.kmp.wgpu.GPUTextureUsage
import com.jlj.kmp.wgpu.GPUVertexState

/** Sample: 4x MSAA color resolve + depth test + explicit blend state on a fullscreen triangle. */
object BlendMsaaDepthSample {
    suspend fun run(device: GPUDevice): ByteArray {
        val msaaColor = device.createTexture(
            GPUTextureDescriptor(
                label = "sample-msaa-color",
                size = GPUExtent3D(4, 4, 1),
                sampleCount = 4,
                format = GPUTextureFormat.RGBA8UNORM,
                usage = GPUTextureUsage.RENDER_ATTACHMENT,
            ),
        )
        val resolveColor = device.createTexture(
            GPUTextureDescriptor(
                label = "sample-msaa-resolve",
                size = GPUExtent3D(4, 4, 1),
                format = GPUTextureFormat.RGBA8UNORM,
                usage = GPUTextureUsage.RENDER_ATTACHMENT or GPUTextureUsage.COPY_SRC,
            ),
        )
        val depth = device.createTexture(
            GPUTextureDescriptor(
                label = "sample-msaa-depth",
                size = GPUExtent3D(4, 4, 1),
                sampleCount = 4,
                format = GPUTextureFormat.DEPTH24PLUS,
                usage = GPUTextureUsage.RENDER_ATTACHMENT,
            ),
        )
        val module = device.createShaderModule(GPUShaderModuleDescriptor(code = TriangleSample.WGSL))
        val pipeline = device.createRenderPipeline(
            GPURenderPipelineDescriptor(
                label = "sample-msaa-pipeline",
                layout = null,
                vertex = GPUVertexState(module = module, entryPoint = "vs_main"),
                primitive = GPUPrimitiveState(),
                depthStencil = GPUDepthStencilState(
                    format = GPUTextureFormat.DEPTH24PLUS,
                    depthWriteEnabled = true,
                    depthCompare = GPUCompareFunction.LESS_EQUAL,
                ),
                multisample = GPUMultisampleState(count = 4),
                fragment = GPUFragmentState(
                    module = module,
                    entryPoint = "fs_main",
                    targets = listOf(
                        GPUColorTargetState(
                            format = GPUTextureFormat.RGBA8UNORM,
                            blend = GPUBlendState(
                                color = GPUBlendComponent(GPUBlendOperation.ADD, GPUBlendFactor.ONE, GPUBlendFactor.ZERO),
                                alpha = GPUBlendComponent(GPUBlendOperation.ADD, GPUBlendFactor.ONE, GPUBlendFactor.ZERO),
                            ),
                        ),
                    ),
                ),
            ),
        )
        val encoder = device.createCommandEncoder()
        val pass = encoder.beginRenderPass(
            GPURenderPassDescriptor(
                label = "sample-msaa-pass",
                colorAttachments = listOf(
                    GPURenderPassColorAttachment(
                        view = msaaColor.createView(),
                        resolveTarget = resolveColor.createView(),
                        clearValue = GPUColor(0.0, 0.0, 0.0, 1.0),
                        loadOp = GPULoadOp.CLEAR,
                        storeOp = GPUStoreOp.STORE,
                    ),
                ),
                depthStencilAttachment = GPURenderPassDepthStencilAttachment(
                    view = depth.createView(),
                    depthClearValue = 1.0f,
                    depthLoadOp = GPULoadOp.CLEAR,
                    depthStoreOp = GPUStoreOp.DISCARD,
                ),
            ),
        )
        pass.setPipeline(pipeline)
        pass.draw(3)
        pass.end()
        device.queue.submit(encoder.finish())
        val pixel = readRgba8Pixel(device, resolveColor, 2, 2)
        msaaColor.destroy()
        resolveColor.destroy()
        depth.destroy()
        return pixel
    }
}
