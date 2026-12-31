package com.jlj.kmp.wgpu.samples

import com.jlj.kmp.wgpu.GPUColor
import com.jlj.kmp.wgpu.GPUColorTargetState
import com.jlj.kmp.wgpu.GPUDevice
import com.jlj.kmp.wgpu.GPUExtent3D
import com.jlj.kmp.wgpu.GPUFragmentState
import com.jlj.kmp.wgpu.GPULoadOp
import com.jlj.kmp.wgpu.GPUPrimitiveState
import com.jlj.kmp.wgpu.GPURenderBundleEncoderDescriptor
import com.jlj.kmp.wgpu.GPURenderPassColorAttachment
import com.jlj.kmp.wgpu.GPURenderPassDescriptor
import com.jlj.kmp.wgpu.GPURenderPipelineDescriptor
import com.jlj.kmp.wgpu.GPUShaderModuleDescriptor
import com.jlj.kmp.wgpu.GPUStoreOp
import com.jlj.kmp.wgpu.GPUTextureDescriptor
import com.jlj.kmp.wgpu.GPUTextureFormat
import com.jlj.kmp.wgpu.GPUTextureUsage
import com.jlj.kmp.wgpu.GPUVertexState

/** Sample: record the fullscreen draw into a render bundle, execute it in a render pass, read back. */
object RenderBundleSample {
    suspend fun run(device: GPUDevice): ByteArray {
        val texture = device.createTexture(
            GPUTextureDescriptor(
                label = "sample-bundle",
                size = GPUExtent3D(4, 4, 1),
                format = GPUTextureFormat.RGBA8UNORM,
                usage = GPUTextureUsage.RENDER_ATTACHMENT or GPUTextureUsage.COPY_SRC,
            ),
        )
        val module = device.createShaderModule(GPUShaderModuleDescriptor(code = TriangleSample.WGSL))
        val pipeline = device.createRenderPipeline(
            GPURenderPipelineDescriptor(
                label = "sample-bundle-pipeline",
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
        val bundleEnc = device.createRenderBundleEncoder(
            GPURenderBundleEncoderDescriptor(colorFormats = listOf(GPUTextureFormat.RGBA8UNORM)),
        )
        bundleEnc.setPipeline(pipeline)
        bundleEnc.draw(3)
        val bundle = bundleEnc.finish()

        val encoder = device.createCommandEncoder()
        val pass = encoder.beginRenderPass(
            GPURenderPassDescriptor(
                label = "sample-bundle-pass",
                colorAttachments = listOf(
                    GPURenderPassColorAttachment(
                        view = texture.createView(),
                        clearValue = GPUColor(0.0, 0.0, 0.0, 1.0),
                        loadOp = GPULoadOp.CLEAR,
                        storeOp = GPUStoreOp.STORE,
                    ),
                ),
            ),
        )
        pass.executeBundles(listOf(bundle))
        pass.end()
        device.queue.submit(encoder.finish())
        val pixel = readRgba8Pixel(device, texture, 2, 2)
        texture.destroy()
        return pixel
    }
}
