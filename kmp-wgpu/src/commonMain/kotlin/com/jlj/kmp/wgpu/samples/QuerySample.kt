package com.jlj.kmp.wgpu.samples

import com.jlj.kmp.wgpu.GPUColor
import com.jlj.kmp.wgpu.GPUColorTargetState
import com.jlj.kmp.wgpu.GPUDevice
import com.jlj.kmp.wgpu.GPUExtent3D
import com.jlj.kmp.wgpu.GPUFragmentState
import com.jlj.kmp.wgpu.GPULoadOp
import com.jlj.kmp.wgpu.GPUPrimitiveState
import com.jlj.kmp.wgpu.GPUQuerySetDescriptor
import com.jlj.kmp.wgpu.GPUQueryType
import com.jlj.kmp.wgpu.GPURenderPassColorAttachment
import com.jlj.kmp.wgpu.GPURenderPassDescriptor
import com.jlj.kmp.wgpu.GPURenderPipelineDescriptor
import com.jlj.kmp.wgpu.GPUShaderModuleDescriptor
import com.jlj.kmp.wgpu.GPUStoreOp
import com.jlj.kmp.wgpu.GPUTextureDescriptor
import com.jlj.kmp.wgpu.GPUTextureFormat
import com.jlj.kmp.wgpu.GPUTextureUsage
import com.jlj.kmp.wgpu.GPUVertexState
import com.jlj.kmp.wgpu.GPUBufferDescriptor
import com.jlj.kmp.wgpu.GPUBufferUsage

/** Sample: occlusion query on one draw, resolve the query to a buffer, copy and read the 64-bit result. */
object QuerySample {
    suspend fun run(device: GPUDevice): Long {
        val querySet = device.createQuerySet(
            GPUQuerySetDescriptor(label = "sample-occlusion", type = GPUQueryType.OCCLUSION, count = 1),
        )
        val target = device.createTexture(
            GPUTextureDescriptor(
                label = "sample-query-target",
                size = GPUExtent3D(4, 4, 1),
                format = GPUTextureFormat.RGBA8UNORM,
                usage = GPUTextureUsage.RENDER_ATTACHMENT,
            ),
        )
        val resolveBuf = device.createBuffer(
            GPUBufferDescriptor(size = 8, usage = GPUBufferUsage.QUERY_RESOLVE or GPUBufferUsage.COPY_SRC),
        )
        val readBuf = device.createBuffer(
            GPUBufferDescriptor(size = 8, usage = GPUBufferUsage.MAP_READ or GPUBufferUsage.COPY_DST),
        )
        val module = device.createShaderModule(GPUShaderModuleDescriptor(code = TriangleSample.WGSL))
        val pipeline = device.createRenderPipeline(
            GPURenderPipelineDescriptor(
                label = "sample-query-pipeline",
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
                label = "sample-query-pass",
                colorAttachments = listOf(
                    GPURenderPassColorAttachment(
                        view = target.createView(),
                        clearValue = GPUColor(0.0, 0.0, 0.0, 1.0),
                        loadOp = GPULoadOp.CLEAR,
                        storeOp = GPUStoreOp.STORE,
                    ),
                ),
                occlusionQuerySet = querySet,
            ),
        )
        pass.setPipeline(pipeline)
        pass.beginOcclusionQuery(0)
        pass.draw(3)
        pass.endOcclusionQuery()
        pass.end()
        encoder.resolveQuerySet(querySet, 0, 1, resolveBuf, 0)
        encoder.copyBufferToBuffer(resolveBuf, 0, readBuf, 0, 8)
        device.queue.submit(encoder.finish())
        val bytes = mapBytes(device, readBuf)
        var value = 0L
        for (i in 0 until 8) {
            value = value or ((bytes[i].toLong() and 0xFF) shl (i * 8))
        }
        target.destroy()
        resolveBuf.destroy()
        readBuf.destroy()
        querySet.destroy()
        return value
    }
}
