package com.jlj.kmp.wgpu

class GPUTexture internal constructor(
    internal val device: GPUDevice,
    h: Long,
    internal val descriptor: GPUTextureDescriptor,
) : IdlObject(h, "texture") {
    val width: Int get() = descriptor.size.width
    val height: Int get() = descriptor.size.height
    val depthOrArrayLayers: Int get() = descriptor.size.depthOrArrayLayers
    val mipLevelCount: Int get() = descriptor.mipLevelCount
    val sampleCount: Int get() = descriptor.sampleCount
    val dimension: GPUTextureDimension get() = descriptor.dimension
    val format: GPUTextureFormat get() = descriptor.format
    val usage: Int get() = descriptor.usage
    val textureBindingViewDimension: GPUTextureViewDimension? get() = descriptor.textureBindingViewDimension

    fun createView(descriptor: GPUTextureViewDescriptor = GPUTextureViewDescriptor()): GPUTextureView {
        val ok = idlCall(22) {
            beginDict(3)
            putHandleField("device", device.deviceHandle)
            putHandleField("texture", handle)
            field("descriptor")
            writeGPUTextureViewDescriptor(descriptor)
        }
        val h = ok.handle("view") ?: throw GpuException("createView: missing handle")
        return GPUTextureView(device, h)
    }

    fun destroy() {
        idlCall(21) { beginDict(1); putHandleField("texture", handle) }
    }
}

class GPUTextureView internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "texture_view"), GPUTextureOrView, GPUBindingResource

class GPUSampler internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "sampler"), GPUBindingResource

class GPUExternalTexture internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "external_texture"), GPUBindingResource
