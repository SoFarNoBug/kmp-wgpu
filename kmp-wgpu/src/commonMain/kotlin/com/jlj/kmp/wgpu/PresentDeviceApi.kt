package com.jlj.kmp.wgpu

/**
 * Present [SurfaceDevice] 细资源创建（与 [Device] 同形子集）。
 * native 经 handle_kind 把 Session 句柄路由到 Session 内 wgpu::Device。
 */

fun SurfaceDevice.createBuffer(sizeBytes: Long, usage: Int): Buffer {
    if (sizeBytes < 1L) throw IllegalArgumentException("sizeBytes must be >= 1")
    val owner = FineGpuOwner.Present(this)
    val bufHandle = platform.createBuffer(handle, sizeBytes, usage)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createBuffer failed" })
    return Buffer(bufHandle, owner, sizeBytes)
}

fun SurfaceDevice.createShaderModule(wgsl: String): ShaderModule {
    val owner = FineGpuOwner.Present(this)
    val h = platform.createShaderModule(handle, wgsl)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createShaderModule failed" })
    return ShaderModule(h, owner)
}

fun SurfaceDevice.createBindGroupLayout(entries: List<BindGroupLayoutEntry>): BindGroupLayout {
    if (entries.isEmpty()) throw IllegalArgumentException("entries empty")
    for (e in entries) {
        val res = e.resource
        if (res is BindGroupLayoutResource.Buffer && res.hasDynamicOffset) {
            throw IllegalArgumentException("hasDynamicOffset=true not supported in P3")
        }
    }
    val owner = FineGpuOwner.Present(this)
    val blob = encodeLayoutEntries(entries)
    val h = platform.createBindGroupLayout(handle, blob)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createBindGroupLayout failed" })
    return BindGroupLayout(h, owner)
}

fun SurfaceDevice.createPipelineLayout(layouts: List<BindGroupLayout> = emptyList()): PipelineLayout {
    if (layouts.size > 4) throw IllegalArgumentException("too many layouts")
    val owner = FineGpuOwner.Present(this)
    val blob = encodeLayoutHandles(layouts)
    val h = platform.createPipelineLayout(handle, blob)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createPipelineLayout failed" })
    return PipelineLayout(h, owner)
}

fun SurfaceDevice.createTexture(descriptor: TextureDescriptor): Texture {
    if (descriptor.width < 1 || descriptor.height < 1) throw IllegalArgumentException("bad texture size")
    if (descriptor.mipLevelCount < 1) throw IllegalArgumentException("mipLevelCount must be >= 1")
    if (descriptor.depthOrArrayLayers < 1) throw IllegalArgumentException("depthOrArrayLayers must be >= 1")
    if (descriptor.viewDimension == TextureViewDimension.CUBE && descriptor.depthOrArrayLayers != 6) {
        throw IllegalArgumentException("cube texture requires depthOrArrayLayers=6")
    }
    if (descriptor.format != TextureFormat.RGBA8_UNORM &&
        descriptor.format != TextureFormat.RGBA8_UNORM_SRGB &&
        descriptor.format != TextureFormat.BGRA8_UNORM &&
        descriptor.format != TextureFormat.BGRA8_UNORM_SRGB &&
        descriptor.format != TextureFormat.DEPTH24_PLUS &&
        descriptor.format != TextureFormat.RGBA16_FLOAT &&
        descriptor.format != TextureFormat.DEPTH32_FLOAT &&
        descriptor.format != TextureFormat.RG11B10_UFLOAT
    ) {
        throw IllegalArgumentException("unsupported texture format ${descriptor.format}")
    }
    if (descriptor.usage == 0) throw IllegalArgumentException("texture usage empty")
    val owner = FineGpuOwner.Present(this)
    val h = platform.createTextureEx(
        handle,
        descriptor.width,
        descriptor.height,
        descriptor.format,
        descriptor.usage,
        descriptor.mipLevelCount,
        descriptor.depthOrArrayLayers,
        descriptor.viewDimension,
    ) ?: platform.createTexture(
        handle,
        descriptor.width,
        descriptor.height,
        descriptor.format,
        descriptor.usage,
        descriptor.mipLevelCount,
    ) ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createTexture failed" })
    return Texture(h, owner, descriptor.width, descriptor.height, descriptor.format, descriptor.mipLevelCount)
}

/** ADR 0010：Present 路径 QuerySet（需 TIMESTAMP_QUERY）。 */
fun SurfaceDevice.createQuerySet(type: Int, count: Int): QuerySet {
    if (count < 1) throw IllegalArgumentException("query count must be >= 1")
    if (type != QueryType.TIMESTAMP && type != QueryType.OCCLUSION) {
        throw IllegalArgumentException("unsupported query type $type")
    }
    val h = platform.createQuerySet(handle, type, count)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createQuerySet failed (feature missing?)" })
    return QuerySet(h, FineGpuOwner.Present(this), type, count)
}

fun SurfaceDevice.resolveQuerySet(
    querySet: QuerySet,
    firstQuery: Int,
    queryCount: Int,
    destination: Buffer,
    destinationOffset: Long = 0L,
) {
    if (!querySet.isAlive) throw IllegalStateException("QuerySet destroyed")
    if (!destination.isAlive) throw IllegalStateException("Buffer destroyed")
    if (queryCount < 1) throw IllegalArgumentException("queryCount must be >= 1")
    if (firstQuery < 0 || firstQuery + queryCount > querySet.count) {
        throw IllegalArgumentException("query range out of bounds")
    }
    if (!platform.resolveQuerySet(
            handle,
            querySet.handle,
            firstQuery,
            queryCount,
            destination.handle,
            destinationOffset,
        )
    ) {
        throw IllegalStateException(platform.lastGpuError().ifBlank { "resolveQuerySet failed" })
    }
}

/**
 * 时间戳周期（纳秒/tick）。无 Query 或平台未暴露时返回 1f。
 */
fun SurfaceDevice.timestampPeriodNs(): Float =
    platform.timestampPeriod(handle).takeIf { it > 0f } ?: 1f

fun Device.timestampPeriodNs(): Float =
    platform.timestampPeriod(handle).takeIf { it > 0f } ?: 1f

fun SurfaceDevice.createRenderPipeline(
    layout: PipelineLayout?,
    vertexModule: ShaderModule,
    fragmentModule: ShaderModule,
    colorFormat: Int,
    vertexBuffers: List<VertexBufferLayout>,
    vertexEntryPoint: String = "vs_main",
    fragmentEntryPoint: String = "fs_main",
    depthStencil: DepthStencilState? = null,
): RenderPipeline {
    // Native map: 0=RGBA8 1=RGBA8_SRGB 3=BGRA8 4=BGRA8_SRGB；H5 canvas 常为 BGRA。
    if (colorFormat != TextureFormat.RGBA8_UNORM &&
        colorFormat != TextureFormat.RGBA8_UNORM_SRGB &&
        colorFormat != TextureFormat.BGRA8_UNORM &&
        colorFormat != TextureFormat.BGRA8_UNORM_SRGB &&
        colorFormat != TextureFormat.RGBA16_FLOAT
    ) {
        throw IllegalArgumentException("unsupported color format $colorFormat")
    }
    if (depthStencil != null &&
        depthStencil.format != TextureFormat.DEPTH24_PLUS &&
        depthStencil.format != TextureFormat.DEPTH32_FLOAT
    ) {
        throw IllegalArgumentException("unsupported depth format ${depthStencil.format}")
    }
    val owner = FineGpuOwner.Present(this)
    val blob = encodeVertexLayouts(vertexBuffers, depthStencil)
    val h = platform.createRenderPipeline(
        handle,
        layout?.handle,
        vertexModule.handle,
        vertexEntryPoint,
        fragmentModule.handle,
        fragmentEntryPoint,
        colorFormat,
        blob,
    ) ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createRenderPipeline failed" })
    return RenderPipeline(h, owner)
}

fun SurfaceDevice.createBindGroup(layout: BindGroupLayout, entries: List<BindGroupEntry>): BindGroup {
    val owner = FineGpuOwner.Present(this)
    val blob = encodeBindEntries(entries)
    val h = platform.createBindGroup(handle, layout.handle, blob)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createBindGroup failed" })
    return BindGroup(h, owner)
}

fun SurfaceDevice.writeBuffer(buffer: Buffer, offset: Long, data: ByteArray) {
    val owner = FineGpuOwner.Present(this)
    if (!buffer.isAlive) throw IllegalStateException("Buffer destroyed")
    if (!buffer.owner.sameAs(owner)) throw IllegalArgumentException("Buffer belongs to another owner")
    if (offset < 0L || offset + data.size > buffer.size) {
        throw IllegalArgumentException("write out of range")
    }
    if (!platform.writeBuffer(handle, buffer.handle, offset, data)) {
        throw IllegalStateException(platform.lastGpuError().ifBlank { "writeBuffer failed" })
    }
}

fun SurfaceDevice.createSampler(descriptor: SamplerDescriptor = SamplerDescriptor()): Sampler {
    val owner = FineGpuOwner.Present(this)
    val blob = encodeSamplerDescriptor(descriptor)
    val h = platform.createSampler(handle, blob)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createSampler failed" })
    return Sampler(h, owner)
}

fun SurfaceDevice.writeTexture(
    destination: TexelCopyTextureInfo,
    data: ByteArray,
    dataLayout: TexelCopyBufferLayout,
    size: Extent3D,
) {
    val owner = FineGpuOwner.Present(this)
    val tex = destination.texture
    if (!tex.isAlive) throw IllegalStateException("Texture destroyed")
    if (!tex.owner.sameAs(owner)) throw IllegalArgumentException("Texture belongs to another owner")
    if (size.width < 1 || size.height < 1 || size.depthOrArrayLayers < 1) {
        throw IllegalArgumentException("bad writeTexture size")
    }
    val bpr = dataLayout.bytesPerRow
    if (bpr != null && (bpr <= 0 || bpr % 256 != 0)) {
        throw IllegalArgumentException("bytesPerRow must be a positive multiple of 256 (got $bpr)")
    }
    val bytesPerRow = bpr ?: textureCopyBytesPerRow(size.width)
    val rowsPerImage = dataLayout.rowsPerImage ?: size.height
    if (!platform.writeTexture(
            handle,
            tex.handle,
            destination.mipLevel,
            destination.originX,
            destination.originY,
            size.width,
            size.height,
            size.depthOrArrayLayers,
            data,
            dataLayout.offset,
            bytesPerRow,
            rowsPerImage,
        )
    ) {
        throw IllegalStateException(platform.lastGpuError().ifBlank { "writeTexture failed" })
    }
}
