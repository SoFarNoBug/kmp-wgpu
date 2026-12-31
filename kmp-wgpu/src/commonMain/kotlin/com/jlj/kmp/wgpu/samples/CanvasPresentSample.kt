package com.jlj.kmp.wgpu.samples

import com.jlj.kmp.wgpu.GPUCanvasAlphaMode
import com.jlj.kmp.wgpu.GPUCanvasConfiguration
import com.jlj.kmp.wgpu.GPUCanvasContext
import com.jlj.kmp.wgpu.GPUColor
import com.jlj.kmp.wgpu.GPUDevice
import com.jlj.kmp.wgpu.GPULoadOp
import com.jlj.kmp.wgpu.GPURenderPassColorAttachment
import com.jlj.kmp.wgpu.GPURenderPassDescriptor
import com.jlj.kmp.wgpu.GPUStoreOp
import com.jlj.kmp.wgpu.GPUTextureUsage
import com.jlj.kmp.wgpu.preferredFormat

/** Sample: configure a native canvas, clear the current texture, submit, and present (app-started). */
object CanvasPresentSample {
    suspend fun run(device: GPUDevice, context: GPUCanvasContext): Boolean {
        val format = context.preferredFormat(device)
        context.configure(
            GPUCanvasConfiguration(
                device = device,
                format = format,
                usage = GPUTextureUsage.RENDER_ATTACHMENT,
                alphaMode = GPUCanvasAlphaMode.OPAQUE,
            ),
        )
        val texture = context.getCurrentTexture()
        val encoder = device.createCommandEncoder()
        val pass = encoder.beginRenderPass(
            GPURenderPassDescriptor(
                label = "sample-canvas-pass",
                colorAttachments = listOf(
                    GPURenderPassColorAttachment(
                        view = texture.createView(),
                        clearValue = GPUColor(0.1, 0.4, 0.8, 1.0),
                        loadOp = GPULoadOp.CLEAR,
                        storeOp = GPUStoreOp.STORE,
                    ),
                ),
            ),
        )
        pass.end()
        device.queue.submit(encoder.finish())
        context.present()
        context.unconfigure()
        return true
    }
}
