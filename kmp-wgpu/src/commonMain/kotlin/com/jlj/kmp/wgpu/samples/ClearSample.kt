package com.jlj.kmp.wgpu.samples

import com.jlj.kmp.wgpu.GPUColor
import com.jlj.kmp.wgpu.GPUDevice
import com.jlj.kmp.wgpu.GPUExtent3D
import com.jlj.kmp.wgpu.GPULoadOp
import com.jlj.kmp.wgpu.GPURenderPassColorAttachment
import com.jlj.kmp.wgpu.GPURenderPassDescriptor
import com.jlj.kmp.wgpu.GPUStoreOp
import com.jlj.kmp.wgpu.GPUTextureDescriptor
import com.jlj.kmp.wgpu.GPUTextureFormat
import com.jlj.kmp.wgpu.GPUTextureUsage

/** Sample: clear a 4x4 RGBA8 texture to orange and read back the top-left pixel. */
object ClearSample {
    suspend fun run(device: GPUDevice): ByteArray {
        val texture = device.createTexture(
            GPUTextureDescriptor(
                label = "sample-clear",
                size = GPUExtent3D(4, 4, 1),
                format = GPUTextureFormat.RGBA8UNORM,
                usage = GPUTextureUsage.RENDER_ATTACHMENT or GPUTextureUsage.COPY_SRC,
            ),
        )
        val view = texture.createView()
        val encoder = device.createCommandEncoder()
        val pass = encoder.beginRenderPass(
            GPURenderPassDescriptor(
                label = "sample-clear-pass",
                colorAttachments = listOf(
                    GPURenderPassColorAttachment(
                        view = view,
                        clearValue = GPUColor(1.0, 0.25, 0.0, 1.0),
                        loadOp = GPULoadOp.CLEAR,
                        storeOp = GPUStoreOp.STORE,
                    ),
                ),
            ),
        )
        pass.end()
        device.queue.submit(encoder.finish())
        val pixel = readRgba8Pixel(device, texture, 0, 0)
        texture.destroy()
        return pixel
    }
}
